//! Scripts that call functions of the host.

use bloodstone::{Call, CallError, CallErrorKind, Limits, Natives, Session};

use crate::interface::load;

/// The smallest possible game.
#[derive(Debug, Default)]
struct Game {
    health: i32,
    seen: Vec<i32>,
}

/// The errors of starting a session with a script and functions of the host.
fn link_errors(script: &str, natives: &Natives<Game>) -> String {
    let program = load(&[("test.zs", script)]).unwrap();
    let error = Session::start(&program, natives, Limits::default()).unwrap_err();
    assert_eq!(error.errors().len(), error.to_string().lines().count());
    error.to_string()
}

#[test]
fn an_attack_hurts() {
    let program = load(&[("rules.zs", include_str!("../../samples/rules.zs"))]).unwrap();
    let attack = program
        .function::<(i32, i32), ()>("Rules", "Attack")
        .unwrap();
    let mut natives = Natives::new();
    natives.add("rules", "HURT", |call: &mut Call<Game>, amount: i32| {
        call.host().health -= amount;
        Ok(())
    });
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game {
        health: 100,
        ..Game::default()
    };

    session.call(&attack, (40, 15), &mut game).unwrap();
    assert_eq!(game.health, 75);

    // The game is only lent, so the next call can get another one.
    let mut other = Game::default();
    session.call(&attack, (1, 0), &mut other).unwrap();
    assert_eq!((game.health, other.health), (75, -1));
}

#[test]
fn arguments_arrive_in_order_and_results_come_back() {
    let program = load(&[(
        "test.zs",
        "class T { \
         native static int Zero(); \
         native static int Two(int a, int b); \
         native static int Eight(int a, int b, int c, int d, int e, int f, int g, int h); \
         static int F(int a) { \
             return a - Two(a, Two(Zero(), 7)) - Eight(1, 2, 3, 4, 5, 6, 7, a); } }",
    )])
    .unwrap();
    let function = program.function::<(i32,), i32>("T", "F").unwrap();
    let mut natives = Natives::new();
    natives
        .add("T", "Zero", |_: &mut Call<Game>| Ok(-5))
        .add("T", "Two", |call: &mut Call<Game>, a: i32, b: i32| {
            call.host().seen.extend([a, b]);
            Ok(a - b)
        })
        .add("T", "Eight", eight);
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game::default();

    // Two(-5, 7) = -12, Two(100, -12) = 112, 100 - 112 - 9
    assert_eq!(session.call(&function, (100,), &mut game), Ok(-21));
    assert_eq!(game.seen, [-5, 7, 100, -12, 1, 2, 3, 4, 5, 6, 7, 100]);
}

#[test]
fn a_bool_is_a_bool_for_the_host() {
    let program = load(&[(
        "test.zs",
        "class T { native static bool Not(bool a); \
         static bool Both(bool a, bool b) { return a && Not(!b); } \
         static int Truth(bool a) { return a + 1; } }",
    )])
    .unwrap();
    let both = program.function::<(bool, bool), bool>("T", "Both").unwrap();
    let truth = program.function::<(bool,), i32>("T", "Truth").unwrap();
    assert!(program.function::<(i32,), i32>("T", "Truth").is_err());
    assert!(program.function::<(bool, bool), i32>("T", "Both").is_err());
    let mut natives = Natives::new();
    natives.add("T", "Not", |_: &mut Call<Game>, a: bool| Ok(!a));
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game::default();

    for (a, b) in [(false, false), (false, true), (true, false), (true, true)] {
        let result = session.call(&both, (a, b), &mut game);
        assert_eq!(result, Ok(a && b), "{a} {b}");
    }
    assert_eq!(session.call(&truth, (true,), &mut game), Ok(2));
}

