//! Finding and calling script functions, as a host does.

use bloodstone::{CallError, CallErrorKind, FindErrorKind, Limits, Natives, Program, Session};

use crate::interface::load;

fn program(functions: &str) -> Program {
    load(&[("test.zs", &format!("class T\n{{\n{functions}\n}}"))]).unwrap()
}

/// Starts a session without functions of the host.
fn started(program: &Program, limits: Limits) -> Session<()> {
    Session::start(program, &Natives::new(), limits).unwrap()
}

#[test]
fn add_gives_5() {
    let program = load(&[("add.zs", include_str!("../../samples/add.zs"))]).unwrap();
    let add = program
        .function::<(i32, i32), i32>("Numbers", "Add")
        .unwrap();
    let mut session = started(&program, Limits::default());

    assert_eq!(session.call(&add, (2, 3), &mut ()), Ok(5));
    assert_eq!(session.call(&add, (i32::MAX, 1), &mut ()), Ok(i32::MIN));
}

/// UZDoom 5.0.4 gives the same number.
#[test]
fn the_sample_with_structs_ends_as_in_uzdoom() {
    let program = load(&[("armor.zs", include_str!("../../samples/armor.zs"))]).unwrap();
    let whole = program.function::<(), i32>("Arena", "Whole").unwrap();
    let mut session = started(&program, Limits::default());

    assert_eq!(session.call(&whole, (), &mut ()), Ok(601_021));
}

/// UZDoom 5.0.4 gives the same number.
#[test]
fn the_sample_with_vectors_ends_as_in_uzdoom() {
    let program = load(&[("missile.zs", include_str!("../../samples/missile.zs"))]).unwrap();
    let whole = program.function::<(), i32>("Range", "Whole").unwrap();
    let mut session = started(&program, Limits::default());

    assert_eq!(session.call(&whole, (), &mut ()), Ok(1_102_454));
}

#[test]
fn functions_of_all_sizes_and_packages_can_be_called() {
    let program = load(&[
        ("a.zs", "class A { static void Nothing() {} static int One(int a) { return B.Eight(a, 1, 1, 1, 1, 1, 1, 1); } }"),
        ("b.zs", "class B { static int Eight(int a, int b, int c, int d, int e, int f, int g, int h) \
                  { return a - b - c - d - e - f - g - h; } }"),
    ])
    .unwrap();
    let nothing = program.function::<(), ()>("a", "NOTHING").unwrap();
    let one = program.function::<(i32,), i32>("A", "One").unwrap();
    let eight = program
        .function::<(i32, i32, i32, i32, i32, i32, i32, i32), i32>("B", "Eight")
        .unwrap();
    let mut session = started(&program, Limits::default());

    assert_eq!(session.call(&nothing, (), &mut ()), Ok(()));
    assert_eq!(session.call(&one, (10,), &mut ()), Ok(3));
    assert_eq!(
        session.call(&eight, (100, 1, 2, 3, 4, 5, 6, 7), &mut ()),
        Ok(72)
    );
}

/// Seen in UZDoom 5.0.4.
#[test]
fn a_package_uses_its_own_constants_and_those_of_earlier_ones() {
    let program = load(&[
        ("a.zs", "const A = 1; const B = 7; class First { static int F() { return A; } }"),
        ("b.zs", "const A = A + 5; class Second { static int F() { return A; } static int G() { return B; } }"),
        ("c.zs", "const First = 3; class A { static int F() { return First.F() + First; } }"),
    ])
    .unwrap();
    let mut session = started(&program, Limits::default());
    let mut result = |class, name| {
        let function = program.function::<(), i32>(class, name).unwrap();
        session.call(&function, (), &mut ()).unwrap()
    };

    assert_eq!(result("First", "F"), 1);
    assert_eq!(result("Second", "F"), 6);
    assert_eq!(result("Second", "G"), 7);
    assert_eq!(result("A", "F"), 4);
    let late = [
        ("a.zs", "class C { static int F() { return A; } }"),
        ("b.zs", "const A = 1;"),
    ];
    assert_eq!(
        load(&late).unwrap_err().to_string(),
        "a.zs:1: unknown name `A`"
    );
}

#[test]
fn only_a_fitting_function_is_found() {
    let program = program("static void F(int a) {} native static void N();");
    let error = |result: Result<_, bloodstone::FindError>| {
        let error = result.unwrap_err();
        (error.kind(), error.to_string())
    };
    let find = |class, name| program.function::<(), ()>(class, name).map(|_| ());

    assert_eq!(
        error(find("Missing", "F")),
        (
            FindErrorKind::UnknownClass,
            "there is no class `Missing`".to_owned()
        )
    );
    assert_eq!(
        error(find("T", "Missing")),
        (
            FindErrorKind::UnknownFunction,
            "the class `T` has no function `Missing`".to_owned()
        )
    );
    assert_eq!(
        error(find("T", "N")),
        (
            FindErrorKind::Native,
            "`T.N` is `native`, so it is no script function".to_owned()
        )
    );
    assert_eq!(
        error(find("T", "F")),
        (
            FindErrorKind::OtherTypes,
            "`T.F` is declared as `void (int)`, not `void ()`".to_owned()
        )
    );
    assert!(program.function::<(i32,), i32>("T", "F").is_err());
}

