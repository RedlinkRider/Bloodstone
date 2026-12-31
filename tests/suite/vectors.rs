//! Vectors and quaternions that scripts and the host exchange.

use bloodstone::{Call, CallError, CallErrorKind, Limits, Natives, Object, Out, Quat, Session};

use crate::interface::load;

type Game = Vec<f64>;

fn start(members: &str, natives: &Natives<Game>) -> (bloodstone::Program, Session<Game>) {
    let script = format!("class T {{ {members} }} class Other {{}}");
    let program = load(&[("test.zs", &script)]).unwrap();
    let session = Session::start(&program, natives, Limits::default()).unwrap();
    (program, session)
}

/// Runs `T.Run` of a class with these members, which gives 0 if all is right.
fn run(members: &str, natives: &Natives<Game>) -> Result<i32, CallError> {
    let (program, mut session) = start(members, natives);
    let run = program.function::<(), i32>("T", "Run").unwrap();
    session.call(&run, (), &mut Game::new())
}

#[test]
fn the_host_calls_with_vectors() {
    let members = "static Vector2 Two(Vector2 a, int by) { return a * by; }
        static Vector4, int, Vector3 Mix(int a, Vector3 b, Vector4 c, double d, Vector2 e) {
            return c + (b, d), a * 2, (e, a);
        }
        static Quat Join(Quat a, Quat b) { return a * b; }";
    let (program, mut session) = start(members, &Natives::new());
    let mut game = Game::new();

    let two = program.function::<([f64; 2], i32), [f64; 2]>("T", "Two");
    let found = session.call(&two.unwrap(), ([1.5, -2.0], 2), &mut game);
    assert_eq!(found, Ok([3.0, -4.0]));

    type Mixed = ([f64; 4], i32, [f64; 3]);
    let mix = program.function::<(i32, [f64; 3], [f64; 4], f64, [f64; 2]), Mixed>("T", "Mix");
    let arguments = (
        7,
        [1.0, 2.0, 3.0],
        [10.0, 20.0, 30.0, 40.0],
        4.0,
        [5.0, 6.0],
    );
    let found = session.call(&mix.unwrap(), arguments, &mut game);
    let expected = ([11.0, 22.0, 33.0, 44.0], 14, [5.0, 6.0, 7.0]);
    assert_eq!(found, Ok(expected));

    let join = program.function::<(Quat, Quat), Quat>("T", "Join");
    let quat = |x, y, z, w| Quat { x, y, z, w };
    let arguments = (quat(1.0, 2.0, 3.0, 4.0), quat(0.5, -1.0, 2.0, 0.25));
    let found = session.call(&join.unwrap(), arguments, &mut game);
    assert_eq!(found, Ok(quat(9.25, -4.0, 6.75, -3.5)));
    assert_eq!(Quat::default(), quat(0.0, 0.0, 0.0, 0.0));
}

#[test]
fn scripts_call_with_vectors() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Wind",
        |call: &mut Call<Game>, at: [f64; 3], strength: Out<f64>, by: [f64; 2]| {
            call.set(strength, 0.5)?;
            Ok([at[1] + by[0], at[2] + by[1], at[0]])
        },
    );
    natives.add("T", "Turn", |_: &mut Call<Game>, by: Quat, at: [f64; 4]| {
        let w = by.w + at[3];
        Ok((3, Quat { w, ..by }, [at[0], at[1]]))
    });
    let members = "native static Vector3 Wind(Vector3 at, out double strength, Vector2 by);
        native static int, Quat, Vector2 Turn(Quat by, Vector4 at);
        static int Run() {
            int before = 7; double x; Vector3 v = Wind((1, 2, 3), x, (10, 20)); int after = 8;
            if (v != (12, 23, 1) || x != 0.5 || before != 7 || after != 8) return 1;
            let [i, q, w] = Turn(Quat(1, 2, 3, 4), (5, 6, 7, 8));
            if (i != 3 || q != Quat(1, 2, 3, 12) || w != (5, 6)) return 2;
            return 0;
        }";
    assert_eq!(run(members, &natives), Ok(0));
}

#[test]
fn out_parameters_can_be_vectors() {
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Change",
        |call: &mut Call<Game>, a: Out<[f64; 3]>, b: Out<[f64; 2]>, c: Out<Quat>| {
            let [x, y, z] = call.get(a)?;
            call.set(a, [z, y + 1.0, x])?;
            let [x, y] = call.get(b)?;
            call.set(b, [y, x])?;
            let old = call.get(c)?;
            call.set(c, Quat { w: 9.0, ..old })?;
            // It is set at once.
            call.get(a)
        },
    );
    natives.add("T", "Lost", |call: &mut Call<Game>, a: Out<[f64; 3]>| {
        assert!(a.is_null());
        let kinds = [
            call.get(a).unwrap_err().kind(),
            call.set(a, [1.0; 3]).unwrap_err().kind(),
        ];
        assert_eq!(kinds, [CallErrorKind::NullObject; 2]);
        Ok(())
    });
    let members = "int before; Vector3 a; int between; Quat c; int after;
        native static Vector3 Change(out Vector3 a, out Vector2 b, out Quat c);
        native static void Lost(out Vector3 a);
        static int Run() {
            int x = 5; Vector3 a = (1, 2, 3); Vector2 b = (4, 5); Quat c = Quat(1, 2, 3, 4); int y = 6;
            if (Change(a, b, c) != (3, 3, 1) || a != (3, 3, 1) || b != (5, 4)) return 1;
            if (c != Quat(1, 2, 3, 9) || x != 5 || y != 6) return 2;
            T it = new(\"T\"); it.before = 1; it.between = 2; it.after = 3; it.a = (1, 2, 3);
            // Two parameters can stand for the same numbers.
            Change(it.a, it.a.xy, it.c);
            if (it.a != (3, 3, 1) || it.c != Quat(0, 0, 0, 9)) return 3;
            if (it.before != 1 || it.between != 2 || it.after != 3) return 4;
            Lost(null);
            return 0;
        }";
    assert_eq!(run(members, &natives), Ok(0));
}

