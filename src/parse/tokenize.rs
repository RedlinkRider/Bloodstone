// Adapted from zscript_parser, copyright 2022 Jessica Russell (Gutawer), MIT license.
// Original: src/tokenizer.rs, commit d3b41b8f34907ef645183a6ffceee260667eabd1.

//! Splits the text of a script into words, signs and numbers.

use super::token::{Keyword, Sign, Token, TokenKind, Version};
use crate::error::{Errors, quoted};
use crate::source::Span;

/// Gives one token after the other, so that a large script takes no memory
/// for all of them. Reports what it cannot read and goes on.
#[derive(Debug)]
pub(crate) struct Tokenizer<'text, 'errors> {
    rest: &'text str,
    /// The position of `rest`, as in a [`Span`].
    position: u32,
    errors: &'errors mut Errors,
}

impl<'text, 'errors> Tokenizer<'text, 'errors> {
    /// Reads `text`, whose spans start at `position`.
    pub(crate) const fn new(text: &'text str, position: u32, errors: &'errors mut Errors) -> Self {
        Self {
            rest: text,
            position,
            errors,
        }
    }

    /// Takes the next `length` bytes, or all if there are not that many.
    fn take(&mut self, length: usize) -> (&'text str, Span) {
        let (taken, rest) = self
            .rest
            .split_at_checked(length)
            .unwrap_or((self.rest, ""));
        self.rest = rest;
        let start = self.position;
        // `Sources` has refused a text too large for this.
        self.position += u32::try_from(taken.len()).unwrap_or(0);
        let end = self.position;
        (taken, Span { start, end })
    }

    /// Reports an error found while reading the tokens.
    pub(super) fn report(&mut self, span: Span, message: &str) {
        self.errors.report(span, message);
    }

    /// Where the text ends, once all tokens are taken.
    pub(super) const fn end(&self) -> Span {
        Span {
            start: self.position,
            end: self.position,
        }
    }

    fn skip_spaces_and_comments(&mut self) {
        loop {
            let rest = self.rest;
            let is_space = |it| matches!(it, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c');
            let length = if rest.starts_with(is_space) {
                rest.find(|it| !is_space(it))
            } else if let Some(comment) = rest.strip_prefix("/*") {
                // QUIRK(an-open-comment-reaches-the-end): without an error. Seen
                // in UZDoom 5.0.4.
                comment.find("*/").map(|end| end + 4)
            } else if ["//", "#region", "#endregion"]
                .iter()
                .any(|it| rest.starts_with(it))
            {
                rest.find('\n')
            } else {
                return;
            };
            self.take(length.unwrap_or(rest.len()));
        }
    }

    /// Takes text with the quotes around it.
    fn in_quotes(
        &mut self,
        length: usize,
        kind: impl Fn(&'text str) -> TokenKind<'text>,
    ) -> Token<'text> {
        let (text, span) = self.take(length);
        let inner = text.get(1..length.saturating_sub(1)).unwrap_or_default();
        Token {
            kind: kind(inner),
            span,
        }
    }

    fn unsupported(&mut self, length: usize, what: &str) -> Token<'text> {
        self.unreadable(length, &format!("{what} is not supported yet"))
    }

