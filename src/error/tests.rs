use super::{Errors, MAX_ERRORS};
use crate::source::{Sources, Span};

#[test]
fn errors_are_sorted_limited_and_counted() {
    let mut sources = Sources::default();
    let whole = sources.add("bad\u{1b}.zs", "a\nb").unwrap();
    let mut errors = Errors::default();
    let second_line = Span {
        start: whole.end,
        end: whole.end,
    };
    errors.report(second_line, "second");
    for _ in 0..MAX_ERRORS + 1 {
        errors.report(whole, "first");
    }

    let error = errors.finish(&sources).unwrap_err();

    assert_eq!(error.errors().len(), MAX_ERRORS);
    assert_eq!(error.left_out(), 2);
    let shown = error.to_string();
    assert!(shown.starts_with("bad\\u{1b}.zs:1: first\n"));
    assert!(shown.ends_with("\nbad\\u{1b}.zs:2: second\nand 2 more"));
}

#[test]
fn nothing_reported_is_no_failure() {
    assert!(Errors::default().finish(&Sources::default()).is_ok());
}
