//! Numbers as text, with the same digits as in UZDoom.

mod style;
#[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
pub(crate) mod template;

/// How many digits are exact at least. Zeros stand for all behind them.
const LEAST_DIGITS: i32 = 18;

/// Writes a number with this many digits behind the point.
// QUIRK(a-number-in-a-text-has-19-digits-at-most): seen in UZDoom 5.0.4.
pub(crate) fn write_fixed(value: f64, decimals: usize, text: &mut Vec<u8>) {
    if value.is_nan() {
        text.extend(b"NaN");
        return;
    }
    if value.is_sign_negative() {
        text.push(b'-');
    }
    if value.is_infinite() {
        text.extend(b"Inf");
        return;
    }
    let value = value.abs();
    let (digits, count, before_point) = digits(value);
    let kept = before_point + i32::try_from(decimals).unwrap_or(i32::MAX - 400);
    let dropped = count - kept;
    let number = match u32::try_from(dropped) {
        // A half goes up, unlike in Rust.
        Ok(dropped) if kept >= 0 => {
            let unit = 10_u64.saturating_pow(dropped);
            digits.saturating_add(unit / 2) / unit
        }
        Ok(_) => 0,
        Err(_) => digits,
    };
    let mut number = number.to_string();
    let zeros = usize::try_from(-dropped).unwrap_or(0);
    number.extend(std::iter::repeat_n('0', zeros));
    let number = format!("{number:0>least$}", least = decimals.saturating_add(1));
    let (whole, fraction) = number
        .split_at_checked(number.len() - decimals)
        .unwrap_or_default();
    text.extend(whole.bytes());
    if decimals > 0 {
        text.push(b'.');
        text.extend(fraction.bytes());
    }
}

/// The digits of a number that are exact, how many they are, and how many of them
/// stand before the point. If that is negative, as many zeros come first behind it.
fn digits(value: f64) -> (u64, i32, i32) {
    // More than enough, so that the last ones may be wrong.
    let shown = format!("{value:.30e}");
    let (all, exponent) = shown.split_once('e').unwrap_or_default();
    let before_point = exponent.parse().unwrap_or(0) + 1;
    // One more if the power of two below the number has one less before the point.
    let power = i32::try_from(value.to_bits() >> 52).unwrap_or(0) - 1023;
    let of_power = (f64::from(power) * std::f64::consts::LOG10_2).floor() + 1.0;
    let count = LEAST_DIGITS + i32::from(f64::from(before_point) > of_power);
    let all: String = all.chars().filter(|it| *it != '.').collect();
    let (digits, rest) = all
        .split_at_checked(usize::try_from(count).unwrap_or(0))
        .unwrap_or_default();
    let digits: u64 = digits.parse().unwrap_or(0);
    // What is left is dropped towards the nearest `double`.
    #[expect(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the nearest one is wanted, which is a positive whole number"
    )]
    let nearest = digits as f64 as u64;
    let goes_up = nearest > digits && rest.bytes().any(|it| it != b'0');
    (digits + u64::from(goes_up), count, before_point)
}

#[cfg(test)]
mod tests;
