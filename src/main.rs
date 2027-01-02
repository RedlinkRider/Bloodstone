//! The command-line tool of Bloodstone, a thin layer over the library.

use std::ffi::OsString;
use std::io::{self, ErrorKind, IsTerminal, Write};
use std::path::Path;
use std::process::ExitCode;
use std::{env, fs};

use bloodstone::{
    CallError, Excerpt, Limits, LinkError, Natives, Package, Program, ScriptError, Session,
};

const HELP: &str = "\
ZScript for Rust.

Usage: bloodstone [OPTION]
       bloodstone check FILE...
       bloodstone bytecode FILE [CLASS.FUNCTION] [-o OUTPUT]
       bloodstone run FILE CLASS.FUNCTION [VALUE...] [LIMIT...]

Commands:
  check          Show the errors in scripts, which are loaded together in the
                 given order
  bytecode       Show the instructions that a script, or one of its functions,
                 is compiled into
  run            Call a function with these numbers, texts and names, and show
                 its result. It cannot use `native` functions, which only a
                 game has. Without a function, it shows which ones it can call

Limits, each with a default:
  --instructions COUNT   How many instructions may run
  --nested-calls COUNT   How many functions may be running at the same time
  --memory BYTES         How much memory their values may take

Options:
  --             Take everything behind it as a value, also with a `-` in front
  -o, --output   Write the bytecode to a file, which is replaced if it exists
  -h, --help     Show this help
  -V, --version  Show the version

Errors have colors in a terminal, unless the variable NO_COLOR is set.";

/// Ends the errors about a wrong command. The whole help would push the error
/// itself out of sight.
const HINT: &str = "`bloodstone --help` shows how to use it";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let shown: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();
    let words: Vec<&str> = shown.iter().map(AsRef::as_ref).collect();

    let result = match words[..] {
        [] | ["-h" | "--help"] | [_, .., "-h" | "--help"] => print(format_args!("{HELP}\n")),
        ["-V" | "--version"] => print(format_args!("bloodstone {}\n", env!("CARGO_PKG_VERSION"))),
        ["check", ..] => check(arguments.get(1..).unwrap_or_default()),
        ["bytecode", ..] => bytecode(arguments.into_iter().skip(1)),
        ["run", ..] => run(arguments.into_iter().skip(1)),
        _ => Err(format!("unknown arguments: {}\n{HINT}", words.join(" "))),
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
        return Err(format!("`check` needs a script\n{HINT}"));
    }
    load(&read(files)?)?;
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
        _ => return Err(format!("`bytecode` needs one script\n{HINT}")),
    };

    let program = load(&read(std::slice::from_ref(file))?)?;
    let listing = match function {
        None => program.listing(),
        Some(function) => {
            let (class, function) = class_and_function(&function)?;
            let listing = program.function_listing(class, function);
            listing.map_err(|error| error.to_string())?
        }
    };
    match output {
        None => print(format_args!("{listing}")),
        Some(output) => write_file(file.as_ref(), output.as_ref(), format_args!("{listing}")),
    }
}

fn run(mut arguments: impl Iterator<Item = OsString>) -> Result<(), String> {
    let (mut places, mut limits) = (Vec::new(), Limits::default());
    while let Some(argument) = arguments.next() {
        let word = argument.to_string_lossy();
        let mut limit = || {
            let count = arguments.next();
            let count = count.and_then(|it| it.to_str()?.parse::<u32>().ok());
            count.ok_or_else(|| format!("`{word}` needs a number from 0 to {}", u32::MAX))
        };
        match &*word {
            "--" => places.extend(arguments.by_ref()),
            "--instructions" => limits = limits.with_instructions(limit()?.into()),
            "--nested-calls" => limits = limits.with_nested_calls(limit()? as usize),
            "--memory" => limits = limits.with_memory(limit()? as usize),
            // A negative number is no option.
            option if option.starts_with('-') && option.parse::<f64>().is_err() => {
                return Err(unknown_option(option));
            }
            _ => places.push(argument),
        }
    }
    let [file, rest @ ..] = places.as_slice() else {
        return Err(format!("`run` needs a script and a function\n{HINT}"));
    };
    let Some((function, values)) = rest.split_first() else {
        return Err(which_function(file, "`run` needs to know which function")?);
    };
    let function = function.to_string_lossy();
    let Some((class, name)) = function.split_once('.') else {
        let problem = format!("`{function}` is no `Class.Function`");
        return Err(which_function(file, &problem)?);
    };
    let values: Vec<_> = values.iter().map(|it| it.to_string_lossy()).collect();
    let values: Vec<&str> = values.iter().map(AsRef::as_ref).collect();

    let scripts = read(std::slice::from_ref(file))?;
    let program = load(&scripts)?;
    let command = program.command(class, name);
    let command = command.map_err(|error| error.to_string())?;
    let session = Session::start(&program, &Natives::new(), limits);
    let mut session = session.map_err(|error| show_missing(&error, &scripts))?;
    let result = session.run_command(&command, &values, &mut ());
    let result = result.map_err(|error| with_callers(&error))?;
    result.map_or(Ok(()), |text| print(format_args!("{text}\n")))
}

