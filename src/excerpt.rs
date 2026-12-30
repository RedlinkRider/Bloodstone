//! Shows people where something is wrong in a text. This module knows nothing
//! about ZScript, and no stage uses it.

use std::fmt::{self, Display, Formatter};
use std::iter;
use std::ops::{Range, RangeInclusive};

use crate::escape::escaped;

/// How much of a line is shown before the marked part, and from there on.
const COLUMNS_BEFORE: usize = 60;
const COLUMNS_FROM_MARK: usize = 80;

const TAB: &str = "    ";
const CUT: &str = "...";

/// Characters that take two columns in a terminal: roughly those of East Asian
/// scripts, and emoji.
const WIDE: &[RangeInclusive<char>] = &[
    '\u{1100}'..='\u{115f}',
    '\u{2e80}'..='\u{a4cf}',
    '\u{ac00}'..='\u{d7a3}',
    '\u{f900}'..='\u{faff}',
    '\u{fe30}'..='\u{fe6f}',
    '\u{ff00}'..='\u{ff60}',
    '\u{ffe0}'..='\u{ffe6}',
    '\u{1f300}'..='\u{1faff}',
    '\u{20000}'..='\u{3fffd}',
];

/// Characters that take none, such as accents that join the letter before them.
const WITHOUT_WIDTH: &[RangeInclusive<char>] = &[
    '\u{300}'..='\u{36f}',
    '\u{200b}'..='\u{200d}',
    '\u{2060}'..='\u{2060}',
    '\u{fe00}'..='\u{fe0f}',
    '\u{feff}'..='\u{feff}',
];

/// An error drawn for a terminal: the message, and the line of the text with a
/// mark under the faulty part.
///
/// The host has the text, so it decides whether to show errors like this. If
/// the part goes over several lines, only the first one is shown. Long lines
/// are cut, and control characters are replaced by their code.
///
/// ```
/// use bloodstone::{Excerpt, Package, Program};
///
/// let script = "class Rules\n{\n\tstatic int Bonus() { return luck; }\n}";
/// let failed = Program::load(&[Package::new("rules.zs", script)]).unwrap_err();
/// let error = &failed.errors()[0];
///
/// let excerpt = Excerpt::new(error.file(), script, error.range(), error.message());
/// assert_eq!(
///     excerpt.to_string(),
///     "\
/// error: unknown name `luck`
///  --> rules.zs:3:30
///   |
/// 3 |     static int Bonus() { return luck; }
///   |                                 ^^^^"
/// );
/// ```
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Excerpt<'text> {
    file: &'text str,
    text: &'text str,
    range: Range<usize>,
    message: &'text str,
    colored: bool,
}

impl<'text> Excerpt<'text> {
    /// Shows `message` at the bytes `range` of `text`, which is the whole
    /// content of `file`. A range that does not fit the text is moved to the
    /// nearest place that does.
    #[must_use]
    pub const fn new(
        file: &'text str,
        text: &'text str,
        range: Range<usize>,
        message: &'text str,
    ) -> Self {
        Self {
            file,
            text,
            range,
            message,
            colored: false,
        }
    }

    /// Adds colors, as the ANSI codes that terminals understand.
    #[must_use]
    pub const fn with_colors(mut self) -> Self {
        self.colored = true;
        self
    }

    fn paint(&self, code: &str, text: &str) -> String {
        if self.colored && !text.is_empty() {
            format!("\u{1b}[{code}m{text}\u{1b}[0m")
        } else {
            text.to_owned()
        }
    }
}

