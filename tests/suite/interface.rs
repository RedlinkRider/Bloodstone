//! What only a host can observe.

use bloodstone::{LoadError, Package, Program, ScriptError};

fn load(packages: &[(&str, &str)]) -> Result<Program, LoadError> {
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
fn a_script_without_mistakes_is_refused_as_unsupported() {
    let error = load(&[("rules.zs", include_str!("../../samples/rules.zs"))]).unwrap_err();

    assert_eq!(
        error.to_string(),
        "rules.zs:1: running scripts is not supported yet"
    );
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
        load(&[("deep.zs", &text)]).unwrap_err().to_string()
    };

    for open in ["(", "F("] {
        let accepted = load_nested(open, 256);
        assert_eq!(accepted, "deep.zs:1: running scripts is not supported yet");
        let refused = load_nested(open, 257);
        assert_eq!(refused, "deep.zs:1: this expression is nested too deeply");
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
fn names_and_scripts_cannot_control_the_terminal() {
    let error = load(&[("\u{1b}[2J.zs", "\u{1b}[31m")]).unwrap_err();

    assert!(!error.to_string().contains('\u{1b}'));
}

#[test]
fn results_can_be_sent_between_threads() {
    fn check<T: Send + Sync + 'static>() {}

    check::<Program>();
    check::<LoadError>();
    check::<ScriptError>();
}
