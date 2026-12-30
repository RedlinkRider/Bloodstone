use super::Excerpt;
use std::ops::Range;

/// The line and the marks under it, without the margin on their left.
fn drawn(text: &str, range: Range<usize>) -> [String; 2] {
    let excerpt = Excerpt::new("a.txt", text, range, "wrong").to_string();
    let lines: Vec<_> = excerpt.lines().collect();
    assert_eq!(lines.len(), 5, "{excerpt}");
    assert!(!excerpt.contains(" \n"), "{excerpt}");
    [3, 4].map(|index: usize| {
        let (_, line) = lines[index].split_once('|').unwrap();
        line.strip_prefix(' ').unwrap_or(line).to_owned()
    })
}

/// The line and column that are named above the text.
fn place(text: &str, range: Range<usize>) -> String {
    let excerpt = Excerpt::new("a.txt", text, range, "wrong").to_string();
    let line = excerpt.lines().nth(1).unwrap();
    line.split_once("a.txt:").unwrap().1.to_owned()
}

#[test]
fn the_margin_fits_the_line_number() {
    let text = format!("{}one two", "\n".repeat(99));
    let excerpt = Excerpt::new("a.txt", &text, 103..106, "wrong");

    assert_eq!(
        excerpt.to_string(),
        "\
error: wrong
   --> a.txt:100:5
    |
100 | one two
    |     ^^^"
    );
}

#[test]
fn colors_change_nothing_but_the_colors() {
    let excerpt = Excerpt::new("a.txt", "one two", 4..7, "wrong");
    let colored = excerpt.clone().with_colors().to_string();

    assert!(!excerpt.to_string().contains('\u{1b}'));
    assert!(colored.contains("\u{1b}[1;31m^^^\u{1b}[0m"));
    let codes = ["\u{1b}[1;31m", "\u{1b}[1;34m", "\u{1b}[1m", "\u{1b}[0m"];
    let plain = codes
        .iter()
        .fold(colored, |text, code| text.replace(code, ""));
    assert_eq!(plain, excerpt.to_string());
}

#[test]
fn marks_stand_under_the_text_whatever_is_before_it() {
    assert_eq!(drawn("\tab", 2..3), ["    ab", "     ^"]);
    assert_eq!(drawn("\u{4e00}ab", 3..4), ["\u{4e00}ab", "  ^"]);
    assert_eq!(drawn("e\u{301}ab", 3..4), ["e\u{301}ab", " ^"]);
    assert_eq!(drawn("\u{1b}ab", 1..2), ["\\u{1b}ab", "      ^"]);
    assert_eq!(drawn("a\u{4e00}b", 1..4), ["a\u{4e00}b", " ^^"]);
    assert_eq!(place("\t\u{4e00}ab", 4..5), "1:3");
}

#[test]
fn a_place_without_text_gets_one_mark() {
    assert_eq!(drawn("ab\ncd", 2..2), ["ab", "  ^"]);
    assert_eq!(drawn("ab\n", 3..3), ["", "^"]);
    assert_eq!(drawn("", 0..0), ["", "^"]);
    assert_eq!(place("ab\ncd", 2..2), "1:3");
    assert_eq!(place("ab\n", 3..3), "2:1");
}

#[test]
fn only_the_first_of_several_lines_is_shown() {
    assert_eq!(drawn("a bc\r\nde\n", 2..8), ["a bc", "  ^^"]);
}

#[test]
fn long_lines_are_cut_around_the_mark() {
    let long = "x".repeat(1_000);
    let text = format!("{long}!!{long}");
    let [line, marks] = drawn(&text, 1_000..1_002);

    let expected = format!("...{}!!{}...", &long[..60], &long[..78]);
    assert_eq!(line, expected);
    assert_eq!(marks, format!("{}^^", " ".repeat(63)));
    assert_eq!(place(&text, 1_000..1_002), "1:1001");

    let [line, marks] = drawn(&long, 0..1_000);
    assert_eq!(line, format!("{}...", &long[..80]));
    assert_eq!(marks, "^".repeat(80));

    // The last wide character would need the columns 80 and 81.
    let [line, marks] = drawn(&format!("a{}b", "\u{4e00}".repeat(50)), 0..151);
    assert_eq!(line, format!("a{}...", "\u{4e00}".repeat(39)));
    assert_eq!(marks, "^".repeat(79));

    let accents = "\u{301}".repeat(1_000);
    let [line, _] = drawn(&accents, 1_000..1_002);
    assert!(line.chars().count() < 200);
}

#[test]
fn a_range_that_does_not_fit_is_moved() {
    assert_eq!(drawn("ab", 9..12), ["ab", "  ^"]);
    assert_eq!(drawn("ab", 1..12), ["ab", " ^"]);
    // Within a character, and backwards.
    assert_eq!(drawn("\u{e9}b", 1..3), ["\u{e9}b", "^^"]);
    #[expect(clippy::reversed_empty_ranges, reason = "a host can pass any range")]
    let backwards = 1..0;
    assert_eq!(drawn("ab", backwards), ["ab", " ^"]);
}

#[test]
fn nothing_can_control_the_terminal() {
    let nasty = "\u{1b}[2J\r\u{202e}\n";
    for start in 0..=nasty.len() {
        let excerpt = Excerpt::new(nasty, nasty, start..nasty.len(), nasty).to_string();
        assert!(!excerpt.contains(['\u{1b}', '\r', '\u{202e}']), "{excerpt}");
        assert_eq!(excerpt.lines().count(), 5);
    }
}
