//! Loads every script in `tests/scripts` and compares what happens with what
//! the script itself says.

use std::fs;
use std::path::{Path, PathBuf};

use bloodstone::{Package, Program};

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
