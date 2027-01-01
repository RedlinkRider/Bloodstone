use super::*;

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
