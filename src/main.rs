//! The command-line tool of Bloodstone, a thin layer over the library.

use std::ffi::OsString;
use std::io::{self, ErrorKind, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use bloodstone::{Excerpt, LoadError, Package, Program};

const HELP: &str = "\
ZScript for Rust.

Usage: bloodstone [OPTION]
       bloodstone check FILE...
       bloodstone bytecode FILE [CLASS.FUNCTION] [-o OUTPUT]

Commands:
  check          Show the errors in scripts, which are loaded together in the
                 given order
  bytecode       Show the instructions that a script, or one of its functions,
                 is compiled into

Options:
  -o, --output   Write the bytecode to a file, which is replaced if it exists
  -h, --help     Show this help
  -V, --version  Show the version

Errors have colors in a terminal, unless the variable NO_COLOR is set.";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let shown: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();
    let words: Vec<&str> = shown.iter().map(AsRef::as_ref).collect();

    let result = match words[..] {
        [] | ["-h" | "--help"] => print(format_args!("{HELP}\n")),
        ["-V" | "--version"] => print(format_args!("bloodstone {}\n", env!("CARGO_PKG_VERSION"))),
        ["check", ..] => check(arguments.get(1..).unwrap_or_default()),
        ["bytecode", ..] => bytecode(arguments.into_iter().skip(1)),
        _ => Err(format!("unknown arguments: {}\n\n{HELP}", words.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            print_error(format_args!("error: {message}\n"));
            ExitCode::FAILURE
        }
    }
}

fn check(files: &[OsString]) -> Result<(), String> {
    let option = files
        .iter()
        .find(|it| it.to_string_lossy().starts_with('-'));
    if let Some(option) = option {
        return Err(unknown_option(&option.to_string_lossy()));
    }
    if files.is_empty() {
        return Err(format!("`check` needs a script\n\n{HELP}"));
    }
    load(files)?;
    print(format_args!("no errors found\n"))
}

fn bytecode(mut arguments: impl Iterator<Item = OsString>) -> Result<(), String> {
    let (mut places, mut output) = (Vec::new(), None);
    while let Some(argument) = arguments.next() {
        match argument.to_str() {
            Some("-o" | "--output") => {
                let file = arguments.next().ok_or("`--output` needs a file")?;
                output = Some(file);
            }
            Some(option) if option.starts_with('-') => {
                return Err(unknown_option(option));
            }
            _ => places.push(argument),
        }
    }
    let (file, function) = match places.as_slice() {
        [file] => (file, None),
        [file, function] => (file, Some(function.to_string_lossy())),
        _ => return Err(format!("`bytecode` needs one script\n\n{HELP}")),
    };

    let program = load(std::slice::from_ref(file))?;
    let listing = match function {
        None => program.listing(),
        Some(function) => {
            let parts = function.split_once('.');
            let (class, function) = parts.ok_or("write a function as `Class.Function`")?;
            let listing = program.function_listing(class, function);
            listing.map_err(|error| error.to_string())?
        }
    };
    match output {
        None => print(format_args!("{listing}")),
        Some(output) => write_file(file.as_ref(), output.as_ref(), format_args!("{listing}")),
    }
}

fn unknown_option(option: &str) -> String {
    format!("unknown option: {option}\n\n{HELP}")
}

/// Loads scripts together. If they have errors, shows each and gives a summary.
fn load(files: &[OsString]) -> Result<Program, String> {
    let read = |file: &OsString| {
        let name = Path::new(file).display().to_string();
        match fs::read_to_string(file) {
            Ok(text) => Ok((name, text)),
            Err(error) => Err(format!("cannot read {name}: {error}")),
        }
    };
    let scripts = files.iter().map(read).collect::<Result<Vec<_>, _>>()?;
    let packages = scripts.iter().map(|(name, text)| Package::new(name, text));
    let packages: Vec<_> = packages.collect();
    Program::load(&packages).map_err(|error| show(&error, &scripts))
}

/// Shows each error in its script and gives a summary.
fn show(error: &LoadError, scripts: &[(String, String)]) -> String {
    let no_colors = env::var_os("NO_COLOR").is_some_and(|it| !it.is_empty());
    let colors = io::stderr().is_terminal() && !no_colors;
    let shown = error.errors();
    for error in shown {
        let script = scripts.iter().find(|(name, _)| name == error.file());
        let text = script.map_or("", |(_, text)| text);
        let excerpt = Excerpt::new(error.file(), text, error.range(), error.message());
        let excerpt = if colors {
            excerpt.with_colors()
        } else {
            excerpt
        };
        print_error(format_args!("{excerpt}\n\n"));
    }
    match (shown.len(), error.left_out()) {
        (1, 0) => "found 1 error".to_owned(),
        (count, 0) => format!("found {count} errors"),
        (count, more) => format!("found {} errors, {count} of them shown", count + more),
    }
}

/// Writes to the standard error output. If that fails, nobody can be told.
fn print_error(text: std::fmt::Arguments<'_>) {
    let _unwritten = io::stderr().lock().write_fmt(text);
}

/// Writes to the standard output. A reader such as `head`, which stops early,
/// is no failure.
fn print(text: std::fmt::Arguments<'_>) -> Result<(), String> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    match out.write_fmt(text).and_then(|()| out.flush()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => {
            Err(format!("cannot write the output: {error}"))
        }
        _ => Ok(()),
    }
}

/// Writes to a file, unless that would replace the script itself.
fn write_file(script: &Path, output: &Path, text: std::fmt::Arguments<'_>) -> Result<(), String> {
    let failed = |error| format!("cannot write {}: {error}", output.display());
    if let (Ok(script), Ok(output)) = (script.canonicalize(), output.canonicalize())
        && script == output
    {
        return Err("the output would replace the script".to_owned());
    }
    let mut out = io::BufWriter::new(fs::File::create(output).map_err(failed)?);
    let written = out.write_fmt(text).and_then(|()| out.flush());
    written.map_err(failed)
}