/// Shows which functions only a game has.
fn show_missing(error: &LinkError, scripts: &[Script]) -> String {
    show(error.errors(), error.left_out(), scripts)
}

/// Adds to a problem which functions of the script `run` can call.
fn which_function(file: &OsString, problem: &str) -> Result<String, String> {
    const SHOWN: usize = 20;
    let scripts = read(std::slice::from_ref(file))?;
    let program = load(&scripts)?;
    if let Err(error) = Session::<()>::start(&program, &Natives::new(), Limits::default()) {
        return Err(show_missing(&error, &scripts));
    }
    let possible: Vec<_> = program.commands().collect();
    let Some(first) = possible.first() else {
        return Ok(format!(
            "{problem}, but the script has no `static` function that takes only numbers, \
             texts and names"
        ));
    };
    let mut text = format!("{problem}. It can call:\n");
    for function in possible.iter().take(SHOWN) {
        text.push_str(&format!("  {function}\n"));
    }
    if let more @ 1.. = possible.len().saturating_sub(SHOWN) {
        text.push_str(&format!("  and {more} more\n"));
    }
    let (file, class, name) = (Path::new(file).display(), first.class(), first.name());
    text.push_str(&format!(
        "For example: bloodstone run {file} {class}.{name}"
    ));
    if first.to_string().ends_with("()") {
        return Ok(text);
    }
    text.push_str(" VALUE...");
    Ok(text)
}

/// The error of a call, with the functions that led to it.
fn with_callers(error: &CallError) -> String {
    const SHOWN: usize = 10;
    let mut text = error.to_string();
    let callers = error.trace().get(1..).unwrap_or_default();
    for place in callers.iter().take(SHOWN) {
        let (function, file, line) = (place.function(), place.file(), place.line());
        text.push_str(&format!("\n  called by {function}, {file}:{line}"));
    }
    let more = callers.len().saturating_sub(SHOWN) + error.left_out();
    if more > 0 {
        text.push_str(&format!("\n  and {more} more"));
    }
    text
}

fn class_and_function(text: &str) -> Result<(&str, &str), String> {
    let parts = text.split_once('.');
    parts.ok_or_else(|| "write a function as `Class.Function`".to_owned())
}

fn unknown_option(option: &str) -> String {
    format!("unknown option: {option}\n{HINT}")
}

/// The name and the text of a file.
type Script = (String, String);

fn read(files: &[OsString]) -> Result<Vec<Script>, String> {
    let read = |file: &OsString| {
        let name = Path::new(file).display().to_string();
        match fs::read_to_string(file) {
            Ok(text) => Ok((name, text)),
            Err(error) => Err(format!("cannot read {name}: {error}")),
        }
    };
    files.iter().map(read).collect()
}

/// Loads scripts together. If they have errors, shows each and gives a summary.
fn load(scripts: &[Script]) -> Result<Program, String> {
    let packages = scripts.iter().map(|(name, text)| Package::new(name, text));
    let packages: Vec<_> = packages.collect();
    Program::load(&packages).map_err(|error| show(error.errors(), error.left_out(), scripts))
}

/// Shows each error in its script and gives a summary.
fn show(errors: &[ScriptError], left_out: usize, scripts: &[Script]) -> String {
    let no_colors = env::var_os("NO_COLOR").is_some_and(|it| !it.is_empty());
    let colors = io::stderr().is_terminal() && !no_colors;
    for error in errors {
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
    match (errors.len(), left_out) {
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
