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
fn hostile_scripts_reach_a_limit() {
    let hostile = [
        "Array<int> a; while (true) a.Push(1);",
        "Array<int> a; while (true) { a.Push(1); a.Clear(); }",
        "while (true) { Array<int> a; a.Push(1); }",
        "return Run(Made(n));",
        "Array<string> a; while (true) a.Push(\"a\" .. a.Size());",
    ];
    for body in hostile {
        let script = format!(
            "class T {{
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

#[test]
fn too_many_types_of_arrays() {
    let class = |it| format!("class C{it} {{ static void F() {{ Array<C{it}> a; }} }}\n");
    let classes = |count| (0..count).map(class).collect::<String>();
    load(&[("a.zs", &classes(1 << 16))]).unwrap();
    let error = load(&[("a.zs", &classes((1 << 16) + 1))]).unwrap_err();
    let message = "a.zs:65537: the scripts have too many different types of arrays";
    assert!(error.to_string().starts_with(message), "{error}");
}
