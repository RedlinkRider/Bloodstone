//! Arrays, where their errors, their memory and hostile scripts matter.

use bloodstone::{CallErrorKind, Limits, Natives, Program, Session};

use crate::interface::load;

fn start(program: &Program, memory: usize) -> Session<()> {
    let limits = Limits::default().with_memory(memory);
    Session::start(program, &Natives::new(), limits).unwrap()
}

/// What the function `Run` of a script gives for a number.
fn run(program: &Program, given: i32) -> Result<i32, (CallErrorKind, String)> {
    let function = program.function::<(i32,), i32>("T", "Run").unwrap();
    let result = start(program, 1 << 20).call(&function, (given,), &mut ());
    result.map_err(|it| (it.kind(), it.to_string()))
}

#[test]
fn an_index_outside_is_an_error() {
    let script = "class T {
	static int Run(int i)
	{
		Array<int> a; a.Push(7); a.Push(8);
		return a[i];
	}
}";
    let program = load(&[("a.zs", script)]).unwrap();
    assert_eq!(run(&program, 1), Ok(8));
    for index in [2, -1, i32::MAX, i32::MIN] {
        let (kind, message) = run(&program, index).unwrap_err();
        assert_eq!(kind, CallErrorKind::WrongIndex);
        let expected =
            format!("a.zs:5: the index {index} is outside of an array with 2 elements, in T.Run");
        assert_eq!(message, expected);
    }
}

#[test]
fn setting_changes_nothing_without_an_element() {
    // The element is found before the value is calculated, as in UZDoom.
    let script = "class T {
	int Steps;
	int Count() { return ++Steps; }
	static T Make() { return new(\"T\"); }
	static void Set(T it) { Array<int> a; a[0] = it.Count(); }
	static void Change(T it) { Array<int> a; a[0] += it.Count(); }
	static int Asked(T it) { return it.Steps; }
}";
    let program = load(&[("a.zs", script)]).unwrap();
    let mut session = start(&program, 1 << 20);
    let make = program.function("T", "Make").unwrap();
    let it: Option<bloodstone::Object> = session.call(&make, (), &mut ()).unwrap();
    for name in ["Set", "Change"] {
        let function = program
            .function::<(Option<bloodstone::Object>,), ()>("T", name)
            .unwrap();
        let error = session.call(&function, (it,), &mut ()).unwrap_err();
        assert_eq!(error.kind(), CallErrorKind::WrongIndex);
    }
    let asked = program.function::<_, i32>("T", "Asked").unwrap();
    assert_eq!(session.call(&asked, (it,), &mut ()), Ok(0));
}

#[test]
fn the_array_of_nothing_is_an_error() {
    let script = "struct Bag { Array<int> All; }
class T {
	Array<int> Own; Bag Held;
	static void Put(Bag it) { it.All.Push(1); }
	static int Run(int which)
	{
		T it;
		if (which == 0) return it.Own.Size();
		if (which == 1) return it.Held.All.Size();
		if (which == 2) it.Own[0] = 1;
		if (which == 3) it.Own.Push(1);
		Put(null);
		return 0;
	}
}";
    let program = load(&[("a.zs", script)]).unwrap();
    for which in 0..5 {
        let (kind, message) = run(&program, which).unwrap_err();
        assert_eq!(kind, CallErrorKind::NullObject, "{which}: {message}");
    }
}

#[test]
fn hostile_scripts_reach_a_limit() {
    let hostile = [
        "Array<int> a; while (true) a.Push(1);",
        "Array<int> a; while (true) { a.Push(1); a.Clear(); }",
        "while (true) { Array<int> a; a.Push(1); }",
        "return Run(Made(n));",
        "T last; while (true) { let it = new(\"T\"); it.Own.Push(1); it.Next = last; last = it; }",
        "Array<string> a; while (true) a.Push(\"a\" .. a.Size());",
    ];
    for body in hostile {
        let script = format!(
            "class T {{ Array<int> Own; T Next;
            static int Made(int n) {{ Array<int> a; a.Push(n); return a.Size(); }}
            static int Run(int n) {{ {body} return 0; }} }}"
        );
        let program = load(&[("a.zs", &script)]).unwrap();
        let (kind, _) = run(&program, 0).unwrap_err();
        let limits = [
            CallErrorKind::TooMuchMemory,
            CallErrorKind::TooManyInstructions,
            CallErrorKind::TooManyNestedCalls,
        ];
        assert!(limits.contains(&kind), "{kind:?}: {body}");
    }
}

