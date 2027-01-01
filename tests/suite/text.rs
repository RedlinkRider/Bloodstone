//! Text in scripts, as far as a script cannot test it itself.

use bloodstone::{CallErrorKind, Limits, Natives, Object, Program, Session};

use crate::interface::load;

#[test]
fn work_on_long_texts_counts_as_more_instructions() {
    let script = |length: usize, looked: &str| {
        let text = "x".repeat(length);
        let script = format!(
            "class T {{ static int F(int a) {{ \
             string first = \"{text}\", second = \"{text}y\"; \
             while (a-- > 0) {{ if ({looked}) return 1; }} return 0; }} }}"
        );
        load(&[("text.zs", &script)]).unwrap()
    };
    let run = |program: &Program| {
        let limits = Limits::default().with_instructions(10_000);
        let mut session = Session::start(program, &Natives::new(), limits).unwrap();
        let function = program.function::<(i32,), i32>("T", "F").unwrap();
        session.call(&function, (100,), &mut ())
    };

    for looked in [
        "first == second",
        "first.Compare(second) == 0",
        "first.CodePointCount() == 0",
        "first.Mid(1) == second",
    ] {
        assert_eq!(run(&script(100, looked)), Ok(0));
        let error = run(&script(100_000, looked)).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooManyInstructions, "{looked}");
    }
    // Not all functions look at the whole text.
    assert_eq!(run(&script(100_000, "first.ByteAt(1) == 0")), Ok(0));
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
fn constants_cannot_double_a_text_until_the_memory_is_full() {
    let script = |count: usize| {
        let doubled = (1..count).map(|it| format!("const C{it} = C{0} .. C{0};\n", it - 1));
        let doubled: String = doubled.collect();
        format!("class T {{ const C0 = \"0123456789abcdef\";\n{doubled} }}")
    };
    assert!(load(&[("text.zs", &script(20))]).is_ok());
    let error = load(&[("text.zs", &script(21))]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "text.zs:21: the constant texts that are joined have more than 16 MiB together"
    );
}

#[test]
fn a_text_cannot_grow_beyond_the_limit() {
    let script =
        "class T { static int F() { string a = \"a\"; while (true) a = a .. a; return 0; } }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(), i32>("T", "F").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    let error = session.call(&function, (), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooMuchMemory);
}

#[test]
fn a_part_of_a_text_needs_room() {
    let script = "class T { static int F(int length) {
        string whole = \"0123456789abcdef\";
        while (whole.Length() < length) whole = whole .. whole;
        string part = whole.Left(length - 1);
        return part.Length();
    } }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(i32,), i32>("T", "F").unwrap();
    let limits = Limits::default().with_memory(1 << 20);
    let mut session = Session::start(&program, &Natives::new(), limits).unwrap();

    let length = 1 << 18;
    let result = session.call(&function, (length,), &mut ());
    assert_eq!(result, Ok(length - 1));
    let error = session.call(&function, (length * 2,), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooMuchMemory);
}

