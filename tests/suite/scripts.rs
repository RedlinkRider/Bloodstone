//! Loads every script in `tests/scripts` and compares what happens with what
//! the script itself says.

use std::fs;
use std::path::{Path, PathBuf};

use bloodstone::{Call, CallError, Limits, Natives, Package, Program, Session};

use crate::interface::load;

/// Every script below `folder` with its path, in a fixed order.
pub(crate) fn scripts_in(folder: &str) -> Vec<(String, String)> {
    let mut scripts = Vec::new();
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path: PathBuf = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|it| it == "zs") {
                let text = fs::read_to_string(&path).unwrap();
                scripts.push((path.display().to_string(), text));
            }
        }
    }
    assert!(!scripts.is_empty(), "no scripts in {folder}");
    scripts.sort();
    scripts
}

/// The errors that a script announces: `// ERROR: message` at the end of the
/// faulty line, once for each error in it.
fn announced(file: &str, text: &str) -> Vec<String> {
    let lines = (1..).zip(text.lines());
    let errors = lines.flat_map(|(line, text)| {
        let messages = text.split("// ERROR: ").skip(1);
        messages.map(move |message| format!("{file}:{line}: {}", message.trim_end()))
    });
    errors.collect()
}

#[test]
fn faulty_scripts_give_exactly_the_errors_they_announce() {
    let mut failures = Vec::new();
    for (file, text) in scripts_in("tests/scripts/errors") {
        let mut expected = announced(&file, &text);
        assert!(!expected.is_empty(), "{file} announces no error");
        let mut found = match Program::load(&[Package::new(&file, &text)]) {
            Ok(_) => Vec::new(),
            Err(error) => error.errors().iter().map(ToString::to_string).collect(),
        };
        expected.sort();
        found.sort();
        if found != expected {
            failures.push(format!(
                "announced:\n  {}\nfound:\n  {}",
                expected.join("\n  "),
                found.join("\n  ")
            ));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Runs `Checks.Run` of a script, which calls `Test.Equal` for everything it
/// checks. Gives the number of checks, or what went wrong.
fn run(file: &str, text: &str) -> Result<usize, String> {
    let test = include_str!("../scripts/test.zs");
    let program = load(&[("test.zs", test), (file, text)]).map_err(|it| it.to_string())?;
    let run = program.function::<(), ()>("Checks", "Run");
    let run = run.map_err(|it| format!("{file}: {it}"))?;
    let mut natives = Natives::new();
    natives.add(
        "Test",
        "Equal",
        |call: &mut Call<usize>, actual: i32, expected: i32| {
            *call.host() += 1;
            if actual == expected {
                return Ok(());
            }
            let message = format!("got {actual} instead of {expected}");
            Err(CallError::new(&message))
        },
    );
    let session = Session::start(&program, &natives, Limits::default());
    let mut checks = 0;
    let result = session
        .map_err(|it| it.to_string())?
        .call(&run, (), &mut checks);
    result.map_err(|it| it.to_string())?;
    if checks == 0 {
        return Err(format!("{file} checks nothing"));
    }
    Ok(checks)
}

#[test]
fn scripts_find_what_they_expect() {
    let scripts = scripts_in("tests/scripts/run");
    let results = scripts
        .iter()
        .filter_map(|(file, text)| run(file, text).err());
    let failures: Vec<_> = results.collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn a_failing_script_is_noticed() {
    let result = |body| {
        run(
            "a.zs",
            &format!("class Checks {{ static void Run() {{\n{body} }} }}"),
        )
    };

    assert_eq!(result("Test.Equal(1, 1); Test.Equal(2, 2);"), Ok(2));
    assert_eq!(
        result("Test.Equal(1, 1);\nTest.Equal(1, 2);"),
        Err("a.zs:3: got 1 instead of 2, in Checks.Run".to_owned())
    );
    assert_eq!(result(""), Err("a.zs checks nothing".to_owned()));
    assert!(run("a.zs", "class Checks {}").is_err());
}
