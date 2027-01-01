//! Work on the bytes of text, with the same results while loading and while
//! running.
//!
//! A text is a row of bytes, which scripts usually mean as UTF-8. Nothing
//! makes sure that it is.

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

/// The bytes that stand for a text in a script, whose escape sequences start
/// with `\`.
pub(crate) fn unescaped(written: &str, text: &mut Vec<u8>) {
    let mut rest = written.as_bytes();
    while let [first, after @ ..] = rest {
        rest = after;
        let (b'\\', [code, after @ ..]) = (*first, after) else {
            text.push(*first);
            continue;
        };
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

#[cfg(test)]
mod tests;
