//! Damaged and hostile scripts, which must never crash or hang Bloodstone.
//! A crash fails the test, and a hang is noticed by whoever runs it.

use std::thread;

use bloodstone::{Excerpt, Limits, Natives, Package, Program, Session};

use crate::interface::load;
use crate::scripts::scripts_in;

/// Loads a script for the sake of surviving it. Its errors have to point at
/// whole characters of its text, on the line that they name.
fn survive(text: &str) {
    let Err(error) = Program::load(&[Package::new("damaged.zs", text)]) else {
        return;
    };
    assert!(!error.to_string().is_empty());
    for error in error.errors() {
        assert!(text.get(error.range()).is_some(), "{error}");
        let before = &text.as_bytes()[..error.range().start];
        let line = 1 + before.iter().filter(|&&byte| byte == b'\n').count();
        assert_eq!(line, error.line(), "{error}");

        let excerpt = Excerpt::new(error.file(), text, error.range(), error.message());
        let shown = excerpt.to_string();
        let place = format!("damaged.zs:{line}:");
        assert!(shown.lines().count() == 5 && shown.contains(&place));
    }
}

#[test]
fn scripts_cut_off_anywhere() {
    for (_, text) in scripts_in("samples") {
        for (end, _) in text.char_indices() {
            survive(&text[..end]);
        }
    }
}

#[test]
fn scripts_with_a_character_changed() {
    for (_, text) in scripts_in("samples") {
        for (index, character) in text.char_indices() {
            for other in [
                "", "\"", "'", "/*", "(", "}", "0", ".", "\\", "\0", "\u{e9}",
            ] {
                let after = &text[index + character.len_utf8()..];
                survive(&format!("{}{other}{after}", &text[..index]));
            }
        }
    }
}

#[test]
fn long_and_deep_scripts() {
    let repeated = |part: &str, times| part.repeat(times);
    let function = |value: &str| format!("class A {{ static int F() {{ return {value}; }} }}");

    survive(&function(&format!(
        "{}1{}",
        repeated("(", 10_000),
        repeated(")", 10_000)
    )));
    survive(&format!(
        "class A {{ static void F() {{ {} {} }} }}",
        repeated("{", 10_000),
        repeated("}", 10_000)
    ));
    survive(&function(&format!("1{}", repeated(" + 1", 100_000))));
}

/// Each constant needs the next one, down to the last.
#[test]
fn a_long_row_of_constants() {
    let row = |last: &str| {
        let mut script: String = (0..100_000)
            .map(|index| format!("const C{index} = C{} + 1;\n", index + 1))
            .collect();
        script.push_str(&format!("const C100000 = {last};\n"));
        script + "class A { static int F() { return C0; } }"
    };

    let program = load(&[("row.zs", &row("1"))]).unwrap();
    let last = program.function::<(), i32>("A", "F").unwrap();
    let mut session = Session::<()>::start(&program, &Natives::new(), Limits::default()).unwrap();
    assert_eq!(session.call(&last, (), &mut ()), Ok(100_001));
    let error = load(&[("row.zs", &row("C0"))]).unwrap_err();
    assert_eq!(error.errors().len(), 1);
}

/// Each part repeated a million times, side by side because that takes long.
#[test]
fn endless_repetitions() {
    let parts = [
        "$",
        "\"",
        "\\\"",
        "'",
        "/*",
        "/",
        "#",
        ".",
        "0x",
        "1.",
        "9",
        "a",
        "\u{e9}",
        "{",
        "}",
        "class A {",
        "class A; int F() {",
        "F(",
        "a.",
        "return ",
    ];
    thread::scope(|scope| {
        for part in parts {
            scope.spawn(move || survive(&part.repeat(1_000_000)));
        }
    });
}