    fn unreadable(&mut self, length: usize, message: &str) -> Token<'text> {
        let (_, span) = self.take(length);
        self.errors.report(span, message);
        let kind = TokenKind::Unreadable;
        Token { kind, span }
    }

    fn word(&mut self) -> Token<'text> {
        let (word, span) = self.take(count(self.rest, |it| {
            it.is_ascii_alphanumeric() || it == b'_'
        }));
        let kind = Keyword::find(word, Version::NEWEST)
            .map_or(TokenKind::Identifier(word), TokenKind::Keyword);
        Token { kind, span }
    }

    fn number(&mut self) -> Token<'text> {
        let text = self.rest;
        let hexadecimal = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X"));
        let hexadecimal =
            hexadecimal.map_or(0, |digits| count(digits, |it| it.is_ascii_hexdigit()));
        let (prefix, digits, radix) = if hexadecimal > 0 {
            (2, hexadecimal, 16)
        } else {
            let digits = count(text, |it| it.is_ascii_digit());
            let length = fraction(text, digits);
            if length > digits {
                let (number, span) = self.take(length);
                let number = number.trim_end_matches(['f', 'F']);
                // Rust reads all that `fraction` accepts.
                let kind = TokenKind::Double(number.parse().unwrap_or_default());
                return Token { kind, span };
            }
            (0, digits, if text.starts_with('0') { 8 } else { 10 })
        };
        let (_, start) = self.take(prefix);
        let (digits, _) = self.take(digits);
        let suffix = count(self.rest, |it| matches!(it, b'u' | b'U' | b'l' | b'L')).min(2);
        let (suffix, end) = self.take(suffix);
        let unsigned = suffix.contains(['u', 'U']);
        let kind = TokenKind::Integer {
            value: integer(digits, radix, unsigned),
            unsigned,
        };
        let span = Span {
            end: end.end,
            ..start
        };
        Token { kind, span }
    }

    /// Reads what is neither a word nor a number.
    fn sign(&mut self) -> Token<'text> {
        let text = self.rest;
        if text.starts_with('"') {
            if let Some(length) = text_length(text) {
                return self.in_quotes(length, TokenKind::Text);
            }
            // What follows may be meant as text, so more errors would mislead.
            return self.unreadable(text.len(), "this text is never closed");
        }
        if let Some(name) = text.strip_prefix('\'')
            && let Some(length) = name.find(['\'', '\n'])
            && name.as_bytes().get(length) == Some(&b'\'')
        {
            return self.in_quotes(length + 2, TokenKind::QuotedName);
        }
        if text
            .get(..INCLUDE.len())
            .is_some_and(|it| it.eq_ignore_ascii_case(INCLUDE))
        {
            return self.unsupported(INCLUDE.len(), "`#include`");
        }
        if let Some((sign, length)) = Sign::at_start(text) {
            let (_, span) = self.take(length);
            let kind = TokenKind::Sign(sign);
            return Token { kind, span };
        }
        let length = text.chars().next().map_or(0, char::len_utf8);
        let character = quoted(text.get(..length).unwrap_or_default());
        self.unreadable(length, &format!("unexpected character {character}"))
    }
}

impl<'text> Iterator for Tokenizer<'text, '_> {
    type Item = Token<'text>;

    fn next(&mut self) -> Option<Token<'text>> {
        self.skip_spaces_and_comments();
        let mut bytes = self.rest.bytes();
        Some(match (bytes.next()?, bytes.next()) {
            (b'a'..=b'z' | b'A'..=b'Z' | b'_', _) => self.word(),
            (b'0'..=b'9', _) | (b'.', Some(b'0'..=b'9')) => self.number(),
            _ => self.sign(),
        })
    }
}

const INCLUDE: &str = "#include";

/// How many bytes at the start of `text` are `wanted`.
fn count(text: &str, wanted: impl Fn(u8) -> bool) -> usize {
    text.bytes().take_while(|&byte| wanted(byte)).count()
}

/// The length of the fractional number that `text` starts with, or `digits`,
/// the number of its leading digits, if it is an integer.
fn fraction(text: &str, digits: usize) -> usize {
    let rest = |from| text.get(from..).unwrap_or_default();
    let mut length = digits;
    if rest(length).starts_with('.') {
        length += 1;
        length += count(rest(length), |it| it.is_ascii_digit());
    }
    if let Some(exponent) = rest(length).strip_prefix(['e', 'E']) {
        let power = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        let power_digits = count(power, |it| it.is_ascii_digit());
        if power_digits > 0 {
            length += 1 + exponent.len() - power.len() + power_digits;
        }
    }
    if length > digits && rest(length).starts_with(['f', 'F']) {
        length += 1;
    }
    length
}

/// The length of the text in quotes that `text` starts with, if it is closed.
/// A quote after a backslash does not close it, whatever is before that.
// QUIRK(a-backslash-always-hides-a-quotation-mark): seen in UZDoom 5.0.4.
fn text_length(text: &str) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut pairs = bytes.iter().zip(bytes.iter().skip(1));
    let end = pairs.position(|(&before, &byte)| byte == b'"' && before != b'\\')?;
    Some(end + 2)
}

/// The value of a number as a script sees it.
///
/// A number too large for 32 bits loses its upper ones without an
/// error, so 4294967301 is 5. One too large for 64 bits counts as the largest
/// that fits them. One that starts with 0 is octal and ends at the first 8 or
/// 9, so 09 is 0. Seen in UZDoom 5.0.4 and in the source of `b3a66d026a`.
// QUIRK(large-numbers-lose-their-upper-bits)
// QUIRK(a-leading-zero-makes-a-number-octal)
fn integer(digits: &str, radix: u32, unsigned: bool) -> i32 {
    let largest = if unsigned {
        u64::MAX
    } else {
        i64::MAX.unsigned_abs()
    };
    let digits = digits.chars().map_while(|digit| digit.to_digit(radix));
    let value = digits.fold(0_u64, |value, digit| {
        let value = value.saturating_mul(radix.into());
        value.saturating_add(digit.into())
    });
    let [a, b, c, d, ..] = value.min(largest).to_le_bytes();
    i32::from_le_bytes([a, b, c, d])
}

#[cfg(test)]
mod tests;
