//! How a `double` calculates, wherever plain Rust would differ from UZDoom
//! 5.0.4 or could fail.

/// Division by 0 has no result.
pub(crate) fn divide(left: f64, right: f64) -> Option<f64> {
    (right != 0.0).then(|| left / right)
}

/// What is left of a division that rounds down. It has the sign of `right`.
// QUIRK(remainders-of-fractions-round-down): but not those of constants and of
// `int`. Seen in UZDoom 5.0.4.
pub(crate) fn remainder(left: f64, right: f64) -> Option<f64> {
    (right != 0.0).then(|| left - (left / right).floor() * right)
}

/// The same on every computer, unlike `f64::powf`.
// QUIRK(powers-of-1-without-a-number): seen in UZDoom 5.0.4.
pub(crate) fn power(left: f64, right: f64) -> f64 {
    if left.abs() == 1.0 && !right.is_finite() {
        return f64::NAN;
    }
    libm::pow(left, right)
}

/// Whether two numbers are nearly the same, as `~==` tells.
// QUIRK(nearly-equal-has-a-fixed-tolerance): it does not depend on their size.
// Seen in UZDoom 5.0.4.
pub(crate) fn is_like(left: f64, right: f64) -> bool {
    (left - right).abs() < 1.0 / 65536.0
}

/// -1, 0 or 1 if `left` is less, equal or greater.
// QUIRK(ordering-fractions): UZDoom 5.0.4 gives random results for `double`, so
// this follows `int`.
pub(crate) fn order(left: f64, right: f64) -> i32 {
    i32::from(left > right) - i32::from(left < right)
}

/// Drops the fraction.
// QUIRK(fractions-that-do-not-fit-become-the-lowest-int): so does what is not a
// number. Seen in UZDoom 5.0.4.
pub(crate) fn to_int(value: f64) -> i32 {
    if value > -2_147_483_649.0 && value < 2_147_483_648.0 {
        #[expect(clippy::cast_possible_truncation, reason = "it was checked to fit")]
        return value as i32;
    }
    i32::MIN
}

/// Drops the fraction, and all bits but the lower 32.
// QUIRK(a-fraction-becomes-a-uint-in-two-ways): this is one of them. Seen in
// UZDoom 5.0.4.
pub(crate) fn to_uint(value: f64) -> u32 {
    if value.abs() < 9_223_372_036_854_775_808.0 {
        #[expect(clippy::cast_possible_truncation, reason = "it was checked to fit")]
        let whole = value as i64;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "only the lower bits are wanted"
        )]
        return whole as u32;
    }
    0
}

#[cfg(test)]
mod tests;
