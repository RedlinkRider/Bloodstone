//! Runs the command-line tool as its users do.

use std::process::{Command, Output};

fn bloodstone(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bloodstone"))
        .args(arguments)
        .output()
        .unwrap()
}

#[test]
fn help_and_version_go_to_standard_output() {
    for (argument, expected) in [
        ("--help", "Usage: bloodstone"),
        ("--version", env!("CARGO_PKG_VERSION")),
    ] {
        let output = bloodstone(&[argument]);

        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn unknown_arguments_fail_and_are_named() {
    let output = bloodstone(&["rules.zs", "--myflag"]);

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("rules.zs --myflag"));
}
