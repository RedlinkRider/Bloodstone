//! Texts with places for values, such as `"%s has %d lives"`.

use super::style::{Shown, fixed, hexadecimal, shortest, with_power};
use crate::double;
use crate::error::quoted;
use crate::text::{encoded, number};

/// A value that takes the place of a part of a format.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Value<'text> {
    Text(&'text [u8]),
    /// Also a `bool` or a `uint`.
    // QUIRK(a-format-forgets-that-a-uint-has-no-sign): seen in UZDoom 5.0.4.
    Int(i32),
    Double(f64),
    /// What tells it apart from other objects, or 0 for `null`.
    Object(u64),
}

impl Value<'_> {
    fn int(self) -> Option<i32> {
        match self {
            Value::Int(value) => Some(value),
            Value::Double(value) => Some(double::to_int(value)),
            _ => None,
        }
    }

    fn double(self) -> Option<f64> {
        match self {
            Value::Int(value) => Some(value.into()),
            Value::Double(value) => Some(value),
            _ => None,
        }
    }
}

/// Why a format gives no text.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Mistake {
    /// The text would be longer than allowed.
    TooLong,
    /// What a script has to change.
    InScript(String),
}

/// A text that grows up to a limit.
struct Limited<'text> {
    text: &'text mut Vec<u8>,
    most: usize,
}

impl Limited<'_> {
    fn add(&mut self, part: &[u8]) -> Result<(), Mistake> {
        self.grow(part.len())?;
        self.text.extend_from_slice(part);
        Ok(())
    }

    fn fill(&mut self, byte: u8, count: usize) -> Result<(), Mistake> {
        self.grow(count)?;
        self.text.extend(std::iter::repeat_n(byte, count));
        Ok(())
    }

    fn grow(&mut self, by: usize) -> Result<(), Mistake> {
        let length = self.text.len();
        if by > self.most.saturating_sub(length) {
            return Err(Mistake::TooLong);
        }
        let capacity = self.text.capacity();
        if length + by > capacity {
            // As always, but never more than allowed.
            let capacity = capacity.saturating_mul(2).max(length + by).max(32);
            self.text.reserve_exact(capacity.min(self.most) - length);
        }
        Ok(())
    }
}

/// Writes a format with its values to an empty text, which gets this long at most.
pub(crate) fn write(
    format: &[u8],
    values: &[Value<'_>],
    most: usize,
    text: &mut Vec<u8>,
) -> Result<(), Mistake> {
    let mut to = Limited { text, most };
    let mut order = Order {
        values,
        next: Some(0),
        in_row: 0,
        has_numbers: false,
    };
    let mut rest = format;
    while let Some(start) = rest.iter().position(|it| *it == b'%') {
        let (before, behind) = rest.split_at(start);
        to.add(before)?;
        rest = behind.get(1..).unwrap_or_default();
        if let [b'%', behind @ ..] = rest {
            to.add(b"%")?;
            rest = behind;
            continue;
        }
        // QUIRK(a-format-can-end-too-early): what is open then is left out. Seen in
        // UZDoom 5.0.4.
        let Some(behind) = order.place(rest, &mut to)? else {
            return Ok(());
        };
        rest = behind;
    }
    to.add(rest)
}

/// Which value comes next.
struct Order<'values, 'text> {
    values: &'values [Value<'text>],
    /// Counted from 0. Missing if the next place has to tell it.
    next: Option<usize>,
    /// How many were taken one after the other.
    in_row: usize,
    /// Whether a place has told the number of its value, as in `%2$d`.
    has_numbers: bool,
}

