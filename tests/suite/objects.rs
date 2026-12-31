//! Objects of scripts in the hands of a host.

use bloodstone::{
    Arguments, Call, CallError, CallErrorKind, FindErrorKind, Limits, Natives, Object, Program,
    Returned, Session,
};

use crate::interface::load;

const MONSTERS: &str = "\
class Monster
{
	int Health;
	Monster Target;
	static Monster Spawn(int health) { let it = new(); it.Health = health; return it; }
	static Monster Nobody() { return null; }
	static int Left(Monster it) { return it ? it.Health : -1; }
	static void Aim(Monster it, Monster at) { it.Target = at; }
	static Monster Aimed(Monster it) { return it.Target; }
	static Monster, int, Monster Both(Monster it) { return it.Target, it.Health, it; }
	static void End(Monster it) { it.Destroy(); }
}
class Imp : Monster
{
	static Imp Make() { return new(); }
	static bool IsImp(Imp it) { return it is \"Imp\"; }
}
class Rock { static Rock Make() { return new(); } }
";

/// What the host remembers of the objects that scripts showed it.
type Seen = Vec<Option<Object>>;

struct Game {
    program: Program,
    session: Session<Seen>,
    seen: Seen,
}

impl Game {
    fn new(script: &str, natives: &Natives<Seen>) -> Self {
        let program = load(&[("test.zs", script)]).unwrap();
        let session = Session::start(&program, natives, Limits::default()).unwrap();
        Self {
            program,
            session,
            seen: Seen::new(),
        }
    }

    /// Calls a function such as `Monster.Spawn`.
    fn call<A: Arguments, R: Returned>(&mut self, name: &str, values: A) -> Result<R, CallError> {
        let (class, name) = name.split_once('.').unwrap();
        let function = self.program.function::<A, R>(class, name).unwrap();
        self.session.call(&function, values, &mut self.seen)
    }