#[test]
fn a_double_is_an_f64_for_the_host() {
    let program = load(&[(
        "test.zs",
        "class T { native static double Half(double a); \
         static double F(double a, int b) { return Half(a) + Half(b); } }",
    )])
    .unwrap();
    let function = program.function::<(f64, i32), f64>("T", "F").unwrap();
    assert!(program.function::<(i32, f64), f64>("T", "F").is_err());
    let mut natives = Natives::new();
    natives.add("T", "Half", |_: &mut Call<Game>, a: f64| Ok(a / 2.0));
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game::default();

    let result = session.call(&function, (0.5, -3), &mut game);
    assert_eq!(result, Ok(-1.25));
    let result = session.call(&function, (f64::INFINITY, 1), &mut game);
    assert_eq!(result, Ok(f64::INFINITY));
}

#[test]
fn several_results_are_a_tuple_for_the_host() {
    let program = load(&[(
        "test.zs",
        "class T { native static int, double, bool Split(double a); \
         static bool, int, double F(double a) \
         { int i; double d; bool b; [i, d, b] = Split(a); return b, i, d; } \
         static int First(double a) { return Split(a) + Split(a + 1); } }",
    )])
    .unwrap();
    let function = program
        .function::<(f64,), (bool, i32, f64)>("T", "F")
        .unwrap();
    let first = program.function::<(f64,), i32>("T", "First").unwrap();
    let error = program.function::<(f64,), bool>("T", "F").unwrap_err();
    assert_eq!(
        error.to_string(),
        "`T.F` is declared as `bool, int, double (double)`, not `bool (double)`"
    );
    let mut natives = Natives::new();
    natives.add("T", "Split", |_: &mut Call<Game>, a: f64| {
        Ok((7, a / 2.0, a > 1.0))
    });
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game::default();

    let result = session.call(&function, (3.0,), &mut game);
    assert_eq!(result, Ok((true, 7, 1.5)));
    assert_eq!(session.call(&first, (3.0,), &mut game), Ok(14));
}

#[test]
fn up_to_eight_results_arrive_in_order() {
    let program = load(&[(
        "test.zs",
        "class T { static int, int, int, int, int, int, int, int F() \
         { return 1, 2, 3, 4, 5, 6, 7, 8; } }",
    )])
    .unwrap();
    type Eight = (i32, i32, i32, i32, i32, i32, i32, i32);
    let function = program.function::<(), Eight>("T", "F").unwrap();
    let mut session = Session::start(&program, &Natives::<()>::new(), Limits::default()).unwrap();
    let result = session.call(&function, (), &mut ());
    assert_eq!(result, Ok((1, 2, 3, 4, 5, 6, 7, 8)));
}

#[expect(
    clippy::too_many_arguments,
    reason = "the most that a native function can have"
)]
fn eight(
    call: &mut Call<'_, Game>,
    a: i32,
    b: i32,
    c: i32,
    d: i32,
    e: i32,
    f: i32,
    g: i32,
    h: i32,
) -> Result<i32, CallError> {
    call.host().seen.extend([a, b, c, d, e, f, g, h]);
    Ok(9)
}

#[test]
fn every_missing_or_other_function_is_reported_at_the_start() {
    let mut natives = Natives::new();
    natives
        .add("T", "Fits", |_: &mut Call<Game>| Ok(()))
        .add("T", "Takes", |_: &mut Call<Game>, _: i32, _: i32| Ok(()))
        .add("T", "Gives", |_: &mut Call<Game>| Ok(()))
        .add("T", "Aims", |_: &mut Call<Game>, _: f64| Ok(1.0));

    let errors = link_errors(
        "class T {\n\
         native static void Fits();\n\
         native static void Missing();\n\
         native static void Takes(int a);\n\
         native static int Gives();\n\
         native static Vector2 Aims(out Vector3 way);\n\
         }",
        &natives,
    );

    assert_eq!(
        errors,
        "test.zs:3: the host does not offer the `native` function `T.Missing`\n\
         test.zs:4: `T.Takes` is declared as `void (int)`, but the host offers `void (int, int)`\n\
         test.zs:5: `T.Gives` is declared as `int ()`, but the host offers `void ()`\n\
         test.zs:6: `T.Aims` is declared as `Vector2 (out Vector3)`, but the host offers `double (double)`"
    );
}

