//! `cargo xtask release-notes`: the text of a version's GitHub Release, which is
//! its entry in the changelog with a link to what changed.

use std::fs;
use std::path::Path;
use std::process::ExitCode;

use tracing::error;

const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Prints the notes for `tag`, such as `v0.1.0`.
pub(crate) fn run(root: &Path, tag: &str) -> ExitCode {
    let read =
        |name| fs::read_to_string(root.join(name)).map_err(|error| format!("{name}: {error}"));
    let notes = read("CHANGELOG.md").and_then(|changelog| {
        let manifest = read("Cargo.toml")?;
        check_version(&manifest, tag)?;
        notes(&changelog, tag)
    });
    match notes {
        Ok(notes) => {
            println!("{notes}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            error!(%message, "there are no release notes");
            ExitCode::FAILURE
        }
    }
}

/// A tag has to name the version that the package has.
fn check_version(manifest: &str, tag: &str) -> Result<(), String> {
    let mut lines = manifest.lines().skip_while(|line| *line != "[package]");
    let version = lines.find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'));
    let version = version.ok_or("Cargo.toml names no version of the package")?;
    if tag.strip_prefix('v') == Some(version) {
        Ok(())
    } else {
        Err(format!(
            "the tag is {tag}, but the package has the version {version}"
        ))
    }
}

fn notes(changelog: &str, tag: &str) -> Result<String, String> {
    let mut entries = changelog.split("\n## ").skip(1);
    let entry = entries.find_map(|entry| entry.strip_prefix(tag)?.strip_prefix('\n'));
    let entry = entry.ok_or_else(|| format!("the changelog has no entry for {tag}"))?;
    // The newest comes first, so the next one is the version before.
    let before = entries.next().and_then(|entry| entry.lines().next());
    let changes = before.map_or_else(
        || format!("[All commits]({REPOSITORY}/commits/{tag})"),
        |before| format!("[All changes since {before}]({REPOSITORY}/compare/{before}...{tag})"),
    );
    Ok(format!("{}\n\n{changes}", entry.trim()))
}

#[cfg(test)]
mod tests {
    use super::{check_version, notes};

    const CHANGELOG: &str = "# Changelog\n\n## Unreleased\n\n- Later.\n\n\
        ## v0.1.1\n\nReleased on 2027-02-01.\n\n### Features\n\n- More.\n\n\
        ## v0.1.0\n\nReleased on 2027-01-01.\n";

    #[test]
    fn notes_are_the_entry_and_a_comparison() {
        assert_eq!(
            notes(CHANGELOG, "v0.1.1").unwrap(),
            "Released on 2027-02-01.\n\n### Features\n\n- More.\n\n\
             [All changes since v0.1.0](https://github.com/RedlinkRider/Bloodstone/compare/v0.1.0...v0.1.1)"
        );
    }

    #[test]
    fn the_first_version_links_to_its_commits() {
        assert_eq!(
            notes(CHANGELOG, "v0.1.0").unwrap(),
            "Released on 2027-01-01.\n\n\
             [All commits](https://github.com/RedlinkRider/Bloodstone/commits/v0.1.0)"
        );
    }

    #[test]
    fn a_version_without_an_entry_has_no_notes() {
        assert!(notes(CHANGELOG, "v0.1").is_err());
        assert!(notes(CHANGELOG, "v0.2.0").is_err());
    }

    #[test]
    fn the_tag_has_to_name_the_version_of_the_package() {
        let manifest = "[workspace.package]\nversion = \"9.0.0\"\n\n\
            [package]\nname = \"bloodstone\"\nversion = \"0.1.0\"\n";

        assert_eq!(check_version(manifest, "v0.1.0"), Ok(()));
        assert!(check_version(manifest, "0.1.0").is_err());
        assert!(check_version(manifest, "v9.0.0").is_err());
    }
}