    fn object<A: Arguments>(&mut self, name: &str, values: A) -> Option<Object> {
        self.call(name, values).unwrap()
    }
}

/// A struct belongs to its package and those after it, where one of the same
/// name can hide it. It can also hide a class of an earlier package.
#[test]
fn structs_are_seen_like_constants() {
    let first = "struct S { int a; } class C { int x; } class A { S it; }";
    let second = "struct S { int a, b; } struct C { S one; S two; }
        extend struct S { int c; }
        class B
        {
            A old; S it; C both; int last;
            static int Run()
            {
                B b = new(\"B\"); b.old = new(\"A\");
                b.old.it.a = 1; b.it.c = 20; b.both.one.c = 300; b.both.two.c = 4000; b.last = 50000;
                return b.old.it.a + b.it.c + b.both.one.c + b.both.two.c + b.last;
            }
        }";
    let program = load(&[("a.zs", first), ("b.zs", second)]).unwrap();
    let run = program.function::<(), i32>("B", "Run").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();
    assert_eq!(session.call(&run, (), &mut ()).unwrap(), 54321);

    let error = load(&[("a.zs", "class A { T it; }"), ("b.zs", "struct T {}")]).unwrap_err();
    assert_eq!(error.to_string(), "a.zs:1: unknown type `T`");
    // An extension in another package is ignored, like that of a class.
    let used = "extend struct S { int z; } class D { S it; int F() { return it.z; } }";
    let error = load(&[("a.zs", first), ("b.zs", used)]).unwrap_err();
    let message = "b.zs:1: the struct `S` has no member `z`";
    assert_eq!(error.to_string(), message);
}

/// There is nothing at the place of such a field, which is the end of the object.
#[test]
fn a_struct_without_fields_can_be_named() {
    let script = "struct Empty { static int Four() { return 4; } }
        class A
        {
            Empty it;
            static int Run() { A a = new(); a.it; return a.it.Four(); }
            static void Nothing() { A a; a.it; }
        }";
    let mut game = Game::new(script, &Natives::new());
    assert_eq!(game.call::<_, i32>("A.Run", ()).unwrap(), 4);
    // Naming it reads nothing. UZDoom 5.0.4 does the same.
    game.call::<_, ()>("A.Nothing", ()).unwrap();
}

/// Extensions and mixins stay within their package.
#[test]
fn parts_of_classes_belong_to_one_package() {
    let first = "class A { int x; } mixin class M { int y; } class B { mixin M; }";
    let extension = "extend class A { int z; missing G() { return w; } }";
    let ignored = load(&[("a.zs", first), ("b.zs", extension)]).unwrap();
    assert!(!ignored.listing().to_string().contains("A.G"));

    let used = "class C { static int F(A a) { return a.z; } }";
    let error = load(&[("a.zs", first), ("b.zs", extension), ("c.zs", used)]).unwrap_err();
    assert!(error.to_string().starts_with("c.zs:1: "), "{error}");
    let error = load(&[("a.zs", first), ("b.zs", "class D { mixin M; }")]).unwrap_err();
    assert_eq!(error.to_string(), "b.zs:1: unknown mixin `M`");
    // The same name can mean another one there, and constants see their package.
    let first = format!("{first} const One = 1;");
    let second = "mixin class M { const Two = One * 2; int F(int a = Two) { return a; } }
        const One = 4;
        class D { mixin M; static int Run() { D it = new(\"D\"); return it.F(); } }";
    let program = load(&[("a.zs", &first), ("b.zs", second)]).unwrap();
    let run = program.function::<(), i32>("D", "Run").unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();
    assert_eq!(session.call(&run, (), &mut ()).unwrap(), 8);
}

#[test]
fn objects_go_to_the_host_and_back() {
    let mut game = Game::new(MONSTERS, &Natives::new());
    let first = game.object("Monster.Spawn", (60,));
    let second = game.object("Monster.Spawn", (70,));

    assert!(first.is_some() && second.is_some() && first != second);
    assert_eq!(game.call("Monster.Left", (first,)), Ok(60));
    assert_eq!(game.call("Monster.Left", (second,)), Ok(70));
    assert_eq!(game.object("Monster.Nobody", ()), None);
    assert_eq!(game.call("Monster.Left", (None::<Object>,)), Ok(-1));

    // It is the same object, however it comes to the host.
    game.call::<_, ()>("Monster.Aim", (first, second)).unwrap();
    assert_eq!(game.object("Monster.Aimed", (first,)), second);
    assert_eq!(game.call("Monster.Both", (first,)), Ok((second, 60, first)));
    assert_eq!(
        game.call("Monster.Both", (second,)),
        Ok((None::<Object>, 70, second))
    );
}

/// As a variable does, and unlike a field.
#[test]
fn the_host_still_reaches_a_destroyed_object() {
    let mut game = Game::new(MONSTERS, &Natives::new());
    let (first, second) = (
        game.object("Monster.Spawn", (1,)),
        game.object("Monster.Spawn", (2,)),
    );
    game.call::<_, ()>("Monster.Aim", (first, second)).unwrap();
    game.call::<_, ()>("Monster.End", (second,)).unwrap();

    assert_eq!(game.object("Monster.Aimed", (first,)), None);
    assert_eq!(game.call("Monster.Left", (second,)), Ok(2));
}

#[test]
fn an_object_of_a_wrong_class_is_an_error() {
    let mut game = Game::new(MONSTERS, &Natives::new());
    let monster = game.object("Monster.Spawn", (5,));
    let imp = game.object("Imp.Make", ());
    let rock = game.object("Rock.Make", ());

    assert_eq!(game.call("Imp.IsImp", (imp,)), Ok(true));
    assert_eq!(game.call("Imp.IsImp", (None::<Object>,)), Ok(false));
    assert_eq!(game.call("Monster.Left", (imp,)), Ok(0));
    for (function, object) in [("Imp.IsImp", monster), ("Imp.IsImp", rock)] {
        let error = game.call::<_, bool>(function, (object,)).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::OtherClass);
        assert_eq!(
            error.to_string(),
            "the host passes an object of a wrong class"
        );
    }
    // Every argument counts.
    let error = game.call::<_, ()>("Monster.Aim", (monster, rock));
    assert_eq!(error.unwrap_err().kind(), CallErrorKind::OtherClass);
    assert_eq!(game.object("Monster.Aimed", (monster,)), None);
}

#[test]
fn an_object_of_another_session_is_an_error() {
    let mut first = Game::new(MONSTERS, &Natives::new());
    let mut second = Session::start(&first.program, &Natives::new(), Limits::default()).unwrap();
    let own = first.object("Monster.Spawn", (1,));
    let left = first
        .program
        .function::<(Option<Object>,), i32>("Monster", "Left");
    let spawn = first
        .program
        .function::<(i32,), Option<Object>>("Monster", "Spawn");
    let (left, spawn) = (left.unwrap(), spawn.unwrap());

    // It has one with the same number.
    let other = second.call(&spawn, (2,), &mut Seen::new()).unwrap();
    assert_ne!(own, other);
    let error = second.call(&left, (own,), &mut Seen::new()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherSession);
    assert_eq!(second.call(&left, (other,), &mut Seen::new()), Ok(2));
    assert_eq!(first.call("Monster.Left", (own,)), Ok(1));
}

#[test]
fn functions_with_other_types_are_refused() {
    let program = load(&[("test.zs", MONSTERS)]).unwrap();
    let error = program.function::<(i32,), i32>("Monster", "Left");
    assert_eq!(
        error.unwrap_err().to_string(),
        "`Monster.Left` is declared as `int (Monster)`, not `int (int)`"
    );
    let error = program.function::<(Option<Object>,), Option<Object>>("Monster", "Spawn");
    assert_eq!(
        error.unwrap_err().to_string(),
        "`Monster.Spawn` is declared as `Monster (int)`, not `Object (Object)`"
    );
    let error = program.function::<(Option<Object>,), ()>("Monster", "Aim");
    assert_eq!(
        error.unwrap_err().to_string(),
        "`Monster.Aim` is declared as `void (Monster, Monster)`, not `void (Object)`"
    );
}

const WORLD: &str = "\
class World
{
	native static void Show(Monster it, int a, Object other);
	native static Imp Best();
	native static int, Monster Two();
	static void ShowNew() { Show(Monster.Spawn(4), 3, null); }
	static bool Find() { return Best() is \"Imp\"; }
	static int Second() { int a; Monster b; [a, b] = Two(); return a * 10 + b.Health; }
}
";

#[test]
fn native_functions_take_and_give_objects() {
    let mut natives = Natives::new();
    natives
        .add(
            "World",
            "Show",
            |call: &mut Call<Seen>, it: Option<Object>, a: i32, other: Option<Object>| {
                assert_eq!((a, other), (3, None));
                call.host().push(it);
                Ok(())
            },
        )
        .add("World", "Best", |call: &mut Call<Seen>| {
            Ok(call.host().last().copied().flatten())
        })
        .add("World", "Two", |call: &mut Call<Seen>| {
            Ok((7, call.host().first().copied().flatten()))
        });
    let mut game = Game::new(&format!("{MONSTERS}{WORLD}"), &natives);

    game.call::<_, ()>("World.ShowNew", ()).unwrap();
    let shown = game.seen[0];
    assert_eq!(game.call("Monster.Left", (shown,)), Ok(4));
    assert_eq!(game.call("World.Second", ()), Ok(74));

    // It is a `Monster`, but the script expects an `Imp`.
    let error = game.call::<_, bool>("World.Find", ()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "test.zs:25: the host passes an object of a wrong class, in World.Find"
    );
    game.seen.push(None);
    assert_eq!(game.call("World.Find", ()), Ok(false));
    let imp = game.object("Imp.Make", ());
    game.seen.push(imp);
    assert_eq!(game.call("World.Find", ()), Ok(true));

    // An object of another session.
    let other = Game::new(MONSTERS, &Natives::new()).object("Imp.Make", ());
    game.seen.push(other);
    let error = game.call::<_, bool>("World.Find", ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherSession);
}

#[test]
fn native_functions_with_other_types_are_reported() {
    let script = "class T { native static T Give(T it); }";
    let program = load(&[("test.zs", script)]).unwrap();
    let mut natives = Natives::new();
    natives.add("T", "Give", |_: &mut Call<()>, _: i32| Ok(None::<Object>));
    let error = Session::start(&program, &natives, Limits::default()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "test.zs:1: `T.Give` is declared as `T (T)`, but the host offers `Object (int)`"
    );
}

const METHODS: &str = "\
class Shape abstract
{
	int Size;
	abstract int Area();
	virtual int Twice(int more) { return Area() * 2 + more; }
	int Plain() { return Size; }
	bool IsMissing() { return self == null; }
}
class Square : Shape
{
	static Square Make(int size) { Square it = new(); it.Size = size; return it; }
	override int Area() { return Size * Size; }
}
class Cube : Square
{
	static Cube Build(int size) { Cube it = new(); it.Size = size; return it; }
	override int Area() { return Super.Area() * 6; }
	override int Twice(int more) { return -more; }
}
";

#[test]
fn the_host_calls_methods_and_the_object_decides() {
    let mut game = Game::new(METHODS, &Natives::new());
    let square = game.object("Square.Make", (3,));
    let cube = game.object("Cube.Build", (2,));

    // The class before the dot has no body for it, or another one.
    for name in ["Shape.Area", "Square.Area"] {
        assert_eq!(game.call(name, (square,)), Ok(9));
        assert_eq!(game.call(name, (cube,)), Ok(24));
    }
    assert_eq!(game.call("Shape.Twice", (square, 1)), Ok(19));
    assert_eq!(game.call("Shape.Twice", (cube, 1)), Ok(-1));
    assert_eq!(game.call("Cube.Plain", (cube,)), Ok(2));

    let error = game.call::<_, i32>("Cube.Area", (square,)).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherClass);
}

/// As in a script: only what uses the object fails.
#[test]
fn the_host_calls_methods_of_null() {
    let mut game = Game::new(METHODS, &Natives::new());
    let none = None::<Object>;

    assert_eq!(game.call("Shape.IsMissing", (none,)), Ok(true));
    let error = game.call::<_, i32>("Shape.Area", (none,)).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::NullObject);
    assert!(error.trace().is_empty());
    let error = game.call::<_, i32>("Shape.Plain", (none,)).unwrap_err();
    assert_eq!(
        error.to_string(),
        "test.zs:6: a script uses an object or argument that is `null`, in Shape.Plain"
    );
}

const NATIVE_METHODS: &str = "\
class Actor
{
	native int Hurt(int amount);
	native virtual int Speed();
	virtual int Weight() { return 1; }
	static Actor Make(bool is_player) { return is_player ? Actor(new(\"Player\")) : new(\"Actor\"); }
	static int Attack(Actor it) { return it.Hurt(5); }
	static int Run(Actor it) { return it.Speed(); }
	static int Lift(Actor it) { return it.Weight(); }
}
class Player : Actor
{
	override int Speed() { return Super.Speed() + 1; }
	native override int Weight();
	int Bleed() { return Hurt(1); }
}
";

/// Natives that remember the object that they belong to.
fn of_actors() -> Natives<Seen> {
    let mut natives = Natives::new();
    natives
        .add(
            "Actor",
            "Hurt",
            |call: &mut Call<Seen>, it: Option<Object>, amount: i32| {
                call.host().push(it);
                Ok(amount * 10)
            },
        )
        .add(
            "Actor",
            "Speed",
            |call: &mut Call<Seen>, it: Option<Object>| {
                call.host().push(it);
                Ok(30)
            },
        )
        .add(
            "Player",
            "Weight",
            |_: &mut Call<Seen>, it: Option<Object>| {
                assert!(it.is_some());
                Ok(80)
            },
        );
    natives
}

#[test]
fn native_methods_get_their_object() {
    let mut game = Game::new(NATIVE_METHODS, &of_actors());
    let actor = game.object("Actor.Make", (false,));
    let player = game.object("Actor.Make", (true,));

    assert_eq!(game.call("Actor.Attack", (actor,)), Ok(50));
    assert_eq!(game.call("Player.Bleed", (player,)), Ok(10));
    assert_eq!(game.seen, [actor, player]);

    // Either of the two can belong to the host.
    for run in ["Actor.Run", "Actor.Speed"] {
        assert_eq!(game.call(run, (actor,)), Ok(30));
        assert_eq!(game.call(run, (player,)), Ok(31));
    }
    for lift in ["Actor.Lift", "Actor.Weight"] {
        assert_eq!(game.call(lift, (actor,)), Ok(1));
        assert_eq!(game.call(lift, (player,)), Ok(80));
    }
}

/// Seen in UZDoom 5.0.4.
#[test]
fn a_native_method_of_null_is_an_error() {
    let mut game = Game::new(NATIVE_METHODS, &of_actors());
    let error = game.call::<_, i32>("Actor.Attack", (None::<Object>,));
    assert_eq!(
        error.unwrap_err().to_string(),
        "test.zs:7: a script uses an object or argument that is `null`, in Actor.Attack"
    );
    assert!(game.seen.is_empty());

    // Only a virtual one can be found from the host.
    let error = game
        .program
        .function::<(Option<Object>, i32), i32>("Actor", "Hurt");
    assert_eq!(error.unwrap_err().kind(), FindErrorKind::Native);
}
