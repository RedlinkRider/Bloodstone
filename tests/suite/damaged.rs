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
    const THREADS: usize = 4;
    let change = |first: usize| {
        for (_, text) in scripts_in("samples") {
            for (index, character) in text.char_indices().skip(first).step_by(THREADS) {
                for other in [
                    "", "\"", "'", "/*", "(", "}", "0", ".", "\\", "\0", "\u{e9}",
                ] {
                    let after = &text[index + character.len_utf8()..];
                    survive(&format!("{}{other}{after}", &text[..index]));
                }
            }
        }
    };
    // It takes too long for one.
    thread::scope(|scope| {
        for first in 0..THREADS {
            scope.spawn(move || change(first));
        }
    });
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

// Each call adds the default values that it leaves out. These would be 400
// million, more than fit into the memory of many computers.
#[test]
fn many_calls_of_many_parameters() {
    let parameters = vec!["int a = 1"; 20_000].join(", ");
    let calls = vec!["F()"; 20_000].join(" + ");
    let text = format!(
        "class A {{ static int F({parameters}) {{ return a; }} static int G() {{ return {calls}; }} }}"
    );
    let error = Program::load(&[Package::new("many.zs", &text)]).unwrap_err();

    assert_eq!(
        error.to_string(),
        "many.zs:1: a function can have at most 256 parameters"
    );
}

/// Functions with few enough parameters, called too often. The limit is one for
/// all packages, and holds for arguments with a name.
#[test]
fn many_default_values() {
    let parameters: Vec<_> = (0..250).map(|index| format!("int p{index} = 1")).collect();
    let parameters = parameters.join(", ");
    let first = format!("class A {{ static int F({parameters}) {{ return p249; }} }}");
    let load_calls = |here: usize, last: &str| {
        let calls = "A.F();\n".repeat(here);
        let second = format!("class B {{ static void G() {{\n{calls}}} }}");
        let third = format!("class C {{ static int H() {{ return {last}; }} }}");
        load(&[("a.zs", &first), ("b.zs", &second), ("c.zs", &third)])
    };

    assert!(load_calls(3_999, "A.F()").is_ok());
    let expected =
        "calls add default values with more than 1000000 numbers in all scripts together";
    for (here, last, place) in [
        (3_999, "A.F() + A.F(p249: 2)", "c.zs:1"),
        (4_000, "A.F(p249: 2)", "c.zs:1"),
        (
            4_000,
            &format!("A.F({})", vec!["1"; 249].join(", ")),
            "c.zs:1",
        ),
        (50_000, "1", "b.zs:4002"),
    ] {
        let error = load_calls(here, last).unwrap_err();
        assert_eq!(error.to_string(), format!("{place}: {expected}"));
    }
    // Each number of a vector counts.
    let parameters = vec!["Vector3 v = (1, 2, 3)"; 80].join(", ");
    let vectors = format!("class A {{ static void F(int a, {parameters}) {{}} }}");
    let load_vectors = |count: usize| {
        let calls = "A.F(1);\n".repeat(count);
        let second = format!("class B {{ static void G() {{\n{calls}}} }}");
        load(&[("a.zs", &vectors), ("b.zs", &second)])
    };
    assert!(load_vectors(4_166).is_ok());
    let error = load_vectors(4_167).unwrap_err();
    assert_eq!(error.to_string(), format!("b.zs:4168: {expected}"));
    // Which function it is depends on the type of the object.
    let method = first.replace("static int", "int");
    let load_methods = |count: usize| {
        let calls = "a.F();\n".repeat(count);
        let second = format!("class B {{ static void G(A a) {{\n{calls}}} }}");
        load(&[("a.zs", &method), ("b.zs", &second)])
    };
    assert!(load_methods(4_000).is_ok());
    let error = load_methods(50_000).unwrap_err();
    assert_eq!(error.to_string(), format!("b.zs:4002: {expected}"));
    // They cannot be a constant, but memory is needed to find out.
    let constant = format!("const C = {};", vec!["A.F()"; 4_001].join(" + "));
    let error = load(&[("a.zs", &first), ("b.zs", &constant)]).unwrap_err();
    assert_eq!(error.to_string(), format!("b.zs:1: {expected}"));
}

