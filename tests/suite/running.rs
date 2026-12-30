//! Finding and calling script functions, as a host does.

use bloodstone::{CallErrorKind, FindErrorKind, Limits, Program, Session};

use crate::interface::load;

fn program(functions: &str) -> Program {
    load(&[("test.zs", &format!("class T\n{{\n{functions}\n}}"))]).unwrap()
}

#[test]
fn add_gives_5() {
    let program = load(&[("add.zs", include_str!("../../samples/add.zs"))]).unwrap();
    let add = program
        .function::<(i32, i32), i32>("Numbers", "Add")
        .unwrap();
    let mut session = Session::start(&program, Limits::default());

    assert_eq!(session.call(&add, (2, 3)), Ok(5));
    assert_eq!(session.call(&add, (i32::MAX, 1)), Ok(i32::MIN));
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
    let mut session = Session::start(&program, Limits::default());

    assert_eq!(session.call(&nothing, ()), Ok(()));
    assert_eq!(session.call(&one, (10,)), Ok(3));
    assert_eq!(session.call(&eight, (100, 1, 2, 3, 4, 5, 6, 7)), Ok(72));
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

#[test]
fn a_failed_call_says_where_and_the_session_stays_usable() {
    let program = program(
        "static int Start() { return\n1 + Endless(1); }\n\
         static int Endless(int a) { return Endless(a); }\n\
         static int Add(int a, int b) { return a + b; }",
    );
    let start = program.function::<(), i32>("T", "Start").unwrap();
    let add = program.function::<(i32, i32), i32>("T", "Add").unwrap();
    let mut session = Session::start(&program, Limits::default().with_nested_calls(3));

    let error = session.call(&start, ()).unwrap_err();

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
    assert_eq!(session.call(&add, (2, 3)), Ok(5));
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
        let error = Session::start(&program, limits)
            .call(&wide, ())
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

    let error = Session::start(&program, limits)
        .call(&endless, (1,))
        .unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyNestedCalls);
    assert_eq!((error.trace().len(), error.left_out()), (100, 19_900));
}

/// The limit holds for each call, not for the whole session.
#[test]
fn every_call_may_run_as_many_instructions() {
    let program = program("static int One() { return 1; }");
    let one = program.function::<(), i32>("T", "One").unwrap();
    let mut session = Session::start(&program, Limits::default().with_instructions(3));

    for _ in 0..3 {
        assert_eq!(session.call(&one, ()), Ok(1));
    }
}

#[test]
fn a_function_of_another_program_is_refused() {
    let (first, second) = (program("static void F() {}"), program("static void F() {}"));
    let function = second.function::<(), ()>("T", "F").unwrap();

    let error = Session::start(&first, Limits::default())
        .call(&function, ())
        .unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::OtherProgram);
    assert_eq!(error.to_string(), "the function belongs to another program");
    let mut session = Session::start(&second.clone(), Limits::default());
    assert_eq!(session.call(&function.clone(), ()), Ok(()));
}

#[test]
fn calling_the_host_is_an_error_for_now() {
    let program = load(&[("rules.zs", include_str!("../../samples/rules.zs"))]).unwrap();
    let attack = program
        .function::<(i32, i32), ()>("Rules", "Attack")
        .unwrap();

    let error = Session::start(&program, Limits::default())
        .call(&attack, (40, 15))
        .unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::NativeUnsupported);
    assert_eq!(
        error.to_string(),
        "rules.zs:8: calling a `native` function is not supported yet, in Rules.Attack"
    );
}

#[test]
fn very_long_names_are_shortened() {
    let name = "x".repeat(1000);
    let program = program(&format!("static void {name}() {{ {name}(); }}"));
    let function = program.function::<(), ()>("T", &name).unwrap();

    let error = Session::start(&program, Limits::default())
        .call(&function, ())
        .unwrap_err();

    assert!(error.trace()[0].function().len() < 100);
    assert!(format!("{function:?}").len() < 100);
}
