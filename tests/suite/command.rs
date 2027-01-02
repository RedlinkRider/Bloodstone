//! Calling functions with words.

use bloodstone::{CallErrorKind, FindErrorKind, Limits, Natives, Program, Session};

use crate::interface::load;

const SCRIPT: &str = "class C {
    native static int Host();
    static int Add(int a, int b) { return a + b; }
    static uint Big(uint a) { return a; }
    static double Half(double a) { return a / 2; }
    static bool Not(bool a) { return !a; }
    static string Greet(string who, name kind) { return \"Hello, \" .. who .. kind; }
    static name Kind(string a) { return a; }
    static int Length(string a) { return a.Length(); }
    static bool IsNone(name a) { return !a; }
    static void Nothing() {}
    static int, string, Vector2 Several(int a) { return a, \"b\", (1, 2.5); }
    static Vector3, Vector4, Quat Numbers() {
        return (1, 2, 3), (1, 2, 3, 4), Quat.AxisAngle((0, 0, 1), 180);
    }
    static string Hostile() { return \"a\\x1b[2J\\nb\\tc\"; }
    static int Endless() { while (true) {} return 0; }
    int Method() { return 1; }
    static void Object(C a) {}
    static C Made() { return null; }
    static void Changes(out int a) {}
    static void Place(Vector2 a) {}
}";

fn session(limits: Limits) -> (Program, Session<()>) {
    let program = load(&[("c.zs", SCRIPT)]).unwrap();
    let mut natives = Natives::new();
    natives.add("C", "Host", |_: &mut bloodstone::Call<()>| Ok(1));
    let session = Session::start(&program, &natives, limits).unwrap();
    (program, session)
}

/// What a command with its words, all separated by spaces, shows.
fn shown(line: &str) -> Result<Option<String>, (CallErrorKind, String)> {
    let (program, mut session) = session(Limits::default().with_memory(100_000));
    let words: Vec<_> = line.split(' ').collect();
    let command = program.command("c", words[0]).unwrap();
    let result = session.run_command(&command, &words[1..], &mut ());
    result.map_err(|error| (error.kind(), error.to_string()))
}

#[test]
fn each_word_becomes_the_type_of_its_parameter() {
    for (line, expected) in [
        ("Add 2 -3", "-1"),
        ("add 2147483647 0", "2147483647"),
        ("Big 4294967295", "4294967295"),
        ("Half 5", "2.5"),
        ("Half -1e3", "-500"),
        ("Not true", "false"),
        ("Not 0", "true"),
        ("Greet Ann Imp", "Hello, AnnImp"),
        ("Greet 12 None", "Hello, 12None"),
        ("Kind Kumquat", "Kumquat"),
        ("Several 7", "7, b, (1, 2.5)"),
        ("Hostile", "a\\u{1b}[2J\nb\\tc"),
    ] {
        assert_eq!(shown(line), Ok(Some(expected.to_owned())), "{line}");
    }
    assert_eq!(shown("Nothing"), Ok(None));
    let numbers = shown("Numbers").unwrap().unwrap();
    assert!(
        numbers.starts_with("(1, 2, 3), (1, 2, 3, 4), (0, 0, 1, "),
        "{numbers}"
    );
}

#[test]
fn wrong_words_are_explained() {
    for (line, expected) in [
        ("Add 2", "`C.Add` takes 2 arguments, found 1"),
        ("Half 1 2", "`C.Half` takes 1 argument, found 2"),
        ("Add 2 x", "`C.Add` needs an `int`, but `x` is none"),
        (
            "Add 2147483648 0",
            "`C.Add` needs an `int`, but `2147483648` is none",
        ),
        ("Big -1", "`C.Big` needs a `uint`, but `-1` is none"),
        ("Half nan", "`C.Half` needs a `double`, but `nan` is none"),
        (
            "Half 1e999",
            "`C.Half` needs a `double`, but `1e999` is none",
        ),
        ("Not yes", "`C.Not` needs a `bool`, but `yes` is none"),
    ] {
        let expected = (CallErrorKind::WrongWords, expected.to_owned());
        assert_eq!(shown(line), Err(expected), "{line}");
    }
}

#[test]
fn a_command_keeps_the_limits() {
    for name in ["Length", "IsNone"] {
        let long = format!("{name} {}", "x".repeat(100_000));
        assert_eq!(shown(&long).unwrap_err().0, CallErrorKind::TooMuchMemory);
    }
    assert_eq!(
        shown("Endless").unwrap_err().0,
        CallErrorKind::TooManyInstructions
    );

    let (program, _) = session(Limits::default());
    let (_, mut other) = session(Limits::default());
    let command = program.command("C", "Nothing").unwrap();
    let error = other.run_command(&command, &[], &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::OtherProgram);
}

#[test]
fn only_static_functions_without_objects_are_commands() {
    let (program, _) = session(Limits::default());
    for (name, expected) in [
        ("Host", FindErrorKind::Native),
        ("Method", FindErrorKind::OtherTypes),
        ("Object", FindErrorKind::OtherTypes),
        ("Made", FindErrorKind::OtherTypes),
        ("Changes", FindErrorKind::OtherTypes),
        ("Place", FindErrorKind::OtherTypes),
        ("Missing", FindErrorKind::UnknownFunction),
    ] {
        assert_eq!(
            program.command("C", name).unwrap_err().kind(),
            expected,
            "{name}"
        );
    }
    let error = program.command("C", "Object").unwrap_err().to_string();
    let expected = "`C.Object` is declared as `void (C)`, but only a `static` function \
                    with numbers, texts and names can be called with words";
    assert_eq!(error, expected);

    let commands: Vec<_> = program.commands().map(|it| it.name().to_owned()).collect();
    let expected = [
        "Add", "Big", "Half", "Not", "Greet", "Kind", "Length", "IsNone", "Nothing", "Several",
        "Numbers", "Hostile", "Endless",
    ];
    assert_eq!(commands, expected);
}
