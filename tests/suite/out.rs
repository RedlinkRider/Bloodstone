//! `out` parameters of functions that the host offers.

use bloodstone::{Call, CallError, CallErrorKind, Limits, Natives, Object, Out, Program, Session};

use crate::interface::load;

/// What the host keeps although it should not.
#[derive(Default)]
struct Game {
    kept: Option<Out<i32>>,
    object: Option<Object>,
}

/// Runs `T.Run` of a class with these members.
fn run(members: &str, natives: &Natives<Game>, game: &mut Game) -> Result<i32, CallError> {
    let (program, mut session) = start(members, natives);
    let run = program.function::<(), i32>("T", "Run").unwrap();
    session.call(&run, (), game)
}

fn start(members: &str, natives: &Natives<Game>) -> (Program, Session<Game>) {
    let script = format!("class T {{ {members} }}");
    let program = load(&[("test.zs", &script)]).unwrap();
    let session = Session::start(&program, natives, Limits::default()).unwrap();
    (program, session)
}

#[test]
fn out_parameters_are_read_and_set() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Mix",
        |call: &mut Call<Game>, a: Out<i32>, by: i32, b: Out<f64>, c: Out<bool>, d: Out<u32>| {
            let old = call.get(a)?;
            call.set(a, old * by)?;
            let old = call.get(b)?;
            call.set(b, old / 2.0)?;
            let old = call.get(c)?;
            call.set(c, !old)?;
            let old = call.get(d)?;
            call.set(d, old.wrapping_sub(1))?;
            // It is set at once.
            Ok((call.get(a)?, call.get(b)? + 1.0))
        },
    );
    let members = "int a; double b; bool c; uint d;
        native static int, double Mix(out int a, int by, out double b, out bool c, out uint d);
        static int Run() {
            int x = 7; double y = 5; bool z; uint w;
            let [p, q] = Mix(x, 3, y, z, w);
            if (p != 21 || q != 3.5 || x != 21 || y != 2.5 || !z || w != uint(-1)) return 1;
            T it = new(\"T\"); it.a = 2; it.b = 1; it.c = true; it.d = 9;
            [p, q] = Mix(it.a, -4, it.b, it.c, it.d);
            if (p != -8 || q != 1.5 || it.a != -8 || it.b != 0.5 || it.c || it.d != 8) return 2;
            return 0;
        }";
    assert_eq!(run(members, &natives, &mut Game::default()), Ok(0));
}

#[test]
fn two_out_parameters_can_be_the_same_variable() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Both",
        |call: &mut Call<Game>, a: Out<i32>, b: Out<i32>| {
            call.set(a, 5)?;
            let seen = call.get(b)?;
            call.set(b, seen + 1)?;
            call.get(a)
        },
    );
    let members = "native static int Both(out int a, out int b);
        static int Through(out int a) { return Both(a, a); }
        static int Run() { int x, y; return Both(x, x) * 100 + Both(x, y) * 10 + Through(y); }";
    assert_eq!(run(members, &natives, &mut Game::default()), Ok(656));
}