#[test]
fn only_what_a_script_declares_native_is_used_and_the_last_one_wins() {
    let program = load(&[(
        "test.zs",
        "class T { native static int N(); static int S() { return 1; } \
         static int F() { return N() + S(); } }",
    )])
    .unwrap();
    let function = program.function::<(), i32>("T", "F").unwrap();
    let mut natives = Natives::new();
    natives
        .add("T", "N", |_: &mut Call<()>, _: i32| Ok(()))
        .add("t", "n", |_: &mut Call<()>| Ok(10))
        .add("T", "S", |_: &mut Call<()>, _: i32| Ok(20))
        .add("T", "Unknown", |_: &mut Call<()>| Ok(30))
        .add("Unknown", "N", |_: &mut Call<()>| Ok(40));

    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();

    assert_eq!(session.call(&function, (), &mut ()), Ok(11));
}

#[test]
fn an_error_of_the_host_ends_the_call_and_names_the_script() {
    let program = load(&[(
        "test.zs",
        "class T { native static void Check(int a);\n\
         static void Inner(int a) {\nCheck(a); }\n\
         static void Outer(int a) { Inner(a); Check(0); } }",
    )])
    .unwrap();
    let outer = program.function::<(i32,), ()>("T", "Outer").unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Check", |call: &mut Call<Game>, a: i32| {
        call.host().seen.push(a);
        if a < 0 {
            return Err(CallError::new("negative\u{1b}[2J"));
        }
        Ok(())
    });
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let mut game = Game::default();

    let error = session.call(&outer, (-1,), &mut game).unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::Host);
    assert!(error.to_string().starts_with("test.zs:3: negative"));
    assert!(error.to_string().ends_with(", in T.Inner"));
    assert!(!error.to_string().contains('\u{1b}'));
    let functions = error.trace().iter().map(|it| (it.function(), it.line()));
    assert_eq!(
        functions.collect::<Vec<_>>(),
        [("T.Inner", 3), ("T.Outer", 4)]
    );
    assert_eq!(game.seen, [-1]);
    assert_eq!(session.call(&outer, (1,), &mut game), Ok(()));
    assert_eq!(game.seen, [-1, 1, 0]);
}

/// A host may catch its own panic and go on with the session.
#[test]
fn a_panic_of_the_host_leaves_nothing_running() {
    let program = load(&[(
        "test.zs",
        "class T { native static int Fail(int a); static int F(int a) { return Fail(a); } }",
    )])
    .unwrap();
    let function = program.function::<(i32,), i32>("T", "F").unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Fail", |_: &mut Call<()>, a: i32| {
        assert!(a >= 0, "a planned panic");
        Ok(a)
    });
    let limits = Limits::default().with_nested_calls(1);
    let mut session = Session::start(&program, &natives, limits).unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        session.call(&function, (-1,), &mut ())
    }));

    assert!(result.is_err());
    assert_eq!(session.call(&function, (1,), &mut ()), Ok(1));
}

/// A `uint` is a `u32` on both sides, and no `i32`.
#[test]
fn numbers_without_a_sign_reach_the_host_and_return() {
    let program = load(&[(
        "test.zs",
        "class T { native static uint, uint Split(uint a); \
         static uint F(uint a) { uint b, c; [b, c] = Split(a); return b / c; } }",
    )])
    .unwrap();
    assert!(program.function::<(i32,), u32>("T", "F").is_err());
    assert!(program.function::<(u32,), i32>("T", "F").is_err());
    let function = program.function::<(u32,), u32>("T", "F").unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Split", |call: &mut Call<Vec<u32>>, a: u32| {
        call.host().push(a);
        Ok((a, 2_u32))
    });
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();

    let mut seen = Vec::new();
    assert_eq!(
        session.call(&function, (u32::MAX,), &mut seen),
        Ok(2_147_483_647)
    );
    assert_eq!(seen, [u32::MAX]);
}