impl Display for Excerpt<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let line = Line::find(self.text, &self.range);
        let mut before = Piece::fit(line.before.chars().rev(), COLUMNS_BEFORE);
        before.parts.reverse();
        let marked = Piece::fit(line.marked.chars(), COLUMNS_FROM_MARK);
        let after = Piece::fit(line.after.chars(), COLUMNS_FROM_MARK - marked.columns);

        let cut_before = if before.cut { CUT } else { "" };
        let cut_after = if marked.cut || after.cut { CUT } else { "" };
        let after = if marked.cut {
            ""
        } else {
            &after.parts.concat()
        };
        let (before, indent) = (before.parts.concat(), before.columns + cut_before.len());
        let source = format!(
            " {cut_before}{before}{}{after}{cut_after}",
            marked.parts.concat()
        );

        let number = line.number.to_string();
        let margin = " ".repeat(number.len());
        let (error, message) = ("1;31", "1");
        let frame = |text: &str| self.paint("1;34", text);
        let shown = self.paint(message, &format!(": {}", escaped(self.message.chars())));
        writeln!(formatter, "{}{shown}", self.paint(error, "error"))?;
        let (file, column) = (escaped(self.file.chars()), line.column);
        let arrow = frame("-->");
        writeln!(formatter, "{margin}{arrow} {file}:{number}:{column}")?;
        writeln!(formatter, "{margin} {}", frame("|"))?;
        let edge = frame(&format!("{number} |"));
        writeln!(formatter, "{edge}{}", source.trim_end())?;
        let marks = self.paint(error, &"^".repeat(marked.columns.max(1)));
        write!(formatter, "{margin} {} {:indent$}{marks}", frame("|"), "")
    }
}

/// The line on which a range starts, divided by the range.
struct Line<'text> {
    /// Counted from 1, as is the column, in characters.
    number: usize,
    column: usize,
    before: &'text str,
    marked: &'text str,
    after: &'text str,
}

impl<'text> Line<'text> {
    fn find(text: &'text str, range: &Range<usize>) -> Self {
        let (above, below) = split(text, range.start);
        let line_start = above.rfind('\n').map_or(0, |index| index + 1);
        let (lines_above, line) = split(text, line_start);
        let line_end = (above.len() - line_start) + below.find('\n').unwrap_or(below.len());
        let (line, _) = split(line, line_end);
        let line = line.strip_suffix('\r').unwrap_or(line);

        let (to_end, after) = split(line, range.end.max(range.start).saturating_sub(line_start));
        let (before, marked) = split(to_end, range.start.saturating_sub(line_start));
        Self {
            number: 1 + lines_above.bytes().filter(|&byte| byte == b'\n').count(),
            column: 1 + before.chars().count(),
            before,
            marked,
            after,
        }
    }
}

/// Splits `text` at `index`, or at the nearest place before it that is within
/// the text and not within a character.
fn split(text: &str, index: usize) -> (&str, &str) {
    let mut index = index.min(text.len());
    while !text.is_char_boundary(index) {
        index -= 1;
    }
    text.split_at_checked(index).unwrap_or((text, ""))
}

/// As much of a text as fits, each character in the way it is shown.
struct Piece {
    parts: Vec<String>,
    columns: usize,
    cut: bool,
}

impl Piece {
    fn fit(characters: impl Iterator<Item = char>, limit: usize) -> Self {
        let mut piece = Self {
            parts: Vec::new(),
            columns: 0,
            cut: false,
        };
        for character in characters {
            let (part, columns) = shown(character);
            // Counting the parts also limits characters without a width.
            if piece.columns + columns > limit || piece.parts.len() >= limit {
                piece.cut = true;
                break;
            }
            piece.parts.push(part);
            piece.columns += columns;
        }
        piece
    }
}

/// How a character is shown, and how many columns that takes.
fn shown(character: char) -> (String, usize) {
    if character == '\t' {
        return (TAB.to_owned(), TAB.len());
    }
    let is_in = |table: &[RangeInclusive<char>]| table.iter().any(|it| it.contains(&character));
    let text = escaped(iter::once(character));
    let columns = if text.chars().nth(1).is_some() {
        text.len()
    } else if is_in(WIDE) {
        2
    } else {
        usize::from(!is_in(WITHOUT_WIDTH))
    };
    (text, columns)
}

#[cfg(test)]
mod tests;
