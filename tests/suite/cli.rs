//! Runs the command-line tool as its users do.

use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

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

const ATTACK: &str = "\
void Rules.Attack(int r0, int r1)
   0  samples/rules.zs:8  sub.int   r2 = r0 - r1
   1  samples/rules.zs:8  native    Rules.Hurt(r2)
   2  samples/rules.zs:9  return
";

/// Runs the tool and gives the standard output, or the errors if it failed.
fn shown(arguments: &[&str]) -> Result<String, String> {
    let output = bloodstone(arguments);
    let text = |bytes| String::from_utf8(bytes).unwrap();
    if output.status.success() {
        assert!(output.stderr.is_empty());
        return Ok(text(output.stdout));
    }
    assert!(output.stdout.is_empty());
    Err(text(output.stderr))
}

fn bytecode(arguments: &[&str]) -> Result<String, String> {
    shown(&[&["bytecode"], arguments].concat())
}

/// A new file for one test.
fn temporary(name: &str) -> PathBuf {
    let path = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_file(&path);
    path
}

#[test]
fn the_bytecode_of_a_script_or_a_function_is_shown() {
    let all = format!("native void Rules.Hurt(int r0)\n\n{ATTACK}");

    assert_eq!(bytecode(&["samples/rules.zs"]), Ok(all));
    assert_eq!(
        bytecode(&["samples/rules.zs", "rules.ATTACK"]),
        Ok(ATTACK.to_owned())
    );
    assert_eq!(
        bytecode(&["samples/rules.zs", "Rules.Hurt"]),
        Ok("native void Rules.Hurt(int r0)\n".to_owned())
    );
}

#[test]
fn the_bytecode_can_go_to_a_file_but_not_over_the_script() {
    let output = temporary("attack.txt");
    let path = output.to_str().unwrap();
    for option in ["-o", "--output"] {
        fs::write(&output, "x".repeat(10_000)).unwrap();
        let shown = bytecode(&[option, path, "samples/rules.zs", "Rules.Attack"]);
        assert_eq!(shown, Ok(String::new()));
        assert_eq!(fs::read_to_string(&output).unwrap(), ATTACK);
    }

    let script = temporary("script.zs");
    fs::write(&script, "class A {}").unwrap();
    let path = script.to_str().unwrap();
    let error = bytecode(&[path, "-o", path]).unwrap_err();
    assert!(error.contains("would replace the script"), "{error}");
    assert_eq!(fs::read_to_string(&script).unwrap(), "class A {}");
}

#[test]
fn mistakes_in_a_bytecode_command_are_explained() {
    let faulty = temporary("faulty.zs");
    fs::write(&faulty, "class A\n{ static int F() { return b; } }").unwrap();
    let rules = "samples/rules.zs";
    for (arguments, expected) in [
        (vec![], "needs one script"),
        (vec![rules, "Rules.Attack", "more"], "needs one script"),
        (vec![rules, "-x"], "unknown option: -x"),
        (vec![rules, "-o"], "`--output` needs a file"),
        (vec!["missing.zs"], "cannot read missing.zs: "),
        (
            vec![rules, "Attack"],
            "write a function as `Class.Function`",
        ),
        (vec![rules, "Rules.Missing"], "has no function `Missing`"),
        (vec![rules, "-o", "missing/folder"], "cannot write missing"),
        (
            vec![faulty.to_str().unwrap()],
            "faulty.zs:2:27\n  |\n2 | { static int F() { return b; } }\n  |                           ^\n\nerror: found 1 error\n",
        ),
    ] {
        let error = bytecode(&arguments).unwrap_err();
        assert!(error.starts_with("error: "), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

fn check(arguments: &[&str]) -> Result<String, String> {
    shown(&[&["check"], arguments].concat())
}

#[test]
fn scripts_are_checked_together_in_their_order() {
    let test = "tests/scripts/test.zs";
    let calls = "tests/scripts/run/calls/calls.zs";
    assert_eq!(check(&[test, calls]), Ok("no errors found\n".to_owned()));
    // Without the class `Test`.
    assert!(check(&[calls]).unwrap_err().contains("--> tests/scripts"));
}

#[test]
fn each_error_is_shown_in_its_own_script() {
    let [first, second] = ["first.zs", "second.zs"].map(temporary);
    fs::write(&first, "class A { static int F() { return one; } }").unwrap();
    fs::write(&second, "class B\n{\n\tstatic int F() { return two; }\n}").unwrap();
    let [one, two] = [&first, &second].map(|it| it.to_str().unwrap());

    let expected = format!(
        "\
error: unknown name `one`
 --> {one}:1:35
  |
1 | class A {{ static int F() {{ return one; }} }}
  |                                   ^^^

error: unknown name `two`
 --> {two}:3:26
  |
3 |     static int F() {{ return two; }}
  |                             ^^^

error: found 2 errors
"
    );
    assert_eq!(check(&[one, two]), Err(expected));
}

#[test]
fn many_errors_are_counted_but_not_all_shown() {
    let script = temporary("many.zs");
    let calls = "F(x); ".repeat(150);
    fs::write(
        &script,
        format!("class A {{ static void F() {{ {calls} }} }}"),
    )
    .unwrap();
    let error = check(&[script.to_str().unwrap()]).unwrap_err();

    assert!(error.ends_with("\nerror: found 150 errors, 100 of them shown\n"));
    assert_eq!(error.matches("unknown name").count(), 100);
}

#[test]
fn mistakes_in_a_check_command_are_explained() {
    for (arguments, expected) in [
        (vec![], "`check` needs a script"),
        (vec!["samples/rules.zs", "-x"], "unknown option: -x"),
        (
            vec!["samples/rules.zs", "missing.zs"],
            "cannot read missing.zs: ",
        ),
    ] {
        let error = check(&arguments).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

/// As with `bloodstone bytecode large.zs | head`.
#[test]
fn a_reader_that_stops_early_is_no_failure() {
    let script = temporary("large.zs");
    let functions = (0..20_000).map(|index| format!("static void F{index}() {{}}\n"));
    let text = format!("class A {{ {} }}", functions.collect::<String>());
    fs::write(&script, text).unwrap();

    let mut tool = Command::new(env!("CARGO_BIN_EXE_bloodstone"))
        .arg("bytecode")
        .arg(&script)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut start = [0; 10];
    let mut stdout = tool.stdout.take().unwrap();
    stdout.read_exact(&mut start).unwrap();
    drop(stdout);
    let output = tool.wait_with_output().unwrap();

    assert_eq!(&start, b"void A.F0(");
    assert!(output.stderr.is_empty());
    assert!(output.status.success());
}
