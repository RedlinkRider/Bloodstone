use super::{MAX_SCRIPT_BYTES, Sources, Span};

fn at(start: u32) -> Span {
    Span { start, end: start }
}

#[test]
fn a_position_names_its_file_and_line() {
    let mut sources = Sources::default();
    let first = sources.add("first.zs", "a\nb\n").unwrap();
    let second = sources.add("second.zs", "").unwrap();
    let third = sources.add("third.zs", "\n\nc").unwrap();

    assert_eq!(sources.locate(at(first.start)), ("first.zs", 1));
    assert_eq!(sources.locate(at(first.start + 1)), ("first.zs", 1));
    assert_eq!(sources.locate(at(first.start + 2)), ("first.zs", 2));
    assert_eq!(sources.locate(at(first.end)), ("first.zs", 3));
    assert_eq!(sources.locate(second), ("second.zs", 1));
    assert_eq!(sources.locate(third), ("third.zs", 1));
    assert_eq!(sources.locate(at(third.end)), ("third.zs", 3));
}

#[test]
fn a_script_above_the_limit_is_refused() {
    let text = " ".repeat(MAX_SCRIPT_BYTES + 1);

    assert!(Sources::default().add("large.zs", &text).is_err());
    assert!(Sources::default().add("fits.zs", &text[1..]).is_ok());
}
