use super::Tokenizer;
use crate::error::Errors;
use crate::parse::token::{Keyword, Sign, TokenKind, Version};
use crate::source::Sources;

/// The kinds of all tokens in `text`, and the messages reported.
fn read(text: &str) -> (Vec<TokenKind<'_>>, Vec<String>) {
    let mut sources = Sources::default();
    let whole = sources.add("test.zs", text).unwrap();
    let mut errors = Errors::default();
    let kinds = Tokenizer::new(text, whole.start, &mut errors)
        .map(|token| token.kind)
        .collect();
    let messages = errors.finish(&sources).err().map_or(Vec::new(), |error| {
        let messages = error.errors().iter().map(|it| it.message().to_owned());
        messages.collect()
    });
    (kinds, messages)
}

/// The kinds of all tokens in `text`, which has no errors.
fn kinds(text: &str) -> Vec<TokenKind<'_>> {
    let (kinds, messages) = read(text);
    assert_eq!(messages, [""; 0], "{text}");
    kinds
}

#[test]
fn a_function_becomes_words_and_signs() {
    use TokenKind::{Identifier, Keyword as Word, Sign as Mark};

    assert_eq!(
        kinds("static int Add(int a)\n{\treturn a+1; }"),
        [
            Word(Keyword::Static),
            Identifier("int"),
            Identifier("Add"),
            Mark(Sign::LeftRound),
            Identifier("int"),
            Identifier("a"),
            Mark(Sign::RightRound),
            Mark(Sign::LeftCurly),
            Word(Keyword::Return),
            Identifier("a"),
            Mark(Sign::Plus),
            TokenKind::Integer {
                value: 1,
                unsigned: false
            },
            Mark(Sign::Semicolon),
            Mark(Sign::RightCurly),
        ]
    );
}

#[test]
fn spans_cover_the_text_of_each_token() {
    let text = "ab /* c */ 0x1Fu\n>>= d";
    let mut errors = Errors::default();
    let spans = Tokenizer::new(text, 100, &mut errors).map(|token| token.span);

    let texts: Vec<_> = spans
        .map(|it| &text[it.start as usize - 100..it.end as usize - 100])
        .collect();

    assert_eq!(texts, ["ab", "0x1Fu", ">>=", "d"]);
}

// Expected values printed by UZDoom 5.0.4, except those with a suffix or two
// signs, which come from reading its source at b3a66d026a.
#[test]
fn integers_have_the_values_of_uzdoom() {
    for (text, value, unsigned) in [
        ("0", 0, false),
        ("2147483647", i32::MAX, false),
        ("2147483648", i32::MIN, false),
        ("4294967301", 5, false),
        ("99999999999999999999", -1, false),
        ("010", 8, false),
        ("09", 0, false),
        ("0x1F", 31, false),
        ("0XffffFFFF", -1, false),
        ("7u", 7, true),
        ("7LU", 7, true),
        ("7l", 7, false),
    ] {
        let expected = TokenKind::Integer { value, unsigned };
        assert_eq!(kinds(text), [expected], "{text}");
    }
}

#[test]
fn a_prefix_without_digits_is_a_zero_and_a_word() {
    assert_eq!(kinds("0x").len(), 2);
    assert_eq!(kinds("1e").len(), 2);
    assert_eq!(kinds("1ulu").len(), 2);
}

#[test]
fn the_longest_sign_wins() {
    use Sign::{Greater, LessEqualGreater, LessGreaterEqual, UnsignedShiftRightAssign};

    let expected = [
        UnsignedShiftRightAssign,
        LessGreaterEqual,
        LessEqualGreater,
        Greater,
    ];
    assert_eq!(kinds(">>>=<>=<=>>"), expected.map(TokenKind::Sign));
}

#[test]
fn keywords_ignore_case_and_follow_the_version() {
    assert_eq!(kinds("rEtUrN"), [TokenKind::Keyword(Keyword::Return)]);
    // UZDoom 5.0.4 accepts `int` as the name of a parameter in any script, but `ui`
    // only in one without version.
    assert_eq!(
        kinds("ui int"),
        [
            TokenKind::Keyword(Keyword::UI),
            TokenKind::Identifier("int")
        ]
    );
    assert_eq!(Keyword::find("ui", Version::UNNAMED), None);
}

#[test]
fn comments_and_regions_are_skipped() {
    let text = "// a\n#region b\n#endregion\n/* c\n* / */ d /**/ e // f";

    assert_eq!(
        kinds(text),
        [TokenKind::Identifier("d"), TokenKind::Identifier("e")]
    );
    assert_eq!(kinds("a /* never closed").len(), 1);
    assert_eq!(kinds("/*/ still open").len(), 0);
}

#[test]
fn fractional_numbers_are_read() {
    for (text, expected) in [
        ("1.5", 1.5),
        ("1.", 1.0),
        (".5f", 0.5),
        ("1e5", 100_000.0),
        ("1.5E-3F", 0.0015),
        ("1E+2", 100.0),
        ("09.5", 9.5),
        ("0.1234567890123456789", 0.123_456_789_012_345_68),
        ("1e-400", 0.0),
        ("1e400", f64::INFINITY),
    ] {
        assert_eq!(kinds(text), [TokenKind::Double(expected)], "{text}");
    }
    let [first, second] = [1.0, 0.5].map(TokenKind::Double);
    assert_eq!(kinds("1..5"), [first, second]);
    assert_eq!(kinds("1.5.5"), [TokenKind::Double(1.5), second]);
    let name = TokenKind::Identifier("e");
    assert_eq!(kinds("1.5e")[1..], [name]);
}

#[test]
fn text_is_kept_without_its_quotes() {
    let text = TokenKind::Text;
    assert_eq!(kinds("\"a\""), [text("a")]);
    assert_eq!(kinds("\"\""), [text("")]);
    assert_eq!(
        kinds(r#""a\"b\\" c" 'a b'"#),
        [text(r#"a\"b\\" c"#), TokenKind::QuotedName("a b")]
    );
}

#[test]
fn an_included_file_is_reported_once() {
    let (kinds, messages) = read("#Include");

    assert_eq!(kinds, [TokenKind::Unreadable]);
    assert_eq!(messages, ["`#include` is not supported yet"]);
}
