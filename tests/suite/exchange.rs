//! Text and names that the host and scripts pass to each other.

use std::collections::{BTreeSet, HashSet};

use bloodstone::{Call, CallErrorKind, Limits, Name, Natives, Object, Out, Program, Session};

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
fn session(limits: Limits) -> (Program, Session<String>) {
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

const NAMES: &str = "class N {
    native static name Given(name a);
    native static void Fill(out name a);

    static name Same(name a) { return a; }
    static name Unset() { name a; return a; }
    static name Empty() { return ''; }
    static name Kumquat() { return 'Kumquat'; }
    static bool IsKumquat(name a) { return a == 'KUMQUAT'; }
    static name, name Both(name a, string b) { return a, b; }
    static name Asked(name a) { return Given(a); }
    static name Filled(name a) { Fill(a); return a; }
    static int Count(name a, int n) { int s; while (n-- > 0) s += Given(a) == a; return s; }
}";

/// A host that always answers with its own name, if it has one.
fn names(limits: Limits) -> (Program, Session<Option<Name>>) {
    let program = load(&[("n.zs", NAMES)]).unwrap();
    let mut natives = Natives::new();
    natives.add("N", "Given", |call: &mut Call<Option<Name>>, a: Name| {
        Ok(call.host().clone().unwrap_or(a))
    });
    natives.add(
        "N",
        "Fill",
        |call: &mut Call<Option<Name>>, a: Out<Name>| {
            let old = call.get(a)?;
            call.set(a, Name::new(&format!("{old}!")))
        },
    );
    let session = Session::start(&program, &natives, limits).unwrap();
    (program, session)
}

#[test]
fn names_are_the_same_in_any_case_for_the_host() {
    let imp = Name::new("Imp");
    assert_eq!(imp, Name::from("iMP"));
    assert!(imp == *"IMP" && imp != "Imps" && imp != *"Im");
    assert_eq!(
        (imp.as_str(), format!("{imp:>4}")),
        ("Imp", " Imp".to_owned())
    );
    assert!(Name::default().is_none() && Name::new("NONE").is_none() && !imp.is_none());
    assert_eq!(Name::default(), "none");
    assert_ne!(Name::new(""), Name::default());
    // Only the 26 letters have a case.
    assert_ne!(Name::new("é"), Name::new("É"));

    let all = ["b", "A", "a", "B", "ab"].map(Name::new);
    assert_eq!(all.iter().collect::<HashSet<_>>().len(), 3);
    let sorted: Vec<_> = all.iter().collect::<BTreeSet<_>>().into_iter().collect();
    assert_eq!(sorted, ["A", "ab", "b"]);
}

#[test]
fn a_name_goes_to_a_script_and_back() {
    let (program, mut session) = names(Limits::default());
    let host = &mut None;
    let one = |name| program.function::<(Name,), Name>("N", name).unwrap();
    for text in ["Medlar", "", "kiváló", "None"] {
        for function in [one("Same"), one("Asked")] {
            let result = session.call(&function, (Name::new(text),), host).unwrap();
            assert_eq!(result.as_str(), text);
        }
    }
    // The spelling that was first stays.
    let result = session.call(&one("Same"), (Name::new("MEDLAR"),), host);
    assert_eq!(result.unwrap().as_str(), "Medlar");
    let filled = session.call(&one("Filled"), (Name::new("Plum"),), host);
    assert_eq!(filled.unwrap().as_str(), "Plum!");

    for (name, expected) in [("Unset", "None"), ("Empty", ""), ("Kumquat", "Kumquat")] {
        let function = program.function::<(), Name>("N", name).unwrap();
        let result = session.call(&function, (), host).unwrap();
        assert_eq!(result.as_str(), expected);
    }
    let both = program.function::<(Name, String), (Name, Name)>("N", "Both");
    let arguments = (Name::new("Loquat"), "loquat".to_owned());
    let (first, second) = session.call(&both.unwrap(), arguments, host).unwrap();
    assert_eq!([first.as_str(), second.as_str()], ["Loquat"; 2]);
}

#[test]
fn a_name_works_in_every_session() {
    let kumquat = Name::new("kumquat");
    for _ in 0..2 {
        let (program, mut session) = names(Limits::default());
        let same = program.function::<(Name,), Name>("N", "Same").unwrap();
        let is_it = program.function::<(Name,), bool>("N", "IsKumquat").unwrap();
        for (name, expected) in [(&kumquat, true), (&Name::new("Quince"), false)] {
            assert_eq!(
                session.call(&same, (name.clone(),), &mut None).as_ref(),
                Ok(name)
            );
            assert_eq!(
                session.call(&is_it, (name.clone(),), &mut None),
                Ok(expected)
            );
        }
    }
}