#[test]
fn a_part_of_a_text_takes_memory_and_work() {
    let script = "class T {
        string Part; T Next;
        static int F(int rounds, int is_kept) {
            string whole = \"0123456789abcdef\"; T last;
            while (whole.Length() < 65536) whole = whole .. whole;
            for (int i = 0; i < rounds; i++) {
                string part = whole.Left(65000);
                if (is_kept) { T it = new(\"T\"); it.Part = part; it.Next = last; last = it; }
            }
            return 1;
        }
    }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(i32, i32), i32>("T", "F").unwrap();
    let run = |limits: Limits, arguments| {
        let mut session = Session::start(&program, &Natives::new(), limits).unwrap();
        let result = session.call(&function, arguments, &mut ());
        result.map_err(|it| it.kind())
    };

    let limits = Limits::default().with_memory(1 << 20);
    assert_eq!(run(limits, (100, 0)), Ok(1));
    assert_eq!(run(limits, (100, 1)), Err(CallErrorKind::TooMuchMemory));
    let limits = Limits::default().with_instructions(100_000);
    assert_eq!(run(limits, (10, 0)), Ok(1));
    let error = CallErrorKind::TooManyInstructions;
    assert_eq!(run(limits, (100, 0)), Err(error));
}

/// What keeps some texts and makes many that nothing needs.
const KEEPER: &str = "class Keeper {
    string Kept; Keeper Next;
    static Keeper Make(string kept, int size) {
        Keeper it = new(); it.Kept = kept .. kept;
        while (it.Kept != \"\" && size-- > 0) it.Kept = it.Kept .. it.Kept;
        return it;
    }
    static int Waste(int rounds) {
        string first = \"first\" .. rounds, last;
        for (int i = 0; i < rounds; i++) last = first .. i;
        return first == \"first\" .. rounds && last == first .. rounds - 1;
    }
    static Keeper Fill(int count, int size) {
        Keeper all;
        while (count-- > 0) { let it = Make(\"0123456789abcdef\", size); it.Next = all; all = it; }
        return all;
    }
    static int Objects(int count) {
        string wide = \"0123456789abcdef\"; for (int i = 0; i < 15; i++) wide = wide .. wide;
        wide = \"\";
        while (count-- > 0) new(\"Keeper\");
        return wide == \"\";
    }
    static int IsThere(Keeper it) { return it != null; }
    static int Deep(int depth) {
        string own = \"own\" .. depth;
        int below = depth > 0 ? Deep(depth - 1) : Waste(1000);
        return below && own == \"own\" .. depth;
    }
}";

fn keepers(limits: Limits) -> (Program, Session<()>) {
    let program = load(&[("text.zs", KEEPER)]).unwrap();
    let session = Session::start(&program, &Natives::new(), limits).unwrap();
    (program, session)
}

#[test]
fn texts_that_nothing_needs_are_freed_during_a_call() {
    let limits = Limits::default().with_memory(1 << 20);
    let (program, mut session) = keepers(limits);
    let waste = program.function::<(i32,), i32>("Keeper", "Waste").unwrap();
    assert_eq!(session.call(&waste, (200_000,), &mut ()), Ok(1));
    // Those of all running functions are still needed.
    let deep = program.function::<(i32,), i32>("Keeper", "Deep").unwrap();
    assert_eq!(session.call(&deep, (1_000,), &mut ()), Ok(1));
}

#[test]
fn unused_texts_make_room_for_objects() {
    // The text takes more than half of it, and so do the objects.
    let limits = Limits::default().with_memory(1 << 20);
    let (program, mut session) = keepers(limits);
    let objects = program
        .function::<(i32,), i32>("Keeper", "Objects")
        .unwrap();
    assert_eq!(session.call(&objects, (9_000,), &mut ()), Ok(1));
}

#[test]
fn the_texts_of_objects_are_freed_with_them() {
    let limits = Limits::default().with_memory(4 << 20);
    let (program, mut session) = keepers(limits);
    let fill = program
        .function::<(i32, i32), Option<Object>>("Keeper", "Fill")
        .unwrap();
    // Each object has a text of 1 MiB.
    for _ in 0..20 {
        session.call(&fill, (1, 15), &mut ()).unwrap();
        session.collect(&mut ()).unwrap();
        session.collect(&mut ()).unwrap();
    }
    let all = session.call(&fill, (3, 15), &mut ()).unwrap();
    session.keep(all).unwrap();
    session.collect(&mut ()).unwrap();
    session.collect(&mut ()).unwrap();
    let error = session.call(&fill, (1, 15), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooMuchMemory);
}

#[test]
fn texts_in_use_make_the_next_round_come_later() {
    let (program, mut session) = keepers(Limits::default());
    let fill = program
        .function::<(i32, i32), Option<Object>>("Keeper", "Fill")
        .unwrap();
    let is_there = program
        .function::<(Option<Object>,), i32>("Keeper", "IsThere")
        .unwrap();
    let all = session.call(&fill, (1, 15), &mut ()).unwrap();
    session.keep(all).unwrap();
    session.collect(&mut ()).unwrap();
    // Compared with the text that is in use, it is little.
    let small = session.call(&fill, (1, 12), &mut ()).unwrap();
    for _ in 0..3 {
        session.collect(&mut ()).unwrap();
    }
    assert_eq!(session.call(&is_there, (small,), &mut ()), Ok(1));
    let large = session.call(&fill, (1, 15), &mut ()).unwrap();
    for _ in 0..3 {
        session.collect(&mut ()).unwrap();
    }
    assert_eq!(session.call(&is_there, (small,), &mut ()), Ok(0));
    assert_eq!(session.call(&is_there, (large,), &mut ()), Ok(0));
    assert_eq!(session.call(&is_there, (all,), &mut ()), Ok(1));
}

// Almost no memory is left, so each new text lets all values be looked at.
#[test]
fn looking_for_unused_texts_counts_as_work() {
    let limits = Limits::default()
        .with_memory(1 << 20)
        .with_instructions(1_000_000);
    let (program, mut session) = keepers(limits);
    let fill = program
        .function::<(i32, i32), Option<Object>>("Keeper", "Fill")
        .unwrap();
    let waste = program.function::<(i32,), i32>("Keeper", "Waste").unwrap();
    let fits = |count: i32| {
        let mut session = Session::start(&program, &Natives::new(), limits).unwrap();
        session.call(&fill, (count, 0), &mut ()).is_ok()
    };
    let (mut most, mut too_many) = (0, 1 << 16);
    while too_many - most > 1 {
        let middle = (most + too_many) / 2;
        if fits(middle) {
            most = middle;
        } else {
            too_many = middle;
        }
    }
    assert_eq!(session.call(&waste, (5_000,), &mut ()), Ok(1));
    session.call(&fill, (most - 5, 0), &mut ()).unwrap();
    assert_eq!(session.call(&waste, (100,), &mut ()), Ok(1));
    let error = session.call(&waste, (5_000,), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
}

// UZDoom 5.0.4 ends the script with an error.
#[test]
fn a_constant_text_has_functions() {
    let script = "class T {
        const C = \"abc\";
        static int F() {
            string s;
            return \"abc\".Length() + C.Left(2).Length() * 10 + (s = \"x\").Length() * 100;
        }
    }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(), i32>("T", "F").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    assert_eq!(session.call(&function, (), &mut ()), Ok(123));
}

// UZDoom 5.0.4 reads what stands in memory before the text.
#[test]
fn nothing_is_searched_before_a_text() {
    let script = "class T { static int F(string a, int from) { return a.IndexOf(\"b\", from); }
        static int G(int from) { return F(\"abc\", from); } }";
    let program = load(&[("text.zs", script)]).unwrap();
    let function = program.function::<(i32,), i32>("T", "G").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();

    for from in [-1, -2, i32::MIN] {
        assert_eq!(session.call(&function, (from,), &mut ()), Ok(1));
    }
}

#[test]
fn an_error_points_at_all_parts_of_a_text() {
    let script = "class T { static int F() { return \"ab\" \"cd\"; } }";
    let error = load(&[("text.zs", script)]).unwrap_err();

    assert_eq!(&script[error.errors()[0].range()], "\"ab\" \"cd\"");
}

#[test]
fn a_wrong_format_is_an_error_at_its_place() {
    let script = "class T {
        static int Few() { return String.Format(\"%d %d\", 1).Length(); }
        static int Kind() { string s; s.AppendFormat(\"%s\", 5); return 0; }
        static int Mixed() { return String.Format(\"%1$d %d\", 1).Length(); }
        static int Strange() { return String.Format(\"%7$d\", 1).Length(); }
        static int Wide() { return String.Format(\"%999999999d\", 1).Length(); }
        static int Loop() { string s; while (true) s.AppendFormat(\"%999999d\", 1); return 0; }
        static int Good() { return String.Format(\"%d\", 12).Length(); }
    }";
    let program = load(&[("text.zs", script)]).unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();
    let mut call = |name| {
        let function = program.function::<(), i32>("T", name).unwrap();
        session.call(&function, (), &mut ())
    };

    for (name, expected) in [
        ("Few", "2: the format needs more values than 1"),
        ("Kind", "3: `%s` in the format needs a text as value 1"),
        (
            "Mixed",
            "4: a format has to number either all of its values or none",
        ),
        ("Strange", "5: the format asks for value `7`, but has 1"),
    ] {
        let error = call(name).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::WrongFormat);
        assert_eq!(
            error.to_string(),
            format!("text.zs:{expected}, in T.{name}")
        );
    }
    for name in ["Wide", "Loop"] {
        let error = call(name).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooMuchMemory, "{name}");
    }
    assert_eq!(call("Good"), Ok(2));
}
