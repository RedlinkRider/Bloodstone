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

/// The same for `uint`.
pub(crate) const fn order_unsigned(left: u32, right: u32) -> i32 {
    (left > right) as i32 - (left < right) as i32
}

#[cfg(test)]
mod tests;
