use super::{divide, is_like, order, remainder, to_int, to_uint};

// All expected values but the order come from UZDoom 5.0.4.

#[test]
fn a_remainder_has_the_sign_of_the_divisor() {
    let pairs = [
        (7.5, 2.0),
        (-7.5, 2.0),
        (7.5, -2.0),
        (-7.5, -2.0),
        (7.0, -2.5),
    ];
    let found = pairs.map(|(left, right)| remainder(left, right));
    assert_eq!(found, [1.5, 0.5, -0.5, -1.5, -0.5].map(Some));
    assert_eq!((remainder(1.0, 0.0), remainder(1.0, -0.0)), (None, None));
}

#[test]
fn division_by_0_has_no_result() {
    assert_eq!(divide(7.0, 2.0), Some(3.5));
    assert_eq!((divide(1.0, 0.0), divide(1.0, -0.0)), (None, None));
}

#[test]
fn numbers_are_alike_up_to_a_limit() {
    let found = [7.5, 7.500_015, 7.500_016, 7.499_985, f64::NAN].map(|it| is_like(7.5, it));
    assert_eq!(found, [true, true, false, true, false]);
}

#[test]
fn a_number_loses_its_fraction_and_has_to_fit() {
    for (value, expected) in [
        (1.9, 1),
        (-1.9, -1),
        (2_147_483_647.9, i32::MAX),
        (2_147_483_648.0, i32::MIN),
        (4_294_967_297.0, i32::MIN),
        (-1e10, i32::MIN),
        (f64::INFINITY, i32::MIN),
        (f64::NAN, i32::MIN),
    ] {
        assert_eq!(to_int(value), expected, "{value}");
    }
}

#[test]
fn the_order_is_a_number() {
    let found = [(1.0, 2.5), (2.5, 2.5), (3.0, 2.5)].map(|(left, right)| order(left, right));
    assert_eq!(found, [-1, 0, 1]);
}

#[test]
fn a_uint_keeps_the_lower_bits() {
    for (value, expected) in [
        (1.9, 1),
        (-0.5, 0),
        (-1.0, u32::MAX),
        (3_000_000_000.7, 3_000_000_000),
        (4_294_967_295.5, u32::MAX),
        (4_294_967_297.0, 1),
        (1e10, 1_410_065_408),
        (-3e9, 1_294_967_296),
        (9_223_372_036_854_775_807.0, 0),
        (1e300, 0),
        (f64::NEG_INFINITY, 0),
        (f64::NAN, 0),
    ] {
        assert_eq!(to_uint(value), expected, "{value}");
    }
}
