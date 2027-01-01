//! Reading numbers in texts.

/// What counts as a space before and after numbers.
const fn is_space(byte: u8) -> bool {
    matches!(byte, b'\t'..=b'\r' | b' ')
}

/// The text without spaces and a sign at its start, and whether the sign is a `-`.
fn signed(text: &[u8]) -> (bool, &[u8]) {
    let start = text.iter().position(|it| !is_space(*it));
    let text = text.get(start.unwrap_or(text.len())..).unwrap_or_default();
    match text {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        _ => (false, text),
    }
}

/// Splits a text behind the digits at its start.
fn digits(text: &[u8], is_digit: impl Fn(&u8) -> bool) -> (&[u8], &[u8]) {
    let end = text.iter().position(|it| !is_digit(it));
    text.split_at(end.unwrap_or(text.len()))
}

/// What comes behind `0x`.
const fn behind_0x(text: &[u8]) -> Option<&[u8]> {
    match text {
        [b'0', b'x' | b'X', rest @ ..] => Some(rest),
        _ => None,
    }
}

/// Whether a text is a whole number as scripts write them, with a sign and spaces
/// around it.
// QUIRK(isint-knows-only-one-way-to-write-0): seen in UZDoom 5.0.4.
pub(crate) fn is_int(text: &[u8]) -> bool {
    if text == b"0" {
        return true;
    }
    let (_, number) = signed(text);
    let rest = if let Some(number) = behind_0x(number) {
        match digits(number, u8::is_ascii_hexdigit) {
            ([], _) => return false,
            (_, rest) => rest,
        }
    } else {
        match number {
            [b'0', b'0'..=b'7', ..] => digits(number, |it| matches!(it, b'0'..=b'7')).1,
            [b'1'..=b'9', ..] => digits(number, u8::is_ascii_digit).1,
            _ => return false,
        }
    };
    rest.iter().all(|it| is_space(*it))
}

/// Whether a text is a number with or without a fraction, with a sign and spaces
/// around it.
// QUIRK(isdouble-and-todouble-disagree): seen in UZDoom 5.0.4.
pub(crate) fn is_double(text: &[u8]) -> bool {
    let (_, number) = signed(text);
    let (whole, mut rest) = digits(number, u8::is_ascii_digit);
    let mut has_digits = !whole.is_empty();
    if let [b'.', fraction @ ..] = rest {
        let (fraction, behind) = digits(fraction, u8::is_ascii_digit);
        if fraction.is_empty() {
            return false;
        }
        (has_digits, rest) = (true, behind);
    }
    if let ([b'd' | b'D' | b'e' | b'E', power @ ..], true) = (rest, has_digits) {
        let power = match power {
            [b'+' | b'-', power @ ..] => power,
            _ => power,
        };
        rest = digits(power, u8::is_ascii_digit).1;
    }
    rest.iter().all(|it| is_space(*it))
}

/// The whole number at the start of a text, or 0. Base 0 means that `0x` and `0`
/// at its start tell the base.
pub(crate) fn to_long(text: &[u8], base: i32) -> i64 {
    let (is_negative, mut number) = signed(text);
    let base = match (base, behind_0x(number), number) {
        (0 | 16, Some(rest), _) => {
            number = rest;
            16
        }
        (0, None, [b'0', ..]) => 8,
        (0, None, _) => 10,
        (2..=36, _, _) => base.unsigned_abs(),
        _ => return 0,
    };
    let sign = if is_negative { -1 } else { 1 };
    let mut value = 0_i64;
    for byte in number {
        let Some(digit) = char::from(*byte).to_digit(base) else {
            break;
        };
        value = value.saturating_mul(base.into());
        value = value.saturating_add(i64::from(digit) * sign);
    }
    value
}