#[test]
fn names_of_the_host_count_towards_the_limits() {
    let (program, mut session) = names(Limits::default().with_memory(200_000));
    let same = program.function::<(Name,), Name>("N", "Same").unwrap();
    // The same one again takes no more.
    for _ in 0..5000 {
        assert!(
            session
                .call(&same, (Name::new("Medlar"),), &mut None)
                .is_ok()
        );
    }
    let mut made = 0;
    let error = loop {
        // No name is ever freed.
        match session.call(&same, (Name::new(&format!("made{made}")),), &mut None) {
            Ok(_) => made += 1,
            Err(error) => break error,
        }
        assert!(made < 10_000);
    };
    assert_eq!(error.kind(), CallErrorKind::TooMuchMemory);
    assert!(made > 1000);

    let limits = Limits::default().with_instructions(100_000);
    let (program, mut session) = names(limits);
    let count = program.function::<(Name, i32), i32>("N", "Count").unwrap();
    let mut run = |name: &str, host: Option<Name>| {
        session.call(&count, (Name::new(name), 1000), &mut host.clone())
    };
    assert_eq!(run("Kumquat", None), Ok(1000));
    // Once for a long name that the host gets, and once for one that it gives.
    let long = "x".repeat(10_000);
    for (name, host) in [
        (&*long, Some(Name::new("a"))),
        ("a", Some(Name::new(&long))),
    ] {
        let error = run(name, host).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
    }
}

const LOG: &str = "class L {
    string Title;
    native static vararg void Log(string format, ...);
    native static vararg int Level(int level, string format = \"%d%%\", ...);
    native vararg void Show(string format, ...);

    static void Run(string a, name b) {
        int i = 5;
        Log(\"%s %s %d\", a, b, 1.5);
        Log(b); Log(\"100%%\"); Log(\"a\"); Log(\"%d\", 1, 2, 3); Log(format: \"%d\", 5);
        Log(\"%d %d %d\", i++, i++, i);
        Log(\"%s\", \"b\" .. Level(2, \"<%s>\", \"c\" .. i));
        L it = new(\"L\"); it.Title = a .. \"!\";
        it.Show(\"%s %s\", it.Title, it.Title .. \"?\");
    }
    static void Wrong() { Log(\"%d %d\", 1); }
    static void Huge(string a) { Log(\"%s%s\", a, a); }
}";

#[test]
fn the_host_gets_a_text_from_a_format() {
    let program = load(&[("l.zs", LOG)]).unwrap();
    let mut natives = Natives::new();
    let log = |call: &mut Call<Vec<String>>, line: String| {
        call.host().push(line);
        Ok(())
    };
    let level = |call: &mut Call<Vec<String>>, level: i32, line: String| {
        call.host().push(format!("{level}: {line}"));
        Ok(level)
    };
    let show = |call: &mut Call<Vec<String>>, _: Option<Object>, line: String| {
        call.host().push(line);
        Ok(())
    };
    natives.add_with_format("L", "Log", log);
    natives.add_with_format("L", "Level", level);
    natives.add_with_format("L", "Show", show);
    let limits = Limits::default().with_memory(100_000);
    let mut session = Session::start(&program, &natives, limits).unwrap();

    let run = program.function::<(String, Name), ()>("L", "Run").unwrap();
    let mut lines = Vec::new();
    let arguments = ("a%d".to_owned(), Name::new("Kiwi"));
    session.call(&run, arguments, &mut lines).unwrap();
    let expected = [
        "a%d Kiwi 1",
        "Kiwi",
        "100%",
        "a",
        "1",
        "5",
        "5 6 7",
        "2: <c7>",
        "b2",
        "a%d! a%d!?",
    ];
    assert_eq!(lines, expected);

    let wrong = program.function::<(), ()>("L", "Wrong").unwrap();
    let error = session.call(&wrong, (), &mut lines).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::WrongFormat);
    let huge = program.function::<(String,), ()>("L", "Huge").unwrap();
    let error = session.call(&huge, ("x".repeat(40_000),), &mut lines);
    assert_eq!(error.unwrap_err().kind(), CallErrorKind::TooMuchMemory);
    assert_eq!(lines.len(), expected.len());
}

#[test]
fn only_a_function_with_further_values_has_a_format() {
    let script = "class L {
        native static vararg void Log(string format, ...);
        native static void Plain(string line);
    }";
    let program = load(&[("l.zs", script)]).unwrap();
    let take = |_: &mut Call<()>, _: String| Ok(());
    let mut natives = Natives::new();
    natives
        .add("L", "Log", take)
        .add_with_format("L", "Plain", take);
    let error = Session::start(&program, &natives, Limits::default()).unwrap_err();

    let messages: Vec<_> = error.errors().iter().map(|it| it.message()).collect();
    let expected = [
        "`L.Log` is declared as `void (string, ...)`, but the host offers `void (string)`, \
         without `add_with_format`",
        "`L.Plain` is declared as `void (string)`, but the host offers `void (string, ...)`",
    ];
    assert_eq!(messages, expected);
    assert_eq!(
        program.functions().next().unwrap().to_string(),
        "void L.Log(string, ...)"
    );
    assert!(
        program
            .listing()
            .to_string()
            .starts_with("native void L.Log(string r0, ...)\n")
    );
}