/// Hosts cannot take objects yet.
#[test]
fn a_function_with_objects_is_described_with_their_classes() {
    let program = program("static T F(T a, Object b) { return a; }");

    let error = program.function::<(i32, i32), i32>("T", "F").unwrap_err();

    assert_eq!(error.kind(), FindErrorKind::OtherTypes);
    let message = "`T.F` is declared as `T (T, Object)`, not `int (int, int)`";
    assert_eq!(error.to_string(), message);
}

#[test]
fn a_failed_call_says_where_and_the_session_stays_usable() {
    let program = program(
        "static int Start() { return\n1 + Endless(1); }\n\
         static int Endless(int a) { return Endless(a); }\n\
         static int Add(int a, int b) { return a + b; }",
    );
    let start = program.function::<(), i32>("T", "Start").unwrap();
    let add = program.function::<(i32, i32), i32>("T", "Add").unwrap();
    let mut session = started(&program, Limits::default().with_nested_calls(3));

    let error = session.call(&start, (), &mut ()).unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::TooManyNestedCalls);
    assert_eq!(
        error.to_string(),
        "test.zs:5: too many nested calls, in T.Endless"
    );
    let places: Vec<_> = error
        .trace()
        .iter()
        .map(|it| (it.function(), it.file(), it.line()))
        .collect();
    assert_eq!(
        places,
        [
            ("T.Endless", "test.zs", 5),
            ("T.Endless", "test.zs", 5),
            ("T.Start", "test.zs", 4),
        ]
    );
    assert_eq!(session.call(&add, (2, 3), &mut ()), Ok(5));
}

#[test]
fn each_limit_has_its_own_error_and_a_safe_default() {
    let program = program(
        "static int Endless(int a) { return Endless(a); }\n\
         static int Wide() { return 1 + (1 + (1 + Wide())); }",
    );
    let endless = program.function::<(i32,), i32>("T", "Endless").unwrap();
    let wide = program.function::<(), i32>("T", "Wide").unwrap();
    let kind = |limits| {
        let error = started(&program, limits)
            .call(&wide, (), &mut ())
            .unwrap_err();
        error.kind()
    };
    let limits = Limits::default();

    assert_eq!(
        kind(limits.with_instructions(1000)),
        CallErrorKind::TooManyInstructions
    );
    assert_eq!(
        kind(limits.with_memory(10_000)),
        CallErrorKind::TooMuchMemory
    );
    assert_eq!(kind(limits.with_memory(0)), CallErrorKind::TooMuchMemory);
    assert_eq!(
        kind(limits.with_nested_calls(0)),
        CallErrorKind::TooManyNestedCalls
    );
    let unlimited = limits
        .with_nested_calls(usize::MAX)
        .with_instructions(u64::MAX);
    assert_eq!(kind(unlimited), CallErrorKind::TooMuchMemory);

    let error = started(&program, limits)
        .call(&endless, (1,), &mut ())
        .unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyNestedCalls);
    assert_eq!((error.trace().len(), error.left_out()), (100, 19_900));
}

/// They stay when a call ends, so the limit holds for all calls together.
#[test]
fn endless_objects_reach_the_limit_of_memory() {
    let program = program("static void Make() { for (int i = 0; i < 1000; i++) new(\"T\"); }");
    let make = program.function::<(), ()>("T", "Make").unwrap();
    let mut session = started(&program, Limits::default().with_memory(100_000));

    assert_eq!(session.call(&make, (), &mut ()), Ok(()));
    let errors = (0..10).filter_map(|_| session.call(&make, (), &mut ()).err());
    let kinds: Vec<_> = errors.map(|it| it.kind()).collect();

    assert!(kinds.contains(&CallErrorKind::TooMuchMemory), "{kinds:?}");
}

#[test]
fn division_by_0_is_an_error_at_its_place() {
    let program = program(
        "static int Divide(int a, int b) {\nreturn a /\nb; }\n\
         static int Rest(int a, int b) { return a % b; }",
    );
    let mut session = started(&program, Limits::default());
    for (name, line) in [("Divide", 4), ("Rest", 6)] {
        let function = program.function::<(i32, i32), i32>("T", name).unwrap();
        let error = session.call(&function, (7, 0), &mut ()).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::DivisionByZero);
        assert_eq!(
            error.to_string(),
            format!("test.zs:{line}: a number is divided by 0, in T.{name}")
        );
        assert!(session.call(&function, (7, 2), &mut ()).is_ok());
    }
}

