//! Runs the workspace's checks, measures commits and counts the workspace's
//! source lines.

#![forbid(unsafe_code)]

mod commit_size;
mod docs;
mod layers;
mod quirks;
mod release_notes;
mod snapshot;
mod stats;

use std::env;
use std::ffi::OsString;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread;

use snapshot::Snapshot;
use tracing::{error, info};
use tracing_subscriber::fmt::Subscriber;

type Check = (&'static str, &'static [&'static str]);

/// Finds problems in the files below the workspace root.
type ReadingCheck = fn(&Path) -> Result<Vec<String>, String>;

/// The quick checks of our own, which run first.
const READING_CHECKS: &[(&str, ReadingCheck)] = &[
    ("documents", docs::check),
    ("order of the stages", layers::check),
    ("quirks", quirks::check),
];

/// The half of the checks that runs what it builds.
const TEST_CHECKS: &[Check] = &[("tests", &["test", "--workspace"])];

/// The half that only reads the code.
const LINT_CHECKS: &[Check] = &[
    (
        "dependency policy",
        &["deny", "--offline", "--locked", "check"],
    ),
    ("formatting", &["fmt", "--all", "--check"]),
    (
        "library documentation",
        &["doc", "--no-deps", "--package", "bloodstone"],
    ),
    (
        "package",
        &[
            "package",
            "--package",
            "bloodstone",
            "--offline",
            "--allow-dirty",
        ],
    ),
    (
        "Clippy",
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    ),
];

fn main() -> ExitCode {
    if Subscriber::builder()
        .with_max_level(tracing::Level::INFO)
        .without_time()
        .with_target(false)
        .try_init()
        .is_err()
    {
        eprintln!("could not initialize diagnostics");
        return ExitCode::FAILURE;
    }

    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    match parse_command(env::args_os().skip(1)) {
        Ok(XtaskCommand::Check(None)) => run_required_checks(&workspace_root),
        Ok(XtaskCommand::Check(Some(snapshot))) => snapshot::check(&workspace_root, &snapshot),
        Ok(XtaskCommand::CommitSize(request)) => commit_size::run(&workspace_root, &request),
        Ok(XtaskCommand::ReleaseNotes(tag)) => release_notes::run(&workspace_root, &tag),
        Ok(XtaskCommand::Stats) => stats::run(),
        Err(message) => {
            error!(%message);
            ExitCode::FAILURE
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
enum XtaskCommand {
    /// Check the working tree, or a snapshot instead.
    Check(Option<Snapshot>),
    /// Measure a commit against the size limits.
    CommitSize(commit_size::Request),
    /// Print the text of the GitHub Release for a tag.
    ReleaseNotes(String),
    Stats,
}

fn parse_command(arguments: impl Iterator<Item = OsString>) -> Result<XtaskCommand, String> {
    let arguments = arguments
        .map(OsString::into_string)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| usage().to_owned())?;
    let arguments: Vec<&str> = arguments.iter().map(String::as_str).collect();

    match arguments[..] {
        ["check"] => Ok(XtaskCommand::Check(None)),
        ["check", "--staged"] => Ok(XtaskCommand::Check(Some(Snapshot::Staged))),
        ["check", "--commit", revision] => Ok(XtaskCommand::Check(Some(Snapshot::Revision(
            revision.to_owned(),
        )))),
        ["commit-size", ref options @ ..] => commit_size::Request::parse(options)
            .map(XtaskCommand::CommitSize)
            .ok_or_else(|| usage().to_owned()),
        ["release-notes", tag] => Ok(XtaskCommand::ReleaseNotes(tag.to_owned())),
        ["stats"] => Ok(XtaskCommand::Stats),
        _ => Err(usage().to_owned()),
    }
}

const fn usage() -> &'static str {
    "usage: cargo xtask check [--staged | --commit REV] | \
     cargo xtask commit-size [--staged [--subject TEXT] | --commit REV] \
     [--reason TEXT] [--mechanical] | cargo xtask release-notes TAG | \
     cargo xtask stats"
}

fn run_required_checks(workspace_root: &Path) -> ExitCode {
    for (name, check) in READING_CHECKS {
        info!(check = name, "running workspace check");
        match check(workspace_root) {
            Ok(problems) if problems.is_empty() => {}
            Ok(problems) => {
                for problem in problems {
                    error!("{problem}");
                }
                return ExitCode::FAILURE;
            }
            Err(message) => {
                error!(check = name, %message, "could not check");
                return ExitCode::FAILURE;
            }
        }
    }

    let lint_folder = match target_folder(workspace_root) {
        Ok(folder) => folder.join("lint"),
        Err(message) => {
            error!(%message);
            return ExitCode::FAILURE;
        }
    };
    let failures = Failures::default();
    thread::scope(|scope| {
        scope.spawn(|| {
            for (name, arguments) in LINT_CHECKS {
                failures.unless_any(name, || run_apart(workspace_root, &lint_folder, arguments));
            }
        });
        for (name, arguments) in TEST_CHECKS {
            failures.unless_any(name, || run_shown(workspace_root, arguments));
        }
    });

    let failed = failures.names();
    if failed.is_empty() {
        info!("all required checks passed");
        ExitCode::SUCCESS
    } else {
        error!("failed: {}", failed.join(", "));
        ExitCode::FAILURE
    }
}

/// The checks that failed, shared by both halves so that neither starts
/// another check after a failure.
#[derive(Default)]
struct Failures(Mutex<Vec<&'static str>>);

impl Failures {
    fn unless_any(&self, name: &'static str, check: impl FnOnce() -> Result<(), String>) {
        if !self.names().is_empty() {
            return;
        }
        info!(check = name, "running workspace check");
        if let Err(message) = check() {
            error!(check = name, %message, "workspace check failed");
            self.lock().push(name);
        }
    }

    fn names(&self) -> Vec<&'static str> {
        self.lock().clone()
    }

    fn lock(&self) -> MutexGuard<'_, Vec<&'static str>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Runs Cargo with its output shown as it comes.
fn run_shown(root: &Path, arguments: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .arg("--locked")
        .args(arguments)
        .current_dir(root)
        .status()
        .map_err(|error| format!("could not run cargo: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(status.to_string())
    }
}

/// Runs Cargo beside [`run_shown`]: in a build folder of its own, since two
/// runs in one folder wait for each other, and with its output shown whole
/// when it ends.
fn run_apart(root: &Path, target: &Path, arguments: &[&str]) -> Result<(), String> {
    let mut command = Command::new("cargo");
    command
        .arg("--locked")
        .args(arguments)
        .current_dir(root)
        .env("CARGO_TARGET_DIR", target)
        .stdin(Stdio::null());
    if io::stderr().is_terminal()
        && env::var_os("CARGO_TERM_COLOR").is_none()
        && env::var_os("NO_COLOR").is_none()
    {
        command.env("CARGO_TERM_COLOR", "always");
    }
    let mut output = command
        .output()
        .map_err(|error| format!("could not run cargo: {error}"))?;
    output.stdout.append(&mut output.stderr);
    io::stderr()
        .lock()
        .write_all(&output.stdout)
        .map_err(|error| format!("could not show the output: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(output.status.to_string())
    }
}

/// Cargo's build folder, which Git ignores and `cargo clean` empties.
fn target_folder(root: &Path) -> Result<PathBuf, String> {
    let folder = env::var_os("CARGO_TARGET_DIR").map_or_else(|| root.join("target"), PathBuf::from);
    std::path::absolute(folder)
        .map_err(|error| format!("could not find the target folder: {error}"))
}

#[cfg(test)]
mod tests {
    use super::{Failures, Snapshot, XtaskCommand, parse_command};
    use std::ffi::OsString;

    fn parse(arguments: &[&str]) -> Result<XtaskCommand, String> {
        parse_command(arguments.iter().map(OsString::from))
    }

    #[test]
    fn stats_accepts_no_arguments_after_the_subcommand() {
        assert_eq!(parse(&["stats"]), Ok(XtaskCommand::Stats));
        assert!(parse(&["stats", "--staged"]).is_err());
    }

    #[test]
    fn release_notes_take_one_tag() {
        let tag = XtaskCommand::ReleaseNotes("v0.1.0".to_owned());

        assert_eq!(parse(&["release-notes", "v0.1.0"]), Ok(tag));
        assert!(parse(&["release-notes"]).is_err());
    }

    #[test]
    fn check_takes_the_working_tree_the_index_or_one_commit() {
        let commit = Snapshot::Revision("main".to_owned());

        assert_eq!(parse(&["check"]), Ok(XtaskCommand::Check(None)));
        assert_eq!(
            parse(&["check", "--staged"]),
            Ok(XtaskCommand::Check(Some(Snapshot::Staged)))
        );
        assert_eq!(
            parse(&["check", "--commit", "main"]),
            Ok(XtaskCommand::Check(Some(commit)))
        );
        assert!(parse(&["check", "--commit"]).is_err());
        assert!(parse(&["check", "--stagd"]).is_err());
    }

    #[test]
    fn no_check_starts_after_one_failed() {
        let failures = Failures::default();

        failures.unless_any("first", || Ok(()));
        failures.unless_any("second", || Err("broken".to_owned()));
        failures.unless_any("third", || panic!("must not run"));

        assert_eq!(failures.names(), ["second"]);
    }
}
