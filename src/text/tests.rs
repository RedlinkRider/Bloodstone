use super::*;

fn read(written: &str) -> Vec<u8> {
    let mut text = Vec::new();
    unescaped(written, &mut text);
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
        (r"end\", br"end\"),
        (r"end\x", b"end\x00"),
    ] {
        assert_eq!(read(written), expected, "{written}");
    }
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