/// Each class is the parent of the one before it, or all of them stand in a
/// circle.
#[test]
fn long_rows_of_parents() {
    let row = |count: usize, last: &str| {
        let class = |index| format!("class C{index} : C{} {{}}\n", index + 1);
        let row: String = (0..count).map(class).collect();
        load(&[("row.zs", &format!("{row}class C{count} : {last} {{}}"))])
    };

    // The last has `Object` above it.
    assert!(row(127, "Object").is_ok());
    // Another one starts in the middle.
    assert!(row(127, "Object {} class D : C1").is_ok());
    let error = row(128, "Object").unwrap_err();
    let message = "a class can have at most 128 classes above it";
    assert_eq!(error.to_string(), format!("row.zs:1: {message}"));
    let error = row(100_000, "Object").unwrap_err();
    assert!(error.errors().iter().all(|it| it.message() == message));
    assert_eq!(error.errors().len() + error.left_out(), 99_873);
    assert!(row(100_000, "C0").is_err());
    let error = row(100, "C0").unwrap_err();
    let message = "this class is its own parent";
    assert_eq!(error.to_string(), format!("row.zs:1: {message}"));
}

/// Each class gets a copy. The limit is one for all packages.
#[test]
fn much_text_from_mixins() {
    let sum = vec!["1"; 40_000].join(" + ");
    let mixin = format!("mixin class M {{ int F() {{ return {sum}; }} }}\n");
    let scripts = |first: usize, second: usize| {
        let script = |letter: &str, count: usize| {
            let class = |index| format!("class {letter}{index} {{ mixin M; }}\n");
            format!("{mixin}{}", (0..count).map(class).collect::<String>())
        };
        let (first, second) = (script("A", first), script("B", second));
        load(&[("a.zs", &first), ("b.zs", &second)])
    };

    // One has 160 KB.
    scripts(13, 13).unwrap();
    let message = "the mixins add too much text to the classes";
    let error = scripts(13, 14).unwrap_err();
    assert_eq!(error.to_string(), format!("b.zs:15: {message}"));
    let error = scripts(20_000, 0).unwrap_err();
    assert_eq!(error.to_string(), format!("a.zs:28: {message}"));
}

/// The limit counts the fields of the parents, however many classes share them.
/// One of them is `bDestroyed`.
#[test]
fn very_many_fields() {
    let fields = |name: &str, count: usize| {
        let names: Vec<_> = (0..count).map(|it| format!("{name}{it}")).collect();
        format!("int {};", names.join(","))
    };
    let script = |more: usize| {
        let children = (0..1000).map(|it| format!("class C{it} : B {{ int x; }}\n"));
        let children: String = children.collect();
        let (parent, child) = (fields("a", 60_000), fields("b", 5_534 + more));
        format!("class A {{ {parent} }}\nclass B : A {{ {child} }}\n{children}")
    };

    load(&[("a.zs", &script(0))]).unwrap();
    let error = load(&[("a.zs", &script(1))]).unwrap_err();

    // Not once more for each child of a class that has too many.
    let errors = error.errors();
    assert_eq!(errors.len(), 100);
    assert_eq!(errors[0].line(), 3);
    assert_eq!(
        errors[0].message(),
        "an object can have at most 65536 fields"
    );
    let error = load(&[("a.zs", &script(2))]).unwrap_err();
    let lines = error.errors().iter().map(|it| it.line());
    assert_eq!(lines.collect::<Vec<_>>(), [2]);
}

