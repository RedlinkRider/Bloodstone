use super::write_fixed;

fn fixed(value: f64, decimals: usize) -> String {
    let mut text = b"<".to_vec();
    write_fixed(value, decimals, &mut text);
    String::from_utf8(text).unwrap().split_off(1)
}

#[test]
fn fractions_have_as_many_digits_as_asked_for() {
    for (value, expected) in [
        (0.0, "0.00000"),
        (-0.0, "-0.00000"),
        (1.0, "1.00000"),
        (-2.5, "-2.50000"),
        (1.0 / 3.0, "0.33333"),
        (2.0 / 3.0, "0.66667"),
        (123_456_789.123_456, "123456789.12346"),
        (0.000_001, "0.00000"),
        (-0.000_001, "-0.00000"),
        (0.000_004_999, "0.00000"),
        (0.000_005, "0.00001"),
        (0.000_015, "0.00002"),
        (0.999_996, "1.00000"),
        (99.999_996, "100.00000"),
        (1e-300, "0.00000"),
        (5e-324, "0.00000"),
        (f64::INFINITY, "Inf"),
        (f64::NEG_INFINITY, "-Inf"),
        (f64::NAN, "NaN"),
        (-f64::NAN, "NaN"),
    ] {
        assert_eq!(fixed(value, 5), expected, "{value:?}");
    }
}

#[test]
fn a_half_goes_up() {
    assert_eq!(fixed(1.0 / 64.0, 5), "0.01563");
    assert_eq!(fixed(3.0 / 64.0, 5), "0.04688");
    assert_eq!(fixed(5.0 / 128.0, 5), "0.03906");
    assert_eq!(fixed(0.5, 0), "1");
    assert_eq!(fixed(2.5, 0), "3");
    assert_eq!(fixed(0.25, 0), "0");
}

#[test]
fn zeros_follow_the_exact_digits() {
    assert_eq!(fixed(1e15 / 7.0, 5), "142857142857142.84400");
    assert_eq!(fixed(1e22, 5), "10000000000000000000000.00000");
    let large = fixed(1e300, 5);
    assert_eq!(large.len(), 301 + 6);
    assert!(large.starts_with("10000000000000000520000"), "{large}");
    assert_eq!(fixed(f64::MAX, 0).len(), 309);
    assert_eq!(fixed(0.0, 20), format!("0.{}", "0".repeat(20)));
}