impl<'text> Order<'_, 'text> {
    /// Fills a place, whose `%` is left out. Gives what comes behind it.
    fn place<'format>(
        &mut self,
        format: &'format [u8],
        to: &mut Limited<'_>,
    ) -> Result<Option<&'format [u8]>, Mistake> {
        let mut start = 0;
        for (index, byte) in format.iter().enumerate() {
            let options = format.get(start..index).unwrap_or_default();
            let behind = format.get(index + 1..).unwrap_or_default();
            match byte {
                b'0'..=b'9' | b'-' | b'+' | b'#' | b'.' => {}
                b' ' if !options.ends_with(b" ") => {}
                b'*' if matches!(options, [] | [b'0']) => {}
                b'$' => {
                    self.choose(options)?;
                    start = index + 1;
                }
                b's' | b'p' | b'd' | b'i' | b'u' | b'x' | b'X' | b'o' | b'c' | b'B' | b'f'
                | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                    let width = match options {
                        [b'*', ..] | [b'0', b'*', ..] => Some(self.take(*byte, Value::int)?),
                        _ => None,
                    };
                    self.show(options, *byte, width, to)?;
                    self.advance();
                    return Ok(Some(behind));
                }
                _ => {
                    // QUIRK(unknown-places-in-a-format-stay): seen in UZDoom 5.0.4.
                    to.add(b"%")?;
                    to.add(options)?;
                    to.add(&[*byte])?;
                    return Ok(Some(behind));
                }
            }
        }
        Ok(None)
    }

    /// Takes the number of the next value from a place.
    fn choose(&mut self, options: &[u8]) -> Result<(), Mistake> {
        if !self.has_numbers && self.in_row > 0 {
            return Err(mixed());
        }
        let chosen = number::is_int(options).then(|| number::to_long(options, 0));
        let index = chosen.and_then(|it| usize::try_from(it).ok()?.checked_sub(1));
        let Some(index) = index.filter(|it| *it < self.values.len()) else {
            let number = quoted(&String::from_utf8_lossy(options));
            let count = self.values.len();
            let message = format!("the format asks for value {number}, but has {count}");
            return Err(Mistake::InScript(message));
        };
        (self.has_numbers, self.next) = (true, Some(index));
        Ok(())
    }

    /// Takes the next value for a place of some kind.
    fn take<T>(&mut self, kind: u8, of: impl Fn(Value<'text>) -> Option<T>) -> Result<T, Mistake> {
        let index = self.next.ok_or_else(mixed)?;
        let Some(value) = self.values.get(index) else {
            let count = self.values.len();
            let message = format!("the format needs more values than {count}");
            return Err(Mistake::InScript(message));
        };
        self.next = Some(index + 1);
        self.in_row += 1;
        of(*value).ok_or_else(|| {
            let needed = match kind {
                b's' => "a text",
                b'p' => "an object",
                _ => "a number",
            };
            let (kind, position) = (char::from(kind), index + 1);
            let message = format!("`%{kind}` in the format needs {needed} as value {position}");
            Mistake::InScript(message)
        })
    }

    /// Lets the next place tell its number, if one has done so.
    fn advance(&mut self) {
        if self.has_numbers {
            self.next = None;
        }
    }

    /// Writes the next value.
    fn show(
        &mut self,
        options: &[u8],
        kind: u8,
        width: Option<i32>,
        to: &mut Limited<'_>,
    ) -> Result<(), Mistake> {
        let (options, strange) = Options::read(options, width);
        let precision = options.precision;
        let shown = match kind {
            b's' => {
                let text = self.take(kind, |it| match it {
                    Value::Text(text) => Some(text),
                    _ => None,
                })?;
                let length = precision.unwrap_or(usize::MAX).min(text.len());
                Shown::new(text.get(..length).unwrap_or_default())
            }
            b'p' => {
                let object = self.take(kind, |it| match it {
                    Value::Object(object) => Some(object),
                    _ => None,
                })?;
                let mut shown = Shown::new(format!("{object:016X}"));
                shown.lead = options.base(object != 0, "0X");
                shown
            }
            b'c' => Shown::new(character_of(self.take(kind, Value::int)?)),
            b'd' | b'i' | b'u' => {
                let value = self.take(kind, Value::int)?;
                let is_negative = kind != b'u' && value < 0;
                let digits = match kind {
                    b'u' => value.cast_unsigned(),
                    _ => value.unsigned_abs(),
                };
                let mut shown = Shown::new(digits.to_string());
                shown.zeros = precision.unwrap_or(0).saturating_sub(shown.digits.len());
                shown.lead = options.sign(is_negative);
                shown
            }
            b'x' | b'X' | b'o' | b'B' => {
                let value = self.take(kind, Value::int)?.cast_unsigned();
                let (digits, base) = match kind {
                    b'x' => (format!("{value:x}"), "0x"),
                    b'X' => (format!("{value:X}"), "0X"),
                    b'o' => (format!("{value:o}"), "0"),
                    _ => (format!("{value:b}"), "0B"),
                };
                // QUIRK(a-precision-of-0-hides-0): only with these bases. Seen in UZDoom
                // 5.0.4.
                let is_hidden = value == 0 && precision == Some(0);
                let mut shown = Shown::new(if is_hidden { String::new() } else { digits });
                shown.zeros = precision.unwrap_or(0).saturating_sub(shown.digits.len());
                shown.lead = options.base(value != 0, base);
                shown
            }
            b'f' | b'F' | b'e' | b'E' | b'g' | b'G' | b'a' | b'A' => {
                let value = self.take(kind, Value::double)?;
                let precision = precision.unwrap_or(6);
                let mut shown = match kind {
                    b'f' | b'F' => fixed(value, precision),
                    b'e' | b'E' => with_power(value, precision),
                    b'g' | b'G' => shortest(value, precision),
                    _ => hexadecimal(value, precision),
                };
                shown.lead = options.sign(value.is_sign_negative() && !value.is_nan());
                if let b'a' | b'A' = kind {
                    shown.lead.push_str("0x");
                }
                if kind.is_ascii_uppercase() {
                    shown.power.make_ascii_uppercase();
                }
                if kind == b'A' {
                    shown.digits.make_ascii_uppercase();
                }
                shown
            }
            _ => Shown::default(),
        };
        // QUIRK(upper-case-f-in-a-format): only the letter is shown. Seen in UZDoom
        // 5.0.4.
        let strange = strange.or((kind == b'F').then_some(&[][..]));
        if let Some(strange) = strange {
            to.add(strange)?;
            return to.add(&[kind]);
        }
        options.write(shown, kind, to)
    }
}

