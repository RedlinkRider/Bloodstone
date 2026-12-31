//! What only a host can observe.

use bloodstone::{
    CallError, FindError, FunctionHandle, LinkError, LoadError, Natives, Package, Program,
    ScriptError, Session,
};

pub(crate) fn load(packages: &[(&str, &str)]) -> Result<Program, LoadError> {
    let packages: Vec<_> = packages
        .iter()
        .map(|(name, text)| Package::new(name, text))
        .collect();
    Program::load(&packages)
}

#[test]
fn errors_of_all_packages_come_in_their_order() {
    let error = load(&[("b.zs", "$"), ("a.zs", "\n\n$ $")]).unwrap_err();

    let places: Vec<_> = error
        .errors()
        .iter()
        .map(|it| (it.file(), it.line()))
        .collect();
    assert_eq!(places, [("b.zs", 1), ("a.zs", 3), ("a.zs", 3)]);
    assert_eq!(error.errors()[0].message(), "unexpected character `$`");
}

#[test]
fn a_huge_script_is_refused_with_its_name() {
    let text = " ".repeat(16 * 1024 * 1024 + 1);

    let error = load(&[("small.zs", ""), ("huge.zs", &text)]).unwrap_err();

    assert_eq!(error.to_string(), "huge.zs:1: the script is too large");
}

// UZDoom 5.0.4 reads 3,000 levels. Tests run with a stack of 2 MiB.
#[test]
fn nesting_has_a_limit() {
    let load_nested = |open: &str, levels| {
        let (open, close) = (open.repeat(levels), ")".repeat(levels));
        let text = format!("class A {{ static int F(int a) {{ return {open}1{close}; }} }}");
        load(&[("deep.zs", &text)]).map_err(|error| error.to_string())
    };

    for open in ["(", "F("] {
        assert!(load_nested(open, 256).is_ok());
        let refused = load_nested(open, 257).unwrap_err();
        assert_eq!(refused, "deep.zs:1: this expression is nested too deeply");
    }
    let refused = load_nested("(1, ", 257).unwrap_err();
    assert_eq!(refused, "deep.zs:1: this expression is nested too deeply");
}

#[test]
fn nested_statements_have_a_limit() {
    let load_nested = |open: &str, levels| {
        let text = format!(
            "class A {{ static void F(int a) {{ {} ; {} }} }}",
            open.repeat(levels),
            "}".repeat(if open.ends_with('{') { levels } else { 0 })
        );
        load(&[("deep.zs", &text)]).map_err(|error| error.to_string())
    };

    // A `for` counts twice.
    for (open, levels) in [
        ("{", 128),
        ("if (a) {", 128),
        ("while (a) ", 128),
        ("for (;;) ", 64),
        ("for (int i;;) {", 64),
    ] {
        assert!(load_nested(open, levels).is_ok(), "{open}");
        let refused = load_nested(open, levels + 1).unwrap_err();
        assert!(refused.ends_with("is nested too deeply"), "{refused}");
    }
}

#[test]
fn the_first_errors_are_kept() {
    let names: String = (0..150).map(|index| format!(" + x{index}")).collect();
    let text = format!("class A {{ static int F() {{ return 1{names}; }} }}");

    let error = load(&[("many.zs", &text)]).unwrap_err();

    assert_eq!(error.errors().len(), 100);
    assert_eq!(error.errors()[99].message(), "unknown name `x99`");
    assert_eq!(error.left_out(), 50);
}

#[test]
fn an_error_covers_the_whole_part_at_fault() {
    for (body, expected) in [
        ("return F(1, F(2)) - 1;", "F(1, F(2))"),
        ("return 1 + (F(1) - V());", "V()"),
        ("return T . F( 1 , 2 ) ;", "T . F( 1 , 2 )"),
        ("V(); return 1 + missing;", "missing"),
        ("return V;", "V"),
        ("return;", "return"),
    ] {
        let script =
            format!("class T {{ static void V() {{}}\nstatic int F(int a) {{ {body} }} }}");
        let error = load(&[("test.zs", &script)]).unwrap_err();
        let marked: Vec<_> = error
            .errors()
            .iter()
            .map(|it| &script[it.range()])
            .collect();
        assert_eq!(marked, [expected]);
    }
    let script = "class T { static void V(int a) { return a - 1; } }";
    let error = load(&[("test.zs", script)]).unwrap_err();
    assert_eq!(&script[error.errors()[0].range()], "a - 1");
}

#[test]
fn names_and_scripts_cannot_control_the_terminal() {
    let error = load(&[("\u{1b}[2J.zs", "\u{1b}[31m")]).unwrap_err();

    assert!(!error.to_string().contains('\u{1b}'));
}

#[test]
fn results_can_be_sent_between_threads() {
    // Whatever the host's own data is, since it is only lent.
    fn check<T: Send + Sync + 'static>() {}

    check::<Program>();
    check::<Session<std::rc::Rc<()>>>();
    check::<Natives<std::rc::Rc<()>>>();
    check::<LinkError>();
    check::<FunctionHandle<(i32,), ()>>();
    check::<FindError>();
    check::<CallError>();
    check::<LoadError>();
    check::<ScriptError>();
}
