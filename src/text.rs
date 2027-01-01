//! Work on the bytes of text, with the same results while loading and while
//! running.
//!
//! A text is a row of bytes, which scripts usually mean as UTF-8. Nothing
//! makes sure that it is.

pub(crate) mod case;
mod function;
pub(crate) mod number;
pub(crate) mod search;

pub(crate) use function::{TextFunction, TextParameter};

/// How two texts are compared.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextRelation {
    Equal,
    NotEqual,
    /// Equal, but the letters A to Z are the same in upper and lower case.
    Like,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl TextRelation {
    /// Whether it holds for these texts.
    // QUIRK(texts-are-ordered-by-their-bytes): seen in UZDoom 5.0.4.
    pub(crate) fn holds(self, left: &[u8], right: &[u8]) -> bool {
        match self {
            Self::Equal => left == right,
            Self::NotEqual => left != right,
            Self::Like => left.eq_ignore_ascii_case(right),
            Self::Less => left < right,
            Self::LessEqual => left <= right,
            Self::Greater => left > right,
            Self::GreaterEqual => left >= right,
        }
    }
}

/// What one of two values is that are joined to a text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Joined {
    Text,
    /// A text that nothing else has, as it was only made to be joined.
    NewText,
    Name,
    /// Also a `bool`.
    Int,
    Uint,
    Double,
    Vector2,
    Vector3,
    /// Also a `Quat`.
    Vector4,
    Object,
}

impl Joined {
    /// How many registers it takes.
    pub(crate) const fn width(self) -> usize {
        match self {
            Self::Vector2 => 2,
            Self::Vector3 => 3,
            Self::Vector4 => 4,
            Self::Text
            | Self::NewText
            | Self::Name
            | Self::Int
            | Self::Uint
            | Self::Double
            | Self::Object => 1,
        }
    }
}

/// The bytes that stand for a text in a script, whose escape sequences start
/// with `\`. They are never more than in the script.
pub(crate) fn unescaped(mut rest: &[u8], text: &mut Vec<u8>) {
    while let [first, after @ ..] = rest {
        rest = after;
        if *first != b'\\' {
            text.push(*first);
            continue;
        }
        // One at the very end stands for nothing.
        let [code, after @ ..] = after else { break };
        rest = after;
        let byte = match code {
            b'\n' => continue,
            b'a' => 7,
            b'b' => 8,
            // It starts the name of a color.
            b'c' => 28,
            b't' => b'\t',
            b'n' => b'\n',
            b'v' => 11,
            b'f' => 12,
            b'r' => b'\r',
            b'x' | b'X' => digits(&mut rest, 0, 16),
            b'0'..=b'7' => digits(&mut rest, code - b'0', 8),
            // QUIRK(unknown-escape-sequences-lose-their-backslash): seen in
            // UZDoom 5.0.4.
            other => *other,
        };
        text.push(byte);
    }
}

/// Reads up to two more digits of a number. What does not fit a byte is lost.
fn digits(rest: &mut &[u8], mut number: u8, base: u8) -> u8 {
    for _ in 0..2 {
        let [first, after @ ..] = *rest else { break };
        let digit = char::from(*first).to_digit(base.into());
        let Some(digit) = digit.and_then(|it| u8::try_from(it).ok()) else {
            break;
        };
        number = number.wrapping_mul(base).wrapping_add(digit);
        *rest = after;
    }
    number
}

/// What the bytes from 128 to 159 mean on their own, as in Windows-1252.
const WINDOWS_1252: [i32; 32] = [
    0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039,
    0x0152, 0x8D, 0x017D, 0x8F, 0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014,
    0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
];

/// The first character, and how many bytes it takes. Bytes that are no UTF-8
/// stand for a character each.
pub(crate) fn first_character(text: &[u8]) -> Option<(i32, usize)> {
    let first = *text.first()?;
    let length = match first {
        0xF0.. => 4,
        0xE0.. => 3,
        0xC0.. => 2,
        0x80..0xA0 => {
            let code = WINDOWS_1252.get(usize::from(first - 0x80));
            return Some((code.copied().unwrap_or_default(), 1));
        }
        _ => 1,
    };
    let character = text.get(..length).and_then(|it| str::from_utf8(it).ok());
    let character = character.and_then(|it| it.chars().next());
    let code = character.and_then(|it| i32::try_from(u32::from(it)).ok());
    Some(code.map_or((first.into(), 1), |it| (it, length)))
}