/// Arrays count when a game asks whether it is time to look for unused objects, and go
/// away with the last of them.
#[test]
fn arrays_are_collected_with_their_objects() {
    let script = "class T {
	Array<T> Own; Array<string> Words;
	override void OnDestroy() { Words.Push(\"gone\"); }
	static void Make() {
		let it = new(\"T\"); it.Own.Push(new(\"T\")); it.Own.Push(it);
		for (int i = 0; i < 100; i++) { it.Own.Push(null); it.Words.Push(\"w\" .. i); }
	}
}";
    let program = load(&[("a.zs", script)]).unwrap();
    let make = program.function::<(), ()>("T", "Make").unwrap();
    // Without freeing them, this would be enough for about 20 calls.
    let mut session = start(&program, 128 * 1024);
    for _ in 0..1000 {
        session.call(&make, (), &mut ()).unwrap();
        session.collect(&mut ()).unwrap();
    }
}

#[test]
fn a_kept_object_keeps_what_its_arrays_hold() {
    let script = "struct Bag { int Count; Array<T> All; Array<string> Words; }
class T {
	int Id; Bag First; Bag Second;
	static T Make(int id) { let it = new(\"T\"); it.Id = id; return it; }
	static T Start() {
		let it = Make(1);
		it.First.All.Push(Make(2)); it.Second.All.Push(Make(3)); it.Second.All[0].First.All.Push(Make(4));
		it.Second.Words.Push(\"x\" .. 5);
		return it;
	}
	static void Waste() { for (int i = 0; i < 300; i++) { let it = Make(9); it.First.All.Push(it); it.First.Words.Push(\"y\" .. i); } }
	static int Sum(T it) {
		return it.First.All[0].Id * 100 + it.Second.All[0].Id * 10 + it.Second.All[0].First.All[0].Id
			+ (it.Second.Words[0] == \"x5\") * 1000;
	}
}";
    let program = load(&[("a.zs", script)]).unwrap();
    let mut session = start(&program, 1 << 20);
    let function = |name| program.function::<(), ()>("T", name).unwrap();
    let begin = program.function("T", "Start").unwrap();
    let it: Option<bloodstone::Object> = session.call(&begin, (), &mut ()).unwrap();
    session.keep(it).unwrap();
    for _ in 0..20 {
        session.call(&function("Waste"), (), &mut ()).unwrap();
        session.collect(&mut ()).unwrap();
    }
    let sum = program.function::<_, i32>("T", "Sum").unwrap();
    assert_eq!(session.call(&sum, (it,), &mut ()), Ok(1234));
}

#[test]
fn a_struct_with_many_empty_structs_and_an_array() {
    let next = |it| format!("struct S{} {{ S{it} A, B; }}\n", it + 1);
    let more: String = (0..60).map(next).collect();
    let script = format!(
        "struct S0 {{}}\n{more}struct Bag {{ S60 Nothing; Array<int> All; }}
        class T {{ static int Run(int n) {{ Bag bag; bag.All.Push(n); return bag.All[0]; }} }}"
    );
    assert_eq!(run(&load(&[("a.zs", &script)]).unwrap(), 5), Ok(5));
}

#[test]
fn too_many_types_of_arrays() {
    let class = |it| format!("class C{it} {{ static void F() {{ Array<C{it}> a; }} }}\n");
    let classes = |count| (0..count).map(class).collect::<String>();
    load(&[("a.zs", &classes(1 << 16))]).unwrap();
    let error = load(&[("a.zs", &classes((1 << 16) + 1))]).unwrap_err();
    let message = "a.zs:65537: the scripts have too many different types of arrays";
    assert!(error.to_string().starts_with(message), "{error}");
}
