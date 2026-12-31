use super::{divide, is_like, order, power, remainder, to_int, to_uint};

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
fn powers_with_endless_numbers_are_those_of_uzdoom() {
    const ENDLESS: f64 = f64::INFINITY;
    for (left, right, expected) in [
        (-2.0, 3.0, -8.0),
        (9.0, 0.5, 3.0),
        (10.0, 3.0, 1000.0),
        (3.0, 20.0, 3_486_784_401.0),
        (0.0, 0.0, 1.0),
        (0.0, -1.0, ENDLESS),
        (-1e300, 3.0, -ENDLESS),
        (1e-300, 2.0, 0.0),
        (f64::NAN, 0.0, 1.0),
        (ENDLESS, 0.0, 1.0),
        (ENDLESS, -1.0, 0.0),
        (2.0, ENDLESS, ENDLESS),
        (0.5, ENDLESS, 0.0),
        (2.0, -ENDLESS, 0.0),
    ] {
        assert_eq!(power(left, right), expected, "{left} ** {right}");
    }
    for (left, right) in [
        (-2.0, 0.5),
        (f64::NAN, 1.0),
        (1.0, f64::NAN),
        (1.0, ENDLESS),
        (-1.0, ENDLESS),
        (1.0, -ENDLESS),
    ] {
        assert!(power(left, right).is_nan(), "{left} ** {right}");
    }
    // Only the last digits differ from the 13780.612339822381 of UZDoom.
    let found = power(1.1, 100.0);
    assert!((found - 13_780.612_339_822).abs() < 1e-9, "{found}");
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
