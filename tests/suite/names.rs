//! Names that scripts make while running.

use bloodstone::{CallErrorKind, Limits, Natives, Object, Program, Session};

use crate::interface::load;

const MAKER: &str = "class Maker {
    static int Same(int rounds) {
        string first = \"first\" .. rounds; int found;
        for (int i = 0; i < rounds; i++) {
            name made = first .. i % 10;
            string back = made;
            if (back == first .. i % 10 && made == back) found++;
        }
        return found;
    }
    static int Other(int rounds) {
        name made;
        for (int i = 0; i < rounds; i++) made = \"made\" .. i;
        return made == \"MADE\" .. rounds - 1;
    }
    static int Large(int length) {
        string text = \"0123456789abcdef\";
        while (text.Length() < length) text = text .. text;
        name made = text;
        return made == text;
    }
    static int Compared(int rounds) {
        string text = \"0123456789abcdef\";
        while (text.Length() < 65536) text = text .. text;
        name made = text;
        while (rounds-- > 0) if (made != text) return 0;
        return 1;
    }
}";

fn run(
    program: &Program,
    session: &mut Session<()>,
    function: &str,
    number: i32,
) -> Result<i32, CallErrorKind> {
    let function = program.function::<(i32,), i32>("Maker", function).unwrap();
    let result = session.call(&function, (number,), &mut ());
    result.map_err(|it| it.kind())
}

fn maker(limits: Limits) -> (Program, Session<()>) {
    let program = load(&[("maker.zs", MAKER)]).unwrap();
    let session = Session::start(&program, &Natives::new(), limits).unwrap();
    (program, session)
}

#[test]
fn a_name_that_is_made_again_takes_no_memory() {
    let (program, mut session) = maker(Limits::default().with_memory(1 << 20));
    let found = run(&program, &mut session, "Same", 50_000);
    assert_eq!(found, Ok(50_000));
}

#[test]
fn too_many_names_are_an_error() {
    let (program, mut session) = maker(Limits::default().with_memory(1 << 20));
    assert_eq!(run(&program, &mut session, "Other", 1_000), Ok(1));
    let error = CallErrorKind::TooMuchMemory;
    assert_eq!(run(&program, &mut session, "Other", 1 << 20), Err(error));
    // They are kept, but those that exist can still be used.
    assert_eq!(run(&program, &mut session, "Other", 1 << 20), Err(error));
}

#[test]
fn a_long_name_takes_memory_and_work() {
    let (program, mut session) = maker(Limits::default().with_memory(1 << 20));
    assert_eq!(run(&program, &mut session, "Large", 1 << 16), Ok(1));
    let error = CallErrorKind::TooMuchMemory;
    assert_eq!(run(&program, &mut session, "Large", 1 << 19), Err(error));

    let (program, mut session) = maker(Limits::default().with_instructions(100_000));
    assert_eq!(run(&program, &mut session, "Compared", 5), Ok(1));
    let error = CallErrorKind::TooManyInstructions;
    assert_eq!(run(&program, &mut session, "Compared", 1_000), Err(error));
}

#[test]
fn null_has_no_class_to_name() {
    let script = "class T {
        static int F(T it) {
            return it.GetClassName() == 'T';
        }
        static int Made() { return F(new('T')); }
    }";
    let program = load(&[("text.zs", script)]).unwrap();
    let mut session = Session::start(&program, &Natives::new(), Limits::default()).unwrap();
    let made = program.function::<(), i32>("T", "Made").unwrap();
    assert_eq!(session.call(&made, (), &mut ()), Ok(1));

    let named = program.function::<(Option<Object>,), i32>("T", "F");
    let error = session.call(&named.unwrap(), (None,), &mut ()).unwrap_err();
    assert_eq!(error.kind(), CallErrorKind::NullObject);
    assert!(error.to_string().contains("text.zs:3"), "{error}");
}