/// Eight values with four numbers each are the most.
#[test]
fn many_wide_values_are_exchanged() {
    type Wide = [f64; 4];
    let mut natives = Natives::new();
    natives.add(
        "T",
        "Shift",
        |_: &mut Call<Game>,
         a: Wide,
         b: Wide,
         c: Wide,
         d: Wide,
         e: Wide,
         f: Wide,
         g: Wide,
         h: Wide| { Ok((h, a, b, c, d, e, f, g)) },
    );
    let (names, types) = ("a, b, c, d, e, f, g, h", ["Vector4"; 8].join(", "));
    let parameters = names.replace(", ", ", Vector4 ");
    let members = format!(
        "native static {types} Shift(Vector4 {parameters});
        static {types} Twice(Vector4 {parameters}) {{
            [{names}] = Shift({names}); [{names}] = Shift({names}); return {names};
        }}"
    );
    let (program, mut session) = start(&members, &natives);
    let row = |from: u8| [0, 1, 2, 3].map(|it| f64::from(from * 4 + it));
    let [a, b, c, d, e, f, g, h] = [0, 1, 2, 3, 4, 5, 6, 7].map(row);
    type All = (Wide, Wide, Wide, Wide, Wide, Wide, Wide, Wide);
    let twice = program.function::<All, All>("T", "Twice").unwrap();

    let found = session.call(&twice, (a, b, c, d, e, f, g, h), &mut Game::new());

    assert_eq!(found, Ok((g, h, a, b, c, d, e, f)));
}

/// The place of an object depends on how wide the values before it are.
#[test]
fn objects_behind_vectors_are_checked() {
    let mut natives = Natives::new();
    natives.add("T", "Give", |call: &mut Call<Game>, it: Option<Object>| {
        // As the number of an object, this would be another one.
        call.host().push(1.0);
        Ok(([1.0, f64::from_bits(1), 3.0], it))
    });
    let members = "native static Vector3, T Give(Object it);
        static T Made() { return new(\"T\"); }
        static Other Wrong() { return new(\"Other\"); }
        static int Take(Vector3 a, T it) { return a.x + (it != null); }
        static bool Get(Object it) { let [v, found] = Give(it); return found == it; }";
    let (program, mut session) = start(members, &natives);
    let mut game = Game::new();
    let made = program.function::<(), Option<Object>>("T", "Made").unwrap();
    let wrong = program
        .function::<(), Option<Object>>("T", "Wrong")
        .unwrap();
    let take = program.function::<([f64; 3], Option<Object>), i32>("T", "Take");
    let (take, get) = (take.unwrap(), program.function("T", "Get").unwrap());
    let good = session.call(&made, (), &mut game).unwrap();
    let bad = session.call(&wrong, (), &mut game).unwrap();
    // The bits of the last one are the number of the object that does not fit.
    let vector = [1.0, 2.0, f64::from_bits(2)];

    assert_eq!(session.call(&take, (vector, good), &mut game), Ok(2));
    let kind = |result: Result<i32, CallError>| result.unwrap_err().kind();
    let refused = session.call(&take, (vector, bad), &mut game);
    assert_eq!(kind(refused), CallErrorKind::OtherClass);
    assert_eq!(session.call(&get, (good,), &mut game), Ok(true));
    let refused: Result<bool, _> = session.call(&get, (bad,), &mut game);
    assert_eq!(kind(refused.map(i32::from)), CallErrorKind::OtherClass);
}

#[test]
fn vectors_have_to_be_the_right_ones() {
    let members = "static Vector4 F(Quat a, out Vector2 b) { return (1, 2, 3, 4); }
        static Vector3 G(Vector3 a) { return a; }";
    let (program, _) = start(members, &Natives::new());

    let message = |it: Result<_, bloodstone::FindError>| match it {
        Ok(()) => String::new(),
        Err(error) => error.to_string(),
    };
    let found = program.function::<([f64; 4],), Quat>("T", "F").map(|_| ());
    assert_eq!(
        message(found),
        "`T.F` is declared as `Vector4 (Quat, out Vector2)`, not `Quat (Vector4)`"
    );
    let found = program.function::<([f64; 2],), f64>("T", "G").map(|_| ());
    assert_eq!(
        message(found),
        "`T.G` is declared as `Vector3 (Vector3)`, not `double (Vector2)`"
    );
}