/// The same as an `int`.
// QUIRK(toint-drops-the-upper-half): seen in UZDoom 5.0.4.
pub(crate) fn to_int(text: &[u8], base: i32) -> i32 {
    #[expect(clippy::cast_possible_truncation, reason = "UZDoom does the same")]
    return to_long(text, base) as i32;
}

/// The number at the start of a text, or 0.
pub(crate) fn to_double(text: &[u8]) -> f64 {
    let (is_negative, number) = signed(text);
    let begins = |word: &[u8]| {
        let start = number.get(..word.len());
        start.is_some_and(|it| it.eq_ignore_ascii_case(word))
    };
    let value = if begins(b"inf") {
        f64::INFINITY
    } else if begins(b"nan") {
        f64::NAN
    } else {
        behind_0x(number)
            .and_then(hexadecimal)
            .unwrap_or_else(|| decimal(number))
    };
    if is_negative { -value } else { value }
}

/// The parts of a number before and behind the point, and the rest of the text.
fn parts(number: &[u8], is_digit: impl Fn(&u8) -> bool) -> (&[u8], &[u8], &[u8]) {
    let (whole, rest) = digits(number, &is_digit);
    match rest {
        [b'.', behind @ ..] => {
            let (fraction, rest) = digits(behind, is_digit);
            (whole, fraction, rest)
        }
        _ => (whole, &[], rest),
    }
}

/// The digits of a power with their sign, if there are any.
fn power(text: &[u8]) -> Option<&[u8]> {
    let sign = usize::from(matches!(text, [b'+' | b'-', ..]));
    let (digits, _) = digits(text.get(sign..)?, u8::is_ascii_digit);
    (!digits.is_empty()).then(|| text.get(..sign + digits.len()))?
}

fn decimal(number: &[u8]) -> f64 {
    let (whole, fraction, rest) = parts(number, u8::is_ascii_digit);
    let mut length = number.len() - rest.len();
    if whole.is_empty() && fraction.is_empty() {
        return 0.0;
    }
    if let [b'e' | b'E', rest @ ..] = rest
        && let Some(power) = power(rest)
    {
        length += 1 + power.len();
    }
    let number = number.get(..length).and_then(|it| str::from_utf8(it).ok());
    number.and_then(|it| it.parse().ok()).unwrap_or(0.0)
}

/// What is written behind `0x`, such as `1.8p3` for 12. Nothing without a digit.
fn hexadecimal(number: &[u8]) -> Option<f64> {
    let (whole, fraction, rest) = parts(number, u8::is_ascii_hexdigit);
    if whole.is_empty() && fraction.is_empty() {
        return None;
    }
    let (mut value, mut exponent) = (0_u64, 0_i64);
    for (index, byte) in whole.iter().chain(fraction).enumerate() {
        let digit = char::from(*byte).to_digit(16).unwrap_or(0);
        if value >> 58 == 0 {
            value = value << 4 | u64::from(digit);
        } else {
            // It only matters whether there is anything behind, for the rounding.
            value |= u64::from(digit != 0);
            exponent += 4;
        }
        exponent -= if index < whole.len() { 0 } else { 4 };
    }
    if let [b'p' | b'P', rest @ ..] = rest
        && let Some(power) = power(rest)
    {
        let power = to_power(power);
        exponent = exponent.saturating_add(power);
    }
    let exponent = exponent.clamp(-5000, 5000);
    #[expect(clippy::cast_precision_loss, reason = "the number is to be rounded")]
    let value = value as f64;
    let exponent = i32::try_from(exponent).unwrap_or(0);
    Some(libm::ldexp(value, exponent))
}

fn to_power(text: &[u8]) -> i64 {
    let (is_negative, digits) = signed(text);
    let add = |sum: i64, byte: &u8| {
        let sum = sum.saturating_mul(10);
        sum.saturating_add(i64::from(byte - b'0'))
    };
    let value = digits.iter().fold(0, add);
    if is_negative { -value } else { value }
}

#[cfg(test)]
mod tests;
