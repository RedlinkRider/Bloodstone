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

/// Runs `run` with a script and more arguments, separated by spaces.
fn run(script: &str, arguments: &str) -> Result<String, String> {
    let arguments: Vec<_> = arguments.split_whitespace().collect();
    shown(&[&["run", script], &arguments[..]].concat())
}

const ADD: &str = "samples/add.zs";

#[test]
fn a_function_is_run_with_numbers() {
    assert_eq!(run(ADD, "Numbers.Add 2 3"), Ok("5\n".to_owned()));
    assert_eq!(run(ADD, "numbers.ADD -2 -3"), Ok("-5\n".to_owned()));
}

/// The lines are those of UZDoom 5.0.4.
#[test]
fn the_sample_with_text_runs_as_in_uzdoom() {
    let script = "samples/talk.zs";
    for (who, mood, expected) in [
        (
            "Ann",
            "angry",
            "Imp      1: WHO ISSS THISSS? ANN!\nBaron    1: Hello...\nBaron    2: HELLO, ANN!\n",
        ),
        (
            "Ann",
            "None",
            "Imp      1: Who isss thisss? Ann.\nBaron    1: Hello, Ann.\nBaron    2: HELLO, ANN!\n",
        ),
        (
            "Zoé",
            "Gloomy",
            "Imp      1: Who isss thisss? Zoé, says the Gloomy one.\nBaron    1: Hello, Zoé.\nBaron    2: HELLO, ZOÉ!\n",
        ),
    ] {
        let found = shown(&["run", script, "Talk.Greet", who, mood]);
        assert_eq!(found, Ok(expected.to_owned()));
    }
}

#[test]
fn a_function_is_run_with_texts_and_names() {
    let script = temporary("talk.zs");
    let text = "class Talk {
        static string Greet(string who, name kind) { return \"<\" .. who .. \", \" .. kind .. \">\"; }
        static double, bool Both(double a, bool b) { return a * 2, !b; }
        static void Nothing(string a) {}
        static string Hostile() { return \"\\x1b[2Ja\\nb\"; }
    }";
    fs::write(&script, text).unwrap();
    let script = script.to_str().unwrap();
    let run = |arguments: &[&str]| shown(&[&["run", script], arguments].concat());

    for (arguments, expected) in [
        (&["Talk.Greet", "Ann Lee", "Imp"][..], "<Ann Lee, Imp>\n"),
        (&["Talk.Greet", "", "-5"], "<, -5>\n"),
        (&["Talk.Greet", "--", "--memory", "-x"], "<--memory, -x>\n"),
        (&["Talk.Both", "-0.25", "true"], "-0.5, false\n"),
        (&["Talk.Nothing", "a"], ""),
        (&["Talk.Hostile"], "\\u{1b}[2Ja\nb\n"),
    ] {
        assert_eq!(run(arguments), Ok(expected.to_owned()), "{arguments:?}");
    }
    let error = run(&["Talk.Greet", "-x", "Imp"]).unwrap_err();
    assert!(error.contains("unknown option: -x"), "{error}");
}

#[test]
fn each_limit_of_a_run_can_be_set() {
    let script = temporary("endless.zs");
    let text = "class A {\nstatic void F() { F(); }\nstatic void Run() { F(); }\nstatic void G(int a) { G(a); }\n}";
    fs::write(&script, text).unwrap();
    let script = script.to_str().unwrap();

    let expected = format!(
        "error: {script}:2: too many nested calls, in A.F\n{}  and 189 more\n",
        format!("  called by A.F, {script}:2\n").repeat(10)
    );
    assert_eq!(run(script, "A.Run --nested-calls 200"), Err(expected));
    let expected = format!(
        "error: {script}:2: the call takes too long, in A.F\n  \
         called by A.F, {script}:2\n  called by A.Run, {script}:3\n"
    );
    assert_eq!(run(script, "--instructions 2 A.Run"), Err(expected));
    let error = run(script, "A.G 1 --memory 3000").unwrap_err();
    assert!(error.contains("too much memory"), "{error}");
}

#[test]
fn mistakes_in_a_run_command_are_explained() {
    let (rules, limit) = ("samples/rules.zs", "` needs a number from 0 to 4294967295");
    for (script, arguments, expected) in [
        (
            ADD,
            "",
            "error: `run` needs to know which function. It can call:\n  \
             int Numbers.Add(int, int)\n\
             For example: bloodstone run samples/add.zs Numbers.Add VALUE...\n",
        ),
        (
            "samples/duel.zs",
            "Whole",
            "error: `Whole` is no `Class.Function`. It can call:\n  \
             int Duel.Whole()\n\
             For example: bloodstone run samples/duel.zs Duel.Whole\n",
        ),
        (rules, "", "4 |     native static void Hurt"),
        ("missing.zs", "", "cannot read missing.zs: "),
        (
            ADD,
            "Numbers.Missing",
            "error: the class `Numbers` has no function `Missing`",
        ),
        (
            ADD,
            "Numbers.Add 1 x",
            "`Numbers.Add` needs an `int`, but `x` is none",
        ),
        (ADD, "Numbers.Add 1 2147483648", "but `2147483648` is none"),
        (
            ADD,
            "Numbers.Add 1",
            "error: `Numbers.Add` takes 2 arguments, found 1",
        ),
        (
            ADD,
            "Numbers.Add 1 2 3 4 5 6 7 8 9",
            "takes 2 arguments, found 9",
        ),
        (ADD, "Numbers.Add 1 2 --fast", "unknown option: --fast"),
        (
            ADD,
            "Numbers.Add 1 2 --instructions",
            &format!("--instructions{limit}"),
        ),
        (
            ADD,
            "Numbers.Add 1 2 --memory -1",
            &format!("--memory{limit}"),
        ),
        (
            rules,
            "Rules.Hurt 1",
            "is `native`, so it is no script function",
        ),
        (
            rules,
            "Rules.Attack 40 15",
            "4 |     native static void Hurt",
        ),
        ("missing.zs", "A.F", "cannot read missing.zs: "),
    ] {
        let error = run(script, arguments).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn only_functions_that_run_can_call_are_offered() {
    let script = temporary("offered.zs");
    let functions = (0..21).map(|index| format!("static void F{index}(int a) {{}}\n"));
    let others =
        "void G() {} static bool H(A a) { return true; } static A I(double a) { return null; }";
    let text = format!("class A {{ {others} {} }}", functions.collect::<String>());
    fs::write(&script, text).unwrap();
    let path = script.to_str().unwrap();
    let error = run(path, "").unwrap_err();
    assert!(error.contains("can call:\n  void A.F0(int)\n"), "{error}");
    assert!(
        error.contains("  void A.F19(int)\n  and 1 more\nFor"),
        "{error}"
    );

    fs::write(&script, format!("class A {{ {others} }}")).unwrap();
    let error = run(path, "").unwrap_err();
    assert!(
        error.contains("no `static` function that takes only"),
        "{error}"
    );
}

#[test]
fn help_is_shown_for_each_command_and_errors_only_point_to_it() {
    let help = shown(&["--help"]).unwrap();
    for command in ["check", "bytecode", "run"] {
        assert_eq!(shown(&[command, "--help"]).as_ref(), Ok(&help));
        let error = shown(&[command, "--wrong"]).unwrap_err();
        assert!(error.ends_with("--wrong\n`bloodstone --help` shows how to use it\n"));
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
