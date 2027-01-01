//! The styles in which a format can show a number.

use super::{digits, write_fixed};

/// Behind this many digits, each `double` has only zeros.
const MOST_DIGITS: usize = 400;

/// A value before it gets its width. Zeros are only counted, as a script can ask for
/// billions of them.
#[derive(Debug, Default, Eq, PartialEq)]
pub(super) struct Shown {
    /// The sign and what tells the base.
    pub(super) lead: String,
    pub(super) zeros: usize,
    pub(super) digits: Vec<u8>,
    pub(super) zeros_behind: usize,
    /// The power that the number before it is multiplied with.
    pub(super) power: String,
}

impl Shown {
    pub(super) fn new(digits: impl Into<Vec<u8>>) -> Self {
        Self {
            digits: digits.into(),
            ..Self::default()
        }
    }
}

/// Like 1234.5. This and all other styles leave out the sign.
pub(super) fn fixed(value: f64, decimals: usize) -> Shown {
    let mut shown = Shown::default();
    let exact = decimals.min(MOST_DIGITS);
    write_fixed(value.abs(), exact, &mut shown.digits);
    if value.is_finite() {
        shown.zeros_behind = decimals - exact;
    }
    shown
}

/// Like 1.2345e+03.
pub(super) fn with_power(value: f64, decimals: usize) -> Shown {
    if !value.is_finite() {
        return fixed(value, 0);
    }
    let (digits, before_point) = rounded(value.abs(), decimals.saturating_add(1));
    let zeros = decimals.saturating_sub(digits.len() - 1);
    behind_first(&digits, before_point, decimals > 0, zeros)
}

/// Like one of the others, whichever is shorter, without zeros at the end.
pub(super) fn shortest(value: f64, most: usize) -> Shown {
    let most = most.max(1);
    if !value.is_finite() {
        // QUIRK(a-precision-shortens-infinity): seen in UZDoom 5.0.4.
        let mut shown = fixed(value, 0);
        shown.digits.truncate(most);
        return shown;
    }
    let (digits, before_point) = rounded(value.abs(), most);
    let most = i32::try_from(most).unwrap_or(i32::MAX);
    if before_point <= -4 || before_point > most {
        return behind_first(&digits, before_point, digits.len() > 1, 0);
    }
    let zeros = |count: i32| "0".repeat(usize::try_from(count).unwrap_or(0));
    let length = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    let digits = zeros(1 - before_point) + &digits + &zeros(before_point - length);
    let point = usize::try_from(before_point.max(1)).unwrap_or(1);
    let (whole, fraction) = digits.split_at_checked(point).unwrap_or((&digits, ""));
    Shown::new(match fraction {
        "" => whole.to_owned(),
        _ => format!("{whole}.{fraction}"),
    })
}

/// Like 1.8p+3 for 12, with digits of base 16.
pub(super) fn hexadecimal(value: f64, decimals: usize) -> Shown {
    let bits = value.to_bits();
    let (mut fraction, power) = (bits & ((1 << 52) - 1), bits >> 52 & 0x7FF);
    let power = i32::try_from(power).unwrap_or(0);
    let power = match (power, fraction) {
        (0, 0) => 0,
        (0, _) => -1022,
        // QUIRK(infinity-in-base-16-is-a-number): and so is what is no number. Seen in
        // UZDoom 5.0.4.
        _ => {
            fraction |= 1 << 52;
            power - 1023
        }
    };
    let exact = decimals.min(13);
    // Half of the last digit that is left.
    let half = match exact {
        13 => 0,
        _ => 1_u64 << (51 - 4 * exact),
    };
    let number = (fraction + half) >> (52 - 4 * exact);
    let digits = format!("{number:0>width$x}", width = exact + 1);
    let (whole, fraction) = digits.split_at_checked(1).unwrap_or_default();
    Shown {
        digits: match decimals {
            0 => whole.into(),
            _ => format!("{whole}.{fraction}").into(),
        },
        zeros_behind: decimals - exact,
        power: format!("p{power:+}"),
        ..Shown::default()
    }
}

/// Digits with a point behind the first one, unless it is left out.
fn behind_first(digits: &str, before_point: i32, has_point: bool, zeros_behind: usize) -> Shown {
    let (whole, fraction) = digits.split_at_checked(1).unwrap_or_default();
    let point = if has_point { "." } else { "" };
    let power = before_point - 1;
    let sign = if power < 0 { '-' } else { '+' };
    Shown {
        digits: format!("{whole}{point}{fraction}").into(),
        zeros_behind,
        power: format!("e{sign}{:02}", power.unsigned_abs()),
        ..Shown::default()
    }
}

/// Up to this many digits of a number, without zeros at the end, and how many of
/// them stand before the point.
fn rounded(value: f64, most: usize) -> (String, i32) {
    if value == 0.0 {
        return ("0".to_owned(), 1);
    }
    let (mut digits, count, mut before_point) = digits(value);
    let dropped = usize::try_from(count).unwrap_or(0).saturating_sub(most);
    if dropped > 0 {
        // A half goes up, unlike in Rust.
        let unit = 10_u64.saturating_pow(u32::try_from(dropped).unwrap_or(u32::MAX));
        digits = digits.saturating_add(unit / 2) / unit;
    }
    let digits = digits.to_string();
    if dropped > 0 && digits.len() > most {
        before_point += 1;
    }
    let digits = digits.trim_end_matches('0').to_owned();
    (digits, before_point)
}

#[cfg(test)]
mod tests;
