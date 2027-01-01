use super::*;
use crate::types::Type;

fn read(written: &str) -> Vec<u8> {
    let mut text = Vec::new();
    unescaped(written.as_bytes(), &mut text);
    text
}

#[test]
fn escape_sequences_stand_for_bytes() {
    for (written, expected) in [
        ("", &b""[..]),
        ("plain é", "plain é".as_bytes()),
        (r"\a\b\c\t\n\v\f\r", &[7, 8, 28, 9, 10, 11, 12, 13]),
        (r#"\"\\\'\?"#, br#""\'?"#),
        (r"\q\u2026", b"qu2026"),
        ("one \\\ntwo", b"one two"),
        (r"\x41\X4a\x4g\x\xfff", b"AJ\x04g\x00\xfff"),
        (r"\1012\0\78\377\777", b"A2\x00\x078\xff\xff"),
        // Only a faulty script could end like this.
        (r"end\", b"end"),
        (r"end\x", b"end\x00"),
    ] {
        assert_eq!(read(written), expected, "{written}");
    }
}

#[test]
fn characters_are_utf_8_or_single_bytes() {
    for (text, expected) in [
        (&b""[..], None),
        (b"A", Some((0x41, 1))),
        (b"AB", Some((0x41, 1))),
        (b"\0", Some((0, 1))),
        ("é".as_bytes(), Some((0xE9, 2))),
        ("€ and more".as_bytes(), Some((0x20AC, 3))),
        ("😀".as_bytes(), Some((0x1F600, 4))),
        (b"\x80", Some((0x20AC, 1))),
        (b"\x85", Some((0x2026, 1))),
        (b"\x9F", Some((0x178, 1))),
        (b"\xA9", Some((0xA9, 1))),
        // These are cut off, too long for their character, or half of one.
        (b"\xC3", Some((0xC3, 1))),
        (b"\xE2\x82", Some((0xE2, 1))),
        (b"\xC1\x81", Some((0xC1, 1))),
        (b"\xED\xA0\x80", Some((0xED, 1))),
        (b"\xFF\x80\x80\x80", Some((0xFF, 1))),
    ] {
        assert_eq!(first_character(text), expected, "{text:?}");
    }
}

#[test]
fn only_a_text_with_one_character_is_a_character() {
    assert_eq!(only_character("é".as_bytes()), Some(0xE9));
    assert_eq!(only_character(b""), None);
    assert_eq!(only_character(b"ab"), None);
}

#[test]
fn texts_are_compared_by_their_bytes() {
    use TextRelation::{Equal, Greater, GreaterEqual, Less, LessEqual, Like, NotEqual};
    let smaller = &[NotEqual, Less, LessEqual][..];
    for (left, right, holding) in [
        ("a", "a", &[Equal, Like, LessEqual, GreaterEqual][..]),
        ("A", "a", &[NotEqual, Like, Less, LessEqual]),
        ("a", "b", smaller),
        ("Z", "a", smaller),
        ("", "a", smaller),
        ("ab", "b", smaller),
        ("z", "é", smaller),
        ("É", "é", smaller),
        ("b", "a", &[NotEqual, Greater, GreaterEqual]),
    ] {
        for relation in [
            Equal,
            NotEqual,
            Like,
            Less,
            LessEqual,
            Greater,
            GreaterEqual,
        ] {
            let holds = relation.holds(left.as_bytes(), right.as_bytes());
            assert_eq!(
                holds,
                holding.contains(&relation),
                "{left} {relation:?} {right}"
            );
        }
    }
}

#[test]
fn characters_are_counted() {
    for (text, count) in [
        (&b""[..], 0),
        (b"abc", 3),
        ("a\u{e9}\u{20ac}\u{1f600}".as_bytes(), 4),
        (b"\xe9\xe9", 2),
        (b"\xe2\x82", 2),
    ] {
        assert_eq!(count_characters(text), count, "{text:?}");
    }
}

#[test]
fn a_part_stays_inside_the_text() {
    assert_eq!(part(b"abc", 1, 1), b"b");
    assert_eq!(part(b"abc", 1, usize::MAX), b"bc");
    assert_eq!(part(b"abc", 3, 1), b"");
    assert_eq!(part(b"abc", usize::MAX, usize::MAX), b"");
}

#[test]
fn the_first_bytes_that_differ_count() {
    assert_eq!(difference(b"abc", b"abc", u8::clone), 0);
    assert_eq!(difference(b"axz", b"aza", u8::clone), -2);
    assert_eq!(difference(b"ab", b"a", u8::clone), 98);
    assert_eq!(difference(b"", b"\xff", u8::clone), -255);
    assert_eq!(difference(b"AB", b"ac", u8::to_ascii_lowercase), -1);
}

#[test]
fn functions_are_found_by_their_names() {
    let found = TextFunction::find("codepointCOUNT");
    assert_eq!(found, Some(TextFunction::CodePointCount));
    assert_eq!(TextFunction::find("Len"), None);
    assert_eq!(TextFunction::Mid.name(), "Mid");
    assert_eq!(TextFunction::Mid.result(), Some(Type::String));
    assert_eq!(TextFunction::Replace.result(), None);
    assert_eq!(TextFunction::Mid.width(), 3);
}

#[test]
fn characters_are_encoded() {
    for character in ['a', '\u{80}', '\u{ffff}', '\u{1f600}', '\u{10ffff}'] {
        let expected = character.to_string().into_bytes();
        assert_eq!(encoded(u32::from(character).cast_signed()), expected);
    }
    // All seen in UZDoom 5.0.4.
    assert_eq!(encoded(0xD800), [237, 160, 128]);
    assert_eq!(encoded(0xDFFF), [237, 191, 191]);
    for none in [0, -1, 0x11_0000] {
        assert_eq!(encoded(none), []);
    }
}

#[test]
fn the_last_character_is_left_out() {
    for (text, expected) in [
        (&b"abc"[..], &b"ab"[..]),
        (b"a", b""),
        (b"", b""),
        (b"a\xc3\xa9", b"a"),
        (b"a\xe9", b"a"),
        (b"a\x80\x80", b""),
        (b"\x80\x80", b""),
    ] {
        assert_eq!(without_last(text), expected, "{text:?}");
    }
}

#[test]
fn ends_are_stripped() {
    let strip = |text, junk, left, right| stripped(text, junk, left, right);
    assert_eq!(strip(b" \ta b\n ", b"", true, true), b"a b");
    assert_eq!(strip(b" \ta b\n ", b"", true, false), b"a b\n ");
    assert_eq!(strip(b" \ta b\n ", b"", false, true), b" \ta b");
    assert_eq!(strip(b"xyaxy", b"yx", true, true), b"a");
    assert_eq!(strip(b" a ", b"x", true, true), b" a ");
    assert_eq!(strip(b"   ", b"", true, true), b"");
    assert_eq!(strip(b"   ", b"", true, false), b"");
    assert_eq!(strip(b"   ", b"", false, true), b" ");
    assert_eq!(strip(b"", b"", false, true), b"");
}
