use super::{divide, order, power, remainder, shift_left, shift_right, shift_right_unsigned};

const MIN: i32 = i32::MIN;

// All expected values but those of the two crashes come from UZDoom 5.0.4.

#[test]
fn division_drops_the_fraction() {
    assert_eq!(
        [(7, 2), (-7, 2), (7, -2)].map(|(a, b)| divide(a, b)),
        [Some(3), Some(-3), Some(-3)]
    );
    assert_eq!(
        [(7, 2), (-7, 2), (7, -2)].map(|(a, b)| remainder(a, b)),
        [Some(1), Some(-1), Some(1)]
    );
    assert_eq!((divide(1, 0), remainder(1, 0)), (None, None));
    assert_eq!((divide(MIN, -1), remainder(MIN, -1)), (Some(MIN), Some(0)));
}

#[test]
fn powers_that_are_too_large_become_the_lowest_number() {
    for (left, right, expected) in [
        (3, 4, 81),
        (3, 0, 1),
        (0, 0, 1),
        (-2, 3, -8),
        (-2, 31, MIN),
        (-2, 32, MIN),
        (-2, 33, MIN),
        (2, 31, MIN),
        (46341, 2, MIN),
        (10, 10, MIN),
        (1, i32::MAX, 1),
        (-1, i32::MAX, -1),
        (3, -1, 0),
        (0, -1, MIN),
        (1, -5, 1),
        (-1, -5, -1),
        (-1, -4, 1),
    ] {
        assert_eq!(power(left, right), expected, "{left} ** {right}");
    }
}

#[test]
fn shifts_use_five_bits_of_the_distance() {
    assert_eq!([4, 33, -1].map(|by| shift_left(1, by)), [16, 2, MIN]);
    assert_eq!([1, 33].map(|by| shift_right(-8, by)), [-4, -4]);
    assert_eq!(
        [1, 33].map(|by| shift_right_unsigned(-8, by)),
        [2_147_483_644; 2]
    );
}

#[test]
fn the_order_is_a_number() {
    assert_eq!(
        [(1, 2), (2, 2), (MIN, i32::MAX), (3, 2)].map(|(a, b)| order(a, b)),
        [-1, 0, -1, 1]
    );
}