/// Structs in structs can double with each line.
#[test]
fn structs_that_double() {
    let doubling = |first: &str, count: usize| {
        let next = |it| format!("struct S{} {{ S{it} a, b; }}\n", it + 1);
        let more: String = (0..count).map(next).collect();
        format!("struct S0 {{ {first} }}\n{more}")
    };
    let holder = "class A { S15 all; int last;
        static int Run() { A it = new(\"A\"); it.last = 7; it.all.b.b.b.b.b.a.a.a = null; return it.last; } }";
    let deep = "class A { S16 all; }";

    load(&[("a.zs", &doubling("", 5000))]).unwrap();
    load(&[("a.zs", &format!("{}class B {{}}", doubling("B it;", 16)))]).unwrap();
    let script = format!("{}class B {{}}\n{deep}", doubling("B it;", 16));
    let error = load(&[("a.zs", &script)]).unwrap_err();
    let message = "an object can have at most 65536 fields";
    assert_eq!(error.to_string(), format!("a.zs:19: {message}"));
    let error = load(&[("a.zs", &doubling("int it;", 60))]).unwrap_err();
    let message = "a struct can have at most 65536 fields";
    assert_eq!(error.to_string(), format!("a.zs:18: {message}"));
    // Whatever the size, the error stands at the wrong word.
    let error = load(&[("a.zs", &format!("{}{holder}", doubling("", 15)))]).unwrap_err();
    assert!(error.to_string().starts_with("a.zs:18: "), "{error}");

    // Each class has a list of its fields that hold objects, text or arrays.
    let class = |it| format!("class C{it} {{ S15 all; }}\n");
    let classes = |field: &str, count: usize| {
        let classes: String = (0..count).map(class).collect();
        format!("{}class B {{}}\n{classes}", doubling(field, 15))
    };
    let message =
        "all classes together can have at most 1000000 fields that hold objects, text or arrays";
    for field in ["B it;", "string it;", "Array<int> it;"] {
        load(&[("a.zs", &classes(field, 28))]).unwrap();
        let error = load(&[("a.zs", &classes(field, 20_000))]).unwrap_err();
        assert!(error.to_string().contains(message), "{error}");
    }
}

/// The variables of a function share its registers, however large they are.
#[test]
fn very_large_structs_in_functions() {
    let script = |size: usize, body: &str| {
        let fields: Vec<_> = (0..size).map(|it| format!("a{it}")).collect();
        let last = size - 1;
        format!(
            "struct S {{ int {}; }}
            class A {{ static int F(int n) {{ {body} return s.a{last} * 10 + n; }} }}",
            fields.join(",")
        )
    };
    let run = |script: &str| {
        let program = load(&[("a.zs", script)]).map_err(|it| it.to_string())?;
        let function = program.function::<(i32,), i32>("A", "F").unwrap();
        let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();
        // The registers are in use before.
        session.call(&function, (7,), &mut ()).unwrap();
        Ok::<_, String>(session.call(&function, (3,), &mut ()).unwrap())
    };

    assert_eq!(run(&script(253, "S s; s.a252 += 4;")).unwrap(), 43);
    assert_eq!(run(&script(125, "S o; o.a1 = n; S s;")).unwrap(), 3);
    let message = "a.zs:2: the function needs more than 256 values at the same time";
    for (size, body) in [
        (256, "S s;"),
        (255, "S s;"),
        (200, "S s; S o;"),
        (65_000, "S s; S o; S p;"),
    ] {
        assert_eq!(run(&script(size, body)).unwrap_err(), message);
    }
}

#[test]
fn long_rows_of_structs() {
    let rows = |last: &str| {
        let next = |it| format!("struct S{it} {{ S{} it; }}\n", it + 1);
        let row: String = (0..50_000).map(next).collect();
        format!("{row}struct S50000 {{ {last} }}\nclass A {{ S0 it; }}")
    };
    load(&[("a.zs", &rows("int x;"))]).unwrap();
    let error = load(&[("a.zs", &rows("S7 x;"))]).unwrap_err();
    let message = "a.zs:50001: the struct `S7` would contain itself";
    assert_eq!(error.to_string(), message);
}

/// Every class that changes a table of virtual functions has one of its own.
#[test]
fn very_many_virtual_functions() {
    let virtuals = |count: usize| {
        let functions = (0..count).map(|it| format!("virtual void F{it}() {{}}"));
        format!("class A {{ {} }}\n", functions.collect::<String>())
    };
    let children = |count: usize, member: &str| {
        let children = (0..count).map(|it| format!("class C{it} : A {{ {member} }}\n"));
        children.collect::<String>()
    };
    let own = "override void F0() {}";
    let of = |parent: usize, count: usize, member: &str| {
        let script = virtuals(parent) + &children(count, member);
        load(&[("a.zs", &script)])
            .map(|_| ())
            .map_err(|it| it.to_string())
    };

    // Those without virtual functions of their own share the table.
    assert_eq!(of(10_000, 2_000, "int x;"), Ok(()));
    assert_eq!(of(10_000, 98, own), Ok(()));
    let expected = "all classes together can have at most 1000000 virtual functions, \
                    counting inherited ones";
    assert_eq!(of(10_000, 99, own), Err(format!("a.zs:100: {expected}")));
    // One is `OnDestroy`.
    let expected = "a class can have at most 65536 virtual functions";
    assert_eq!(of(65_535, 0, ""), Ok(()));
    assert_eq!(of(65_536, 0, ""), Err(format!("a.zs:1: {expected}")));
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

/// What the function `Run` of the class `T` gives, with these members.
fn run(members: &str) -> Result<i32, String> {
    run_with("", members)
}

/// The same with something before the class, on its first line.
fn run_with(before: &str, members: &str) -> Result<i32, String> {
    let script = format!("{before} class T {{\n{members}\n}}");
    let program = load(&[("a.zs", &script)]).map_err(|it| it.to_string())?;
    let function = program.function::<(), i32>("T", "Run").unwrap();
    let mut session = Session::<()>::start(&program, &Natives::new(), Limits::default()).unwrap();
    let result = session.call(&function, (), &mut ());
    result.map_err(|it| it.to_string())
}

#[test]
fn a_host_cannot_call_a_function_with_out_parameters() {
    let program = load(&[("a.zs", "class T { static void Set(out int a) { a = 5; } }")]);
    let error = program.unwrap().function::<(i32,), ()>("T", "Set");
    assert_eq!(
        error.unwrap_err().to_string(),
        "`T.Set` is declared as `void (out int)`, not `void (int)`"
    );
}

/// The registers grow and move while many calls hold the place of one.
#[test]
fn a_place_passed_through_many_calls() {
    /// The same in Rust.
    fn follow(left: i32, a: &mut i32, b: &mut i32) {
        let mut own = left;
        *a += 1;
        if left > 0 {
            follow(left - 1, &mut own, a);
        }
        *b += own;
    }

    let deep = "static void Deep(int left, out int a, out int b) {
            int own = left;
            a++;
            if (left > 0) Deep(left - 1, own, a);
            b += own;
        }
        static int Run() { int a, b; Deep(200, a, b); return a * 1000 + b; }";
    // Each call raises the `own` of the one before, and later adds its own.
    let mut expected = (0, 0);
    follow(200, &mut expected.0, &mut expected.1);
    assert_eq!(run(deep), Ok(expected.0 * 1000 + expected.1));
}

#[test]
fn no_place_as_an_out_argument() {
    let functions = "T other; int x; T it;
        static void Set(out int a) { a = 5; }
        static int Get(out int a) { return a; }
        static bool Has(out T a) { return a != null; }
        static int Leave(out int a) { return 7; }\n";
    let error = |text: &str| {
        run(&format!(
            "{functions} static int Run() {{ T none; {text} }}"
        ))
    };
    let stopped = |line, name| {
        let kind = "a script uses an object or argument that is `null`";
        Err(format!("a.zs:{line}: {kind}, in T.{name}"))
    };
    assert_eq!(error("return Leave(null);"), Ok(7));
    assert_eq!(error("return Leave(none.x);"), Ok(7));
    assert_eq!(error("Set(null); return 1;"), stopped(3, "Set"));
    assert_eq!(error("Set(none.x); return 1;"), stopped(3, "Set"));
    assert_eq!(error("return Get(none.x);"), stopped(4, "Get"));
    assert_eq!(error("return Has(null);"), stopped(5, "Has"));
    assert_eq!(error("return Has(none.it);"), stopped(5, "Has"));
}

/// A struct with the most fields that fit a function, and one without any.
#[test]
fn passing_large_and_empty_structs() {
    let fields: String = (0..250).map(|it| format!("int f{it}; ")).collect();
    let script = |count: usize| {
        format!(
            "struct Large {{ {fields} }} struct None {{}}
            static void Set(Large it) {{ it.f249 = 7; it.f0 = 1; }}
            static bool Has(None it) {{ return it != null; }}
            static int Run() {{ {} return a0.f249 + a0.f0 + Later(); }}
            static int Later() {{ None it; return Has(it) * 10; }}",
            (0..count)
                .map(|it| format!("Large a{it}; Set(a{it}); "))
                .collect::<String>()
        )
    };
    assert_eq!(run(&script(1)), Ok(18));
    let error = "a.zs:5: the function needs more than 256 values at the same time";
    assert_eq!(run(&script(2)), Err(error.to_owned()));
}

#[test]
fn a_struct_of_nothing() {
    let structs = "struct Inner { int x; } struct S { int a; Inner i; }";
    let functions = "S own; T t;
        static int Read(S s) { return s.a; }
        static void Set(S s) { s.i.x = 1; }
        static int Inside(S s) { return Get(s.i); }
        static int Get(Inner i) { return i ? i.x : 5; }\n";
    let result = |text: &str| {
        let run = format!("{functions} static int Run() {{ T none; {text} }}");
        run_with(structs, &run)
    };
    let stopped = |line, name| {
        let kind = "a script uses an object or argument that is `null`";
        Err(format!("a.zs:{line}: {kind}, in T.{name}"))
    };
    assert_eq!(result("return Inside(null) + Inside(none.own);"), Ok(10));
    assert_eq!(result("return Read(null);"), stopped(3, "Read"));
    assert_eq!(result("return Read(none.own);"), stopped(3, "Read"));
    assert_eq!(result("Set(none.own); return 1;"), stopped(4, "Set"));
    assert_eq!(result("return Read(none.t.own);"), stopped(7, "Run"));
}

#[test]
fn a_function_cannot_return_its_own_struct() {
    let functions = "static S Same(S s) { return s; }
        static S Both(bool a, S s, S t) { return a ? s : t; }
        static S Lost(S other, bool a) { S own; return Both(a, own, other); }
        static S, int Two() { S own; let it = Same(own); return it, 1; }
        static S Rename(S it) { S own; it = Same(own); own.a = 5; return it; }
        static S Deep(int left, S it) { S own; return left > 0 ? Deep(left - 1, own) : it; }
        static Inner Within() { S own; return Of(own.i); }
        static Inner Of(Inner i) { return i; }\n";
    let result = |text: &str| {
        let run = format!("{functions} static int Run() {{ S s; s.a = 3; {text} }}");
        run_with("struct S { int a; Inner i; } struct Inner { int x; }", &run)
    };
    let stopped = |line, name| {
        let kind = "a function returns a struct that is one of its own variables";
        Err(format!("a.zs:{line}: {kind}, in T.{name}"))
    };
    assert_eq!(result("return Lost(s, false).a;"), Ok(3));
    assert_eq!(result("return Lost(null, false) == null;"), Ok(1));
    assert_eq!(result("return Lost(s, true).a;"), stopped(4, "Lost"));
    assert_eq!(result("Lost(s, true); return 1;"), stopped(4, "Lost"));
    assert_eq!(result("Two(); return 1;"), stopped(5, "Two"));
    assert_eq!(result("return Rename(s).a;"), stopped(6, "Rename"));
    assert_eq!(result("return Deep(0, s).a;"), Ok(3));
    // It is the struct of the caller, which is still there one call further out.
    assert_eq!(result("return Deep(1, s).a;"), stopped(7, "Deep"));
    assert_eq!(result("return Within().x;"), stopped(8, "Within"));
    assert_eq!(result("return Same(null).a;"), stopped_by_null(10));
}

fn stopped_by_null(line: usize) -> Result<i32, String> {
    let kind = "a script uses an object or argument that is `null`";
    Err(format!("a.zs:{line}: {kind}, in T.Run"))
}

/// Only the upper half of the place tells such objects apart.
#[test]
fn comparing_the_structs_of_many_objects() {
    let members = "S own; T next;
        static int Same(S a, S b) { if (a == b) return 10; return a != b; }
        static int Run() {
            T first = new(\"T\"); T last = first;
            for (int i = 0; i < 16384; i++) { last.next = new(\"T\"); last = last.next; }
            return Same(first.own, last.own) + Same(last.own, last.own);
        }";
    assert_eq!(run_with("struct S { int a; }", members), Ok(11));
}
