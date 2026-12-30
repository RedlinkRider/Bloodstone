//! The command-line tool of Bloodstone, a thin layer over the library.

use std::env;
use std::process::ExitCode;

const HELP: &str = "\
ZScript for Rust. Bloodstone cannot read or run any script yet.

Usage: bloodstone [OPTION]

Options:
  -h, --help     Show this help
  -V, --version  Show the version";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(|it| it.to_string_lossy()).collect();
    let arguments: Vec<&str> = arguments.iter().map(AsRef::as_ref).collect();

    match arguments[..] {
        [] | ["-h" | "--help"] => println!("{HELP}"),
        ["-V" | "--version"] => println!("bloodstone {}", env!("CARGO_PKG_VERSION")),
        _ => {
            eprintln!(
                "error: unknown arguments: {}\n\n{HELP}",
                arguments.join(" ")
            );
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}
