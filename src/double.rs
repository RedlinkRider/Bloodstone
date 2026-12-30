//! How a `double` calculates, wherever plain Rust would differ from UZDoom
//! 5.0.4 or could fail.

/// Division by 0 has no result.
pub(crate) fn divide(left: f64, right: f64) -> Option<f64> {
    (right != 0.0).then(|| left / right)
}

/// What is left of a division that rounds down. It has the sign of `right`.
pub(crate) fn remainder(left: f64, right: f64) -> Option<f64> {
    (right != 0.0).then(|| left - (left / right).floor() * right)
}

/// Whether two numbers are nearly the same, as `~==` tells.
pub(crate) fn is_like(left: f64, right: f64) -> bool {
    (left - right).abs() < 1.0 / 65536.0
}

/// -1, 0 or 1 if `left` is less, equal or greater.
// UZDoom 5.0.4 gives random results for `double`, so this follows `int`.
pub(crate) fn order(left: f64, right: f64) -> i32 {
    i32::from(left > right) - i32::from(left < right)
}

/// Drops the fraction.
// QUIRK: what does not fit an `int` becomes the lowest one.
pub(crate) fn to_int(value: f64) -> i32 {
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        #[expect(clippy::cast_possible_truncation, reason = "it was checked to fit")]
        return value as i32;
    }
    i32::MIN
}

#[cfg(test)]
mod tests;