/// Seen in UZDoom 5.0.4, which also evaluates the new value before it notices.
#[test]
fn a_field_of_null_is_an_error_at_its_place() {
    let program = program(
        "T next; int x;\n\
         static int Read(T a) { return 1 +\n a.x; }\n\
         static void Set(T a) { a.x\n = 1; }\n\
         static void Change(T a) { a.x++; }\n\
         static int ReadNull() { return Read(null); }\n\
         static void SetNull() { Set(null); }\n\
         static void ChangeNull() { Change(null); }\n\
         static int Deep() { return new(\"T\").next.next.x; }",
    );
    let mut session = started(&program, Limits::default());
    let mut lines = Vec::new();
    let read = program.function::<(), i32>("T", "ReadNull").unwrap();
    let deep = program.function::<(), i32>("T", "Deep").unwrap();
    for function in [read, deep] {
        lines.push(session.call(&function, (), &mut ()).unwrap_err());
    }
    for name in ["SetNull", "ChangeNull"] {
        let function = program.function::<(), ()>("T", name).unwrap();
        lines.push(session.call(&function, (), &mut ()).unwrap_err());
    }

    let is_null = |it: &CallError| it.kind() == CallErrorKind::NullObject;
    assert!(lines.iter().all(is_null), "{lines:?}");
    let lines = lines.iter().map(|it| it.trace()[0].line());
    assert_eq!(lines.collect::<Vec<_>>(), [5, 12, 6, 8]);
}

/// Seen in UZDoom 5.0.4: the arguments are found first.
#[test]
fn a_virtual_function_of_null_is_an_error_at_its_place() {
    let program = program(
        "virtual int F(int a) { return a; }\n\
         static int Divide(int a) { return 1 / a; }\n\
         static int First(int a) { T some = new(\"T\"), none; return none.F(\nDivide(a)); }",
    );
    let first = program.function::<(i32,), i32>("T", "First").unwrap();
    let mut session = started(&program, Limits::default());

    let error = session.call(&first, (1,), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::NullObject);
    assert_eq!((error.trace().len(), error.trace()[0].line()), (1, 5));
    let error = session.call(&first, (0,), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::DivisionByZero);
}

/// Seen in UZDoom 5.0.4, whose trace does not name `Object.Destroy` either.
#[test]
fn a_failed_ondestroy_ends_the_call() {
    let program = program(
        "T other; int left;\n\
         override void OnDestroy() { if (left-- > 0) Destroy(); else other.left = 1; }\n\
         static void Fail(int left, bool is_null) { T it = is_null ? null : new(\"T\");\n\
         if (it) it.left = left;\n\
         it.Destroy(); }",
    );
    let fail = program.function::<(i32, bool), ()>("T", "Fail").unwrap();
    let mut session = started(&program, Limits::default());

    let mut places = |left: i32, is_null: bool| {
        let error = session.call(&fail, (left, is_null), &mut ()).unwrap_err();
        let places = error.trace().iter().take(3);
        let places = places.map(|it| format!("{}:{}", it.function(), it.line()));
        (error.kind(), places.collect::<Vec<_>>().join(" "))
    };
    let null = CallErrorKind::NullObject;
    assert_eq!(
        places(0, false),
        (null, "T.OnDestroy:4 T.Fail:7".to_owned())
    );
    assert_eq!(places(0, true), (null, "T.Fail:7".to_owned()));
    let endless = "T.OnDestroy:4 T.OnDestroy:4 T.OnDestroy:4".to_owned();
    let too_many = CallErrorKind::TooManyNestedCalls;
    assert_eq!(places(i32::MAX, false), (too_many, endless));
}

#[test]
fn an_endless_loop_ends_at_the_limit() {
    let program = program("static void F() { for (;;) ; }");
    let function = program.function::<(), ()>("T", "F").unwrap();
    let mut session = started(&program, Limits::default());
    let error = session.call(&function, (), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
}

/// The limit holds for each call, not for the whole session.
#[test]
fn every_call_may_run_as_many_instructions() {
    let program = program("static int One() { return 1; }");
    let one = program.function::<(), i32>("T", "One").unwrap();
    let mut session = started(&program, Limits::default().with_instructions(3));

    for _ in 0..3 {
        assert_eq!(session.call(&one, (), &mut ()), Ok(1));
    }
}

#[test]
fn a_function_of_another_program_is_refused() {
    let (first, second) = (program("static void F() {}"), program("static void F() {}"));
    let function = second.function::<(), ()>("T", "F").unwrap();

    let error = started(&first, Limits::default())
        .call(&function, (), &mut ())
        .unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::OtherProgram);
    assert_eq!(error.to_string(), "the function belongs to another program");
    let mut session = started(&second.clone(), Limits::default());
    assert_eq!(session.call(&function.clone(), (), &mut ()), Ok(()));
}

#[test]
fn very_long_names_are_shortened() {
    let name = "x".repeat(1000);
    let program = program(&format!("static void {name}() {{ {name}(); }}"));
    let function = program.function::<(), ()>("T", &name).unwrap();

    let error = started(&program, Limits::default())
        .call(&function, (), &mut ())
        .unwrap_err();

    assert!(error.trace()[0].function().len() < 100);
    assert!(format!("{function:?}").len() < 100);
}
