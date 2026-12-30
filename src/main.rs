//! The command-line tool of Bloodstone, a thin layer over the library.

use std::ffi::OsString;
use std::io::{self, ErrorKind, Write};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use bloodstone::{Package, Program};

const HELP: &str = "\
ZScript for Rust.

Usage: bloodstone [OPTION]
       bloodstone bytecode FILE [CLASS.FUNCTION] [-o OUTPUT]

Commands:
  bytecode       Show the instructions that a script, or one of its functions,
                 is compiled into

Options:
  -o, --output   Write them to a file, which is replaced if it exists
  -h, --help     Show this help
  -V, --version  Show the version";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let shown: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();
    let words: Vec<&str> = shown.iter().map(AsRef::as_ref).collect();

    let result = match words[..] {
        [] | ["-h" | "--help"] => print(format_args!("{HELP}\n")),
        ["-V" | "--version"] => print(format_args!("bloodstone {}\n", env!("CARGO_PKG_VERSION"))),
        ["bytecode", ..] => bytecode(arguments.into_iter().skip(1)),
        _ => Err(format!("unknown arguments: {}\n\n{HELP}", words.join(" "))),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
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
                return Err(format!("unknown option: {option}\n\n{HELP}"));
            }
            _ => places.push(argument),
        }
    }
    let (file, function) = match places.as_slice() {
        [file] => (file, None),
        [file, function] => (file, Some(function.to_string_lossy())),
        _ => return Err(format!("`bytecode` needs one script\n\n{HELP}")),
    };

    let name = Path::new(file).display().to_string();
    let text = fs::read_to_string(file).map_err(|error| format!("cannot read {name}: {error}"))?;
    let program = Program::load(&[Package::new(&name, &text)])
        .map_err(|error| format!("this script has mistakes\n{error}"))?;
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