/// The character of a text that has only one.
pub(crate) fn only_character(text: &[u8]) -> Option<i32> {
    let (character, length) = first_character(text)?;
    (length == text.len()).then_some(character)
}

/// How many characters a text has. Bytes that are no UTF-8 count as one each.
pub(crate) fn count_characters(mut text: &[u8]) -> i32 {
    let mut count = 0_i32;
    while let Some((_, length)) = first_character(text) {
        text = text.get(length..).unwrap_or_default();
        count = count.saturating_add(1);
    }
    count
}

/// Up to `length` bytes from a position on, as far as they exist.
pub(crate) fn part(text: &[u8], start: usize, length: usize) -> &[u8] {
    let rest = text.get(start..).unwrap_or_default();
    rest.get(..length).unwrap_or(rest)
}

/// The bytes of a character. Nothing if there is none with this number.
pub(crate) fn encoded(character: i32) -> Vec<u8> {
    let code = u32::try_from(character).ok().filter(|it| *it != 0);
    match code {
        // One half of a character in UTF-16, which UTF-8 has no place for.
        // QUIRK(halves-of-characters-can-be-appended): seen in UZDoom 5.0.4.
        Some(0xD800..0xE000) => {
            let [low, high, ..] = character.to_le_bytes();
            let middle = (high & 0x0F) << 2 | low >> 6;
            vec![0xED, 0x80 | middle, 0x80 | low & 0x3F]
        }
        _ => match code.and_then(char::from_u32) {
            Some(it) => it.to_string().into_bytes(),
            None => Vec::new(),
        },
    }
}

/// A text without its last character.
pub(crate) fn without_last(text: &[u8]) -> &[u8] {
    let start = text.iter().rposition(|it| !(0x80..0xC0).contains(it));
    text.get(..start.unwrap_or(0)).unwrap_or_default()
}

/// A text without the bytes at its ends that are among `junk`, or without spaces if
/// that is empty.
pub(crate) fn stripped<'text>(
    text: &'text [u8],
    junk: &[u8],
    at_start: bool,
    at_end: bool,
) -> &'text [u8] {
    // Looking in a table takes no longer for more junk.
    let mut is_junk = [false; 256];
    for byte in if junk.is_empty() {
        b" \t\n\x0b\x0c\r"
    } else {
        junk
    } {
        if let Some(entry) = is_junk.get_mut(usize::from(*byte)) {
            *entry = true;
        }
    }
    let stays = |it: &u8| !is_junk.get(usize::from(*it)).copied().unwrap_or(false);
    let (mut start, mut end) = (0, text.len());
    if at_start {
        start = text.iter().position(stays).unwrap_or(end);
    }
    if at_end {
        // QUIRK(stripright-leaves-one-character): it never looks at the first one. Seen
        // in UZDoom 5.0.4.
        let least = text.len().min(1);
        end = text.iter().rposition(stays).map_or(least, |it| it + 1);
    }
    text.get(start..end).unwrap_or_default()
}

/// 0 if two texts are the same. Otherwise the difference between the first two bytes
/// that differ, after something is done to each. The end counts as 0.
// QUIRK(compare-tells-how-much-texts-differ): seen in UZDoom 5.0.4.
pub(crate) fn difference(left: &[u8], right: &[u8], of: impl Fn(&u8) -> u8) -> i32 {
    let length = left.len().min(right.len());
    let byte = |text: &[u8], index| i32::from(text.get(index).map_or(0, &of));
    let differences = (0..=length).map(|it| byte(left, it) - byte(right, it));
    differences.into_iter().find(|it| *it != 0).unwrap_or(0)
}

#[cfg(test)]
mod tests;
