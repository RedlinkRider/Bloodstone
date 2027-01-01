//! Text in scripts, as far as a script cannot test it itself.

use bloodstone::{CallErrorKind, Limits, Natives, Program, Session};

use crate::interface::load;

#[test]
fn work_on_long_texts_counts_as_more_instructions() {
    let script = |length: usize| {
        let text = "x".repeat(length);
        let script = format!(
            "class T {{ static int F(int a) {{ \
             string first = \"{text}\", second = \"{text}y\"; \
             while (a-- > 0) {{ if (first == second) return 1; }} return 0; }} }}"
        );
        load(&[("text.zs", &script)]).unwrap()
    };
    let run = |program: &Program| {
        let limits = Limits::default().with_instructions(10_000);
        let mut session = Session::start(program, &Natives::new(), limits).unwrap();
        let function = program.function::<(i32,), i32>("T", "F").unwrap();
        session.call(&function, (100,), &mut ())
    };

    assert_eq!(run(&script(100)), Ok(0));
    let error = run(&script(100_000)).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
}

// UZDoom 5.0.4 hangs while loading any of these.
#[test]
fn a_text_can_become_a_bool() {
    let script = "class T {
        static bool Same(bool a) { return a; }
        static int F() {
            string first = \"a\", text = \"x\", empty;
            bool found = text, other = empty;
            return found * 1000 + other * 100 + (Same(text) && !empty) * 10 + (!text || Same(empty));
        }
    }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(), i32>("T", "F").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    assert_eq!(session.call(&function, (), &mut ()), Ok(1010));
}

#[test]
fn an_error_points_at_all_parts_of_a_text() {
    let script = "class T { static int F() { return \"ab\" \"cd\"; } }";
    let error = load(&[("text.zs", script)]).unwrap_err();

    assert_eq!(&script[error.errors()[0].range()], "\"ab\" \"cd\"");
}
