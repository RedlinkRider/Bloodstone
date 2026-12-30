use super::{
    divide, order, order_unsigned, remainder, shift_left, shift_right, shift_right_unsigned,
};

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

#[test]
fn the_order_of_uint_has_no_negative_numbers() {
    let pairs = [(1, 2), (2, 2), (u32::MAX, 1)];
    assert_eq!(pairs.map(|(a, b)| order_unsigned(a, b)), [-1, 0, 1]);
}
