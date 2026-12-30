//! How an `int` calculates, wherever plain Rust would differ from UZDoom 5.0.4
//! or could fail.

/// Division by 0 has no result.
// QUIRK(dividing-the-lowest-int-by--1): it crashes UZDoom 5.0.4 on common
// computers. Here it wraps around, as every other result that is too large.
pub(crate) const fn divide(left: i32, right: i32) -> Option<i32> {
    if right == 0 {
        return None;
    }
    Some(left.wrapping_div(right))
}

/// What is left of a division. It has the sign of `left`.
pub(crate) const fn remainder(left: i32, right: i32) -> Option<i32> {
    if right == 0 {
        return None;
    }
    Some(left.wrapping_rem(right))
}

/// `left ** right`
// QUIRK(powers-do-not-wrap-around): UZDoom calculates it with fractional
// numbers. A result that is too large, also from 0 with a negative exponent, becomes the lowest number and
// does not wrap around.
pub(crate) const fn power(left: i32, right: i32) -> i32 {
    if right >= 0 {
        return match left.checked_pow(right.cast_unsigned()) {
            Some(result) => result,
            None => i32::MIN,
        };
    }
    match left {
        0 => i32::MIN,
        1 => 1,
        -1 if right % 2 == 0 => 1,
        -1 => -1,
        // A fraction between -1 and 1
        _ => 0,
    }
}

// QUIRK(shifts-use-five-bits-of-the-distance): so shifting by 33 is shifting by
// 1. Seen in UZDoom 5.0.4.

pub(crate) const fn shift_left(left: i32, right: i32) -> i32 {
    left.wrapping_shl(right.cast_unsigned())
}

pub(crate) const fn shift_right(left: i32, right: i32) -> i32 {
    left.wrapping_shr(right.cast_unsigned())
}

/// Fills up with zeros, not with the sign.
pub(crate) const fn shift_right_unsigned(left: i32, right: i32) -> i32 {
    left.cast_unsigned()
        .wrapping_shr(right.cast_unsigned())
        .cast_signed()
}

/// -1, 0 or 1 if `left` is less, equal or greater.
pub(crate) const fn order(left: i32, right: i32) -> i32 {
    (left > right) as i32 - (left < right) as i32
}

#[cfg(test)]
mod tests;
