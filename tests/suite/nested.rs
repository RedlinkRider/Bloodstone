//! Functions of the host that call scripts again.

use std::panic::{AssertUnwindSafe, catch_unwind};

use bloodstone::{Call, CallError, CallErrorKind, FunctionHandle, Limits, Natives, Session};

use crate::interface::load;

type Function = FunctionHandle<(i32,), i32>;

/// What the native `T.Again(int)` does before and after it calls the script
/// function that the host holds.
struct Host {
    function: Function,
    calls: usize,
}

/// Starts a session of a class `T` with these functions, whose `Again` is
/// native. Gives its function `F`, and a host that calls `G`.
fn started(
    functions: &str,
    limits: Limits,
    again: fn(&mut Call<'_, Host>, i32) -> Result<i32, CallError>,
) -> (Session<Host>, Function, Host) {
    let text = format!("class T {{ native static int Again(int a);\n{functions} }}");
    let program = load(&[("test.zs", &text)]).unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Again", again);
    let host = Host {
        function: program.function("T", "G").unwrap(),
        calls: 0,
    };
    let session = Session::start(&program, &natives, limits).unwrap();
    (session, program.function("T", "F").unwrap(), host)
}

fn call_script(call: &mut Call<'_, Host>, a: i32) -> Result<i32, CallError> {
    call.host().calls += 1;
    let function = call.host().function.clone();
    call.call(&function, (a,))
}

#[test]
fn values_of_the_outer_calls_survive() {
    let (mut session, f, mut host) = started(
        "static int F(int a) { return a - (Again(a + 1) - (a - Again(7))); }\n\
         static int G(int a) { return a + (1 + (2 + (3 + H(a, 4)))); }\n\
         static int H(int a, int b) { return a - b; }",
        Limits::default(),
        |call, a| Ok(call_script(call, a)? + call_script(call, 0)?),
    );

    // G(a) = 2a + 2, so Again(a) = 2a + 4: 100 - (206 - (100 - 18))
    assert_eq!(session.call(&f, (100,), &mut host), Ok(-24));
    assert_eq!(host.calls, 4);
}

/// The tests run with a stack of 2 MiB.
#[test]
fn endless_nesting_ends_at_a_limit_of_its_own() {
    let functions = "static int F(int a) { return Again(a); }\n\
                     static int G(int a) { return Again(a); }";
    let (mut session, f, mut host) = started(functions, Limits::default(), call_script);

    for _ in 0..2 {
        host.calls = 0;
        let error = session.call(&f, (1,), &mut host).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::TooManyNestedHostCalls);
        assert_eq!(
            error.to_string(),
            "test.zs:3: too many nested calls of `native` functions, in T.G"
        );
        assert_eq!(host.calls, 100);
        assert_eq!((error.trace().len(), error.left_out()), (100, 1));
    }

    // The other limits count across all levels.
    let kind = |limits| {
        let (mut session, f, mut host) = started(functions, limits, call_script);
        session.call(&f, (1,), &mut host).unwrap_err().kind()
    };
    let limits = Limits::default();
    assert_eq!(
        kind(limits.with_nested_host_calls(7).with_nested_calls(9)),
        CallErrorKind::TooManyNestedHostCalls
    );
    assert_eq!(
        kind(limits.with_nested_calls(50)),
        CallErrorKind::TooManyNestedCalls
    );
    assert_eq!(
        kind(limits.with_instructions(50)),
        CallErrorKind::TooManyInstructions
    );
}

#[test]
fn an_error_within_names_all_scripts_that_were_running() {
    let functions = "static int F(int a) { return 1 + Again(a); }\n\
                     static int G(int a) { return\nH(a); }\n\
                     static int H(int a) { return H(a); }";
    let limits = Limits::default().with_nested_calls(4);
    let (mut session, f, mut host) = started(functions, limits, call_script);

    let error = session.call(&f, (1,), &mut host).unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::TooManyNestedCalls);
    let places = error.trace().iter().map(|it| (it.function(), it.line()));
    assert_eq!(
        places.collect::<Vec<_>>(),
        [("T.H", 5), ("T.H", 5), ("T.G", 4), ("T.F", 2)]
    );
    assert_eq!(error.left_out(), 0);
}

#[test]
fn the_host_can_go_on_after_an_error_but_not_past_the_limit() {
    let functions = "static int F(int a) { return a - Again(a); }\n\
                     static int G(int a) { return G(a); }";
    let ignore = |call: &mut Call<'_, Host>, a| Ok(call_script(call, a).unwrap_or(3));

    let limits = Limits::default().with_nested_calls(10);
    let (mut session, f, mut host) = started(functions, limits, ignore);
    assert_eq!(session.call(&f, (10,), &mut host), Ok(7));

    let limits = Limits::default().with_instructions(1000);
    let (mut session, f, mut host) = started(functions, limits, ignore);
    let error = session.call(&f, (10,), &mut host).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::TooManyInstructions);
    assert_eq!(error.trace()[0].function(), "T.F");
}

/// The panic leaves `G` and the inner `Again` running, which must not count.
#[test]
fn the_host_can_catch_its_own_panic_within_a_call() {
    let functions = "static int F(int a) { return a - Again(a) - Again(a); }\n\
                     static int G(int a) { return Again(0 - a); }";
    let limits = Limits::default()
        .with_nested_calls(2)
        .with_nested_host_calls(2);
    let (mut session, f, mut host) = started(functions, limits, |call, a| {
        assert!(a >= 0, "a planned panic");
        let result = catch_unwind(AssertUnwindSafe(|| call_script(call, a)));
        assert!(result.is_err());
        Ok(3)
    });

    assert_eq!(session.call(&f, (10,), &mut host), Ok(4));
}

#[test]
fn a_function_of_another_program_is_refused_within_a_call() {
    let functions = "static int F(int a) { return Again(a); }\nstatic int G(int a) { return a; }";
    let (mut session, f, mut host) = started(functions, Limits::default(), call_script);
    let (_, _, other) = started(functions, Limits::default(), call_script);
    host.function = other.function;

    let error = session.call(&f, (1,), &mut host).unwrap_err();

    assert_eq!(error.kind(), CallErrorKind::OtherProgram);
    assert_eq!(error.trace()[0].function(), "T.F");
}
