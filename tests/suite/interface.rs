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

#[test]
fn names_cannot_control_the_terminal() {
    let error = load(&[("\u{1b}[2J.zs", "")]).unwrap_err();

    assert!(!error.to_string().contains('\u{1b}'));
}

#[test]
fn results_can_be_sent_between_threads() {
    fn check<T: Send + Sync + 'static>() {}

    check::<Program>();
    check::<LoadError>();
    check::<ScriptError>();
}