fn mixed() -> Mistake {
    let message = "a format has to number either all of its values or none";
    Mistake::InScript(message.to_owned())
}

/// The bytes of a character for `%c`.
fn character_of(number: i32) -> Vec<u8> {
    match number {
        // QUIRK(a-negative-character-in-a-format-is-a-byte): seen in UZDoom 5.0.4.
        -0x80..=0 => vec![number.to_le_bytes()[0]],
        1..=0x10_FFFF => encoded(number),
        _ => encoded(0xFFFD),
    }
}

/// What stands between `%` and the letter.
#[derive(Default)]
struct Options {
    is_left: bool,
    has_plus: bool,
    has_space: bool,
    has_base: bool,
    has_zeros: bool,
    width: usize,
    precision: Option<usize>,
}

impl Options {
    /// Reads options. Gives also the rest if there is something that cannot stand
    /// there, and the width that a value has told.
    // QUIRK(the-order-of-options-in-a-format): the rest is shown instead of the value.
    // Seen in UZDoom 5.0.4.
    fn read(mut text: &[u8], width: Option<i32>) -> (Self, Option<&[u8]>) {
        let mut options = Self::default();
        while let [first, rest @ ..] = text {
            match first {
                b'-' => options.is_left = true,
                b'+' => options.has_plus = true,
                b' ' => options.has_space = true,
                b'#' => options.has_base = true,
                b'0' => options.has_zeros = true,
                _ => break,
            }
            text = rest;
            if options.has_zeros {
                break;
            }
        }
        if let (Some(width), [b'*', rest @ ..]) = (width, text) {
            options.width = usize::try_from(width).unwrap_or(0);
            text = rest;
        } else {
            options.width = count(&mut text);
        }
        if let [b'.', rest @ ..] = text {
            text = rest;
            options.precision = Some(count(&mut text));
        }
        (options, (!text.is_empty()).then_some(text))
    }

    fn sign(&self, is_negative: bool) -> String {
        let sign = match (is_negative, self.has_space, self.has_plus) {
            (true, ..) => "-",
            (_, true, _) => " ",
            (_, _, true) => "+",
            _ => "",
        };
        sign.to_owned()
    }

    fn base(&self, is_shown: bool, base: &str) -> String {
        let is_shown = is_shown && self.has_base;
        if is_shown { base } else { "" }.to_owned()
    }

    /// Writes what is shown of a value with its width.
    fn write(&self, shown: Shown, kind: u8, to: &mut Limited<'_>) -> Result<(), Mistake> {
        let Shown {
            lead,
            mut zeros,
            digits,
            zeros_behind,
            power,
        } = shown;
        let length = lead.len() + digits.len() + power.len();
        let length = length.saturating_add(zeros).saturating_add(zeros_behind);
        let mut missing = self.width.saturating_sub(length);
        if self.has_zeros && !self.is_left && kind != b'p' {
            zeros = match kind {
                // QUIRK(zeros-and-a-precision-in-a-format): only the larger number of zeros
                // counts. Seen in UZDoom 5.0.4.
                b'd' | b'i' | b'u' => zeros.max(missing),
                _ => zeros.saturating_add(missing),
            };
            missing = 0;
        }
        if !self.is_left {
            to.fill(b' ', missing)?;
        }
        to.add(lead.as_bytes())?;
        to.fill(b'0', zeros)?;
        to.add(&digits)?;
        to.fill(b'0', zeros_behind)?;
        to.add(power.as_bytes())?;
        if self.is_left {
            to.fill(b' ', missing)?;
        }
        Ok(())
    }
}

/// Reads the digits at the start of a text as a number.
fn count(text: &mut &[u8]) -> usize {
    let mut number = 0_usize;
    while let [digit @ b'0'..=b'9', rest @ ..] = *text {
        number = number.saturating_mul(10);
        number = number.saturating_add(usize::from(digit - b'0'));
        *text = rest;
    }
    number
}

#[cfg(test)]
mod tests;