#[test]
fn objects_have_to_be_of_the_declared_class() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Give",
        |call: &mut Call<Game>, it: Option<Object>, to: Out<Option<Object>>| {
            let before = call.get(to)?;
            call.set(to, it)?;
            Ok((call.get(to)? == it, before.is_some()))
        },
    );
    let members = "T other; int id;
        native static bool, bool Give(Object it, out T to);
        static int Run() {
            T a = new(\"T\"); T x; a.id = 4;
            let [same, had] = Give(a, x);
            if (!same || had || x != a) return 1;
            [same, had] = Give(null, x);
            if (!same || !had || x) return 2;
            [same, had] = Give(a, a.other);
            if (!same || had || a.other.id != 4) return 3;
            T gone = new(\"T\"); a.other = gone; gone.Destroy();
            [same, had] = Give(null, a.other);
            if (!same || had) return 4;
            Give(new(\"Object\"), x);
            return 5;
        }";
    let error = run(members, &natives, &mut Game::default()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherClass);

    let mut natives = Natives::new();
    natives.add(
        "T",
        "Set",
        |call: &mut Call<Game>, to: Out<Option<Object>>| {
            let object = call.host().object;
            call.set(to, object)
        },
    );
    let members = "native static void Set(out T to); static T Make() { return new(\"T\"); }
        static int Run() { T it; Set(it); return it != null; }";
    let (program, mut first) = start(members, &natives);
    let make = program.function::<(), Option<Object>>("T", "Make").unwrap();
    let run = program.function::<(), i32>("T", "Run").unwrap();
    let mut game = Game::default();
    game.object = first.call(&make, (), &mut game).unwrap();
    assert_eq!(first.call(&run, (), &mut game), Ok(1));
    let mut second = Session::start(&program, &natives, Limits::default()).unwrap();
    let error = second.call(&run, (), &mut game).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherSession);
}

#[test]
fn null_is_nothing_to_read_or_set() {
    let mut natives = Natives::new();
    natives
        .add("T", "Has", |_: &mut Call<Game>, it: Out<i32>| {
            Ok(!it.is_null())
        })
        .add("T", "Get", |call: &mut Call<Game>, it: Out<i32>| {
            call.get(it)
        })
        .add("T", "Set", |call: &mut Call<Game>, it: Out<i32>| {
            call.set(it, 1)
        });
    let result = |text: &str| {
        let members = format!(
            "int a; native static bool Has(out int a);
            native static int Get(out int a);
            native static void Set(out int a);
            static int Run() {{ T none; int x; {text} }}"
        );
        run(&members, &natives, &mut Game::default()).map_err(|it| it.to_string())
    };
    let error = "test.zs:4: a script uses an object or argument that is `null`, in T.Run";
    assert_eq!(result("return Has(x) * 10 + Has(null);"), Ok(10));
    assert_eq!(result("return Has(none.a);"), Ok(0));
    assert_eq!(result("return Get(null);"), Err(error.to_owned()));
    assert_eq!(result("Set(none.a); return 0;"), Err(error.to_owned()));
}

/// Scripts can run in between and use many registers.
#[test]
fn an_out_parameter_outlives_calls_of_scripts() {
    let members = "int a;
        native static int Ask(out int to);
        static int Deep(int left) { int a = left; if (left > 0) a += Deep(left - 1); return a; }
        static int Nested() { int own; Ask(own); return own; }
        static int Run() {
            int x = 1; T it = new(\"T\"); it.a = 2;
            return Ask(x) + Ask(it.a) + x * 1000 + it.a * 100000;
        }";
    let program = load(&[("test.zs", &format!("class T {{ {members} }}"))]).unwrap();
    let deep = program.function::<(i32,), i32>("T", "Deep").unwrap();
    let nested = program.function::<(), i32>("T", "Nested").unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Ask", move |call: &mut Call<Game>, to: Out<i32>| {
        if call.get(to)? == 0 {
            // From `Nested`, which another one is waiting for.
            let outer = call.host().kept;
            let error = call.set(outer.unwrap(), 9).unwrap_err();
            assert_eq!(error.kind(), CallErrorKind::OtherCall);
            return call.set(to, 3).map(|()| 0);
        }
        call.host().kept = Some(to);
        let sum = call.call(&deep, (150,))?;
        let own = call.call(&nested, ())?;
        let old = call.get(to)?;
        call.set(to, old + own)?;
        Ok(sum)
    });
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let run = program.function::<(), i32>("T", "Run").unwrap();
    let sum = 150 * 151 / 2;
    let result = session.call(&run, (), &mut Game::default());
    assert_eq!(result, Ok(2 * sum + 4 * 1000 + 5 * 100_000));
}

#[test]
fn an_out_parameter_of_another_call_does_nothing() {
    let mut natives = Natives::new();
    natives
        .add("T", "Keep", |call: &mut Call<Game>, it: Out<i32>| {
            call.host().kept = Some(it);
            Ok(())
        })
        .add("T", "Use", |call: &mut Call<Game>, _: Out<i32>| {
            let kept = call.host().kept.unwrap();
            let kinds = [call.get(kept).map(|_| ()), call.set(kept, 9)];
            let kinds = kinds.map(|it| it.unwrap_err().kind());
            assert_eq!(kinds, [CallErrorKind::OtherCall; 2]);
            Ok(())
        });
    let members = "native static void Keep(out int a); native static void Use(out int a);
        static int Run() { int a = 1; Keep(a); Use(a); return a; }
        static int Later() { int a = 1; Use(a); return a; }";
    let (program, mut first) = start(members, &natives);
    let mut second = Session::start(&program, &natives, Limits::default()).unwrap();
    let run = program.function::<(), i32>("T", "Run").unwrap();
    let later = program.function::<(), i32>("T", "Later").unwrap();
    let mut game = Game::default();
    assert_eq!(first.call(&run, (), &mut game), Ok(1));
    assert_eq!(first.call(&later, (), &mut game), Ok(1));
    // It is the first call there too.
    game.kept = None;
    assert_eq!(first.call(&run, (), &mut game), Ok(1));
    assert_eq!(second.call(&later, (), &mut game), Ok(1));
}

#[test]
fn a_call_of_another_session_has_the_same_number_but_is_another_one() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Ask",
        |call: &mut Call<Game>, it: Out<i32>| match call.host().kept {
            None => {
                call.host().kept = Some(it);
                Ok(0)
            }
            Some(kept) => Ok(i32::from(call.set(kept, 9).is_err())),
        },
    );
    let members = "native static int Ask(out int a); static int Run() { int a; return Ask(a); }";
    let mut game = Game::default();
    assert_eq!(run(members, &natives, &mut game), Ok(0));
    assert_eq!(run(members, &natives, &mut game), Ok(1));
}

#[test]
fn out_belongs_to_the_types_of_a_function() {
    let link = |members: &str, natives: &Natives<()>| {
        let program = load(&[("test.zs", &format!("class T {{ {members} }}"))]).unwrap();
        let session = Session::start(&program, natives, Limits::default());
        session.map(|_| ()).map_err(|it| it.to_string())
    };
    let mut natives = Natives::new();
    natives.add("T", "A", |_: &mut Call<()>, _: Out<i32>| Ok(()));
    let message = |declared, offered| {
        Err(format!(
            "test.zs:1: `T.A` is declared as `void ({declared})`, but the host offers `void ({offered})`"
        ))
    };
    assert_eq!(link("native static void A(out int a);", &natives), Ok(()));
    let result = link("native static void A(int a);", &natives);
    assert_eq!(result, message("int", "out int"));
    let result = link("native static void A(out uint a);", &natives);
    assert_eq!(result, message("out uint", "out int"));
    natives.add("T", "A", |_: &mut Call<()>, _: i32| Ok(()));
    let result = link("native static void A(out int a);", &natives);
    assert_eq!(result, message("out int", "int"));
}
