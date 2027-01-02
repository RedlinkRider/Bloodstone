//! Text that the host and scripts pass to each other.

use bloodstone::{Call, CallErrorKind, Limits, Natives, Out, Session};

use crate::interface::load;

const SCRIPT: &str = "class T {
    string Kept;

    native static string Given(string a);
    native static void Fill(out string a);
    native static int Length(string a);
    native static int LengthAt(out string a);

    static string Same(string a) { return a; }
    static int Count(string a) { return a.Length(); }
    static string Broken() { return \"a\\xffb\\xc3\"; }
    static string Empty() { string a; return a; }
    static string, int, string Mixed(int n, string a, Vector2 v, string b) {
        return b, n, a .. v;
    }
    static string Ask(string a) { return \"[\" .. Given(a) .. \"]\"; }
    static string Filled(string a) { Fill(a); return a; }
    static string Field() { T t = new(\"T\"); t.Kept = \"old\"; Fill(t.Kept); return t.Kept; }
    static void Nothing() { Fill(null); }
    static int Lengths(string a, int n) { int s; while (n-- > 0) s += Length(a); return s; }
    static int LengthsAt(string a, int n) { int s; while (n-- > 0) s += LengthAt(a); return s; }
    static int Asked(int n) { int s; while (n-- > 0) s += Given(\"x\").Length(); return s; }
}";

type Mixed = (i32, String, [f64; 2], String);

/// Starts a session whose host answers `Given` and `Fill` with its own text.
fn session(limits: Limits) -> (bloodstone::Program, Session<String>) {
    let program = load(&[("t.zs", SCRIPT)]).unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Given", |call: &mut Call<String>, a: String| {
        Ok(call.host().replace('#', &a))
    });
    natives.add("T", "Fill", |call: &mut Call<String>, a: Out<String>| {
        let old = call.get(a)?;
        let new = call.host().replace('#', &old);
        call.set(a, new)
    });
    natives.add("T", "Length", |_: &mut Call<String>, a: String| {
        Ok(i32::try_from(a.len()).unwrap())
    });
    natives.add(
        "T",
        "LengthAt",
        |call: &mut Call<String>, a: Out<String>| Ok(i32::try_from(call.get(a)?.len()).unwrap()),
    );
    let session = Session::start(&program, &natives, limits).unwrap();
    (program, session)
}

#[test]
fn a_text_goes_to_a_script_and_back() {
    let (program, mut session) = session(Limits::default());
    let same = program.function::<(String,), String>("T", "Same").unwrap();
    let count = program.function::<(String,), i32>("T", "Count").unwrap();
    let host = &mut String::new();

    for text in ["", "a", "Hello", "kiváló 🦀", "a\0b"] {
        let result = session.call(&same, (text.to_owned(),), host);
        assert_eq!(result.as_deref(), Ok(text));
        let result = session.call(&count, (text.to_owned(),), host);
        assert_eq!(result, Ok(i32::try_from(text.len()).unwrap()));
    }
    let mixed = program.function::<Mixed, (String, i32, String)>("T", "Mixed");
    let mixed = mixed.unwrap();
    let arguments = (7, "a".to_owned(), [1.0, 2.0], "b".to_owned());
    let expected = ("b".to_owned(), 7, "a(1.00000, 2.00000)".to_owned());
    assert_eq!(session.call(&mixed, arguments, host), Ok(expected));
}

#[test]
fn what_is_not_utf8_is_replaced() {
    let (program, mut session) = session(Limits::default());
    for (name, expected) in [("Broken", "a\u{fffd}b\u{fffd}"), ("Empty", "")] {
        let function = program.function::<(), String>("T", name).unwrap();
        let result = session.call(&function, (), &mut String::new());
        assert_eq!(result.as_deref(), Ok(expected));
    }
}

#[test]
fn native_functions_take_give_and_set_texts() {
    let (program, mut session) = session(Limits::default());
    let host = &mut "<#>".to_owned();
    for (name, expected) in [("Ask", "[<it>]"), ("Filled", "<it>")] {
        let function = program.function::<(String,), String>("T", name).unwrap();
        let result = session.call(&function, ("it".to_owned(),), host);
        assert_eq!(result.as_deref(), Ok(expected));
    }
    let field = program.function::<(), String>("T", "Field").unwrap();
    assert_eq!(session.call(&field, (), host).as_deref(), Ok("<old>"));
    let nothing = program.function::<(), ()>("T", "Nothing").unwrap();
    let error = session.call(&nothing, (), host).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::NullObject);
}

#[test]
fn a_huge_text_of_the_host_needs_too_much_memory() {
    let limits = Limits::default().with_memory(100_000);
    let (program, mut session) = session(limits);
    let huge = || "x".repeat(100_000);
    let host = &mut huge();

    let same = program.function::<(String,), String>("T", "Same").unwrap();
    let ask = program.function::<(String,), String>("T", "Ask").unwrap();
    let filled = program
        .function::<(String,), String>("T", "Filled")
        .unwrap();
    for (function, text) in [
        (&same, huge()),
        (&ask, String::new()),
        (&filled, String::new()),
    ] {
        let error = session.call(function, (text,), host).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooMuchMemory, "{function:?}");
    }
    // Two that fit only alone.
    let mixed = program.function::<Mixed, (String, i32, String)>("T", "Mixed");
    let mixed = mixed.unwrap();
    let half = "x".repeat(50_000);
    let error = session.call(&mixed, (1, half.clone(), [0.0; 2], half), host);
    assert_eq!(error.unwrap_err().kind(), CallErrorKind::TooMuchMemory);
    // The session goes on, and the memory of old texts is used again.
    for _ in 0..20 {
        let text = "x".repeat(40_000);
        assert_eq!(session.call(&same, (text.clone(),), host), Ok(text));
    }
}

#[test]
fn copying_texts_for_the_host_counts_as_instructions() {
    let limits = Limits::default().with_instructions(100_000);
    let (program, mut session) = session(limits);
    for name in ["Lengths", "LengthsAt"] {
        let function = program.function::<(String, i32), i32>("T", name).unwrap();
        let mut run = |length: usize| {
            let text = "x".repeat(length);
            session.call(&function, (text, 1000), &mut String::new())
        };
        assert_eq!(run(10), Ok(10_000));
        let error = run(100_000).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooManyInstructions, "{name}");
    }
    let given = program.function::<(i32,), i32>("T", "Asked").unwrap();
    let mut run = |length| session.call(&given, (1000,), &mut "x".repeat(length));
    assert_eq!(run(10), Ok(10_000));
    // Freeing much longer ones would count as well.
    let error = run(10_000).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
}
