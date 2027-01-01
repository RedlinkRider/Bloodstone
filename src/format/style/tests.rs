use super::{Shown, fixed, hexadecimal, shortest, with_power};

fn check(style: fn(f64, usize) -> Shown, expected: &[(f64, usize, &str)]) {
    for (value, precision, expected) in expected {
        let shown = style(*value, *precision);
        let mut text = shown.digits;
        text.resize(text.len() + shown.zeros_behind, b'0');
        text.extend(shown.power.bytes());
        let found = String::from_utf8(text).unwrap();
        assert_eq!(found, *expected, "{value} with {precision}");
    }
}

#[test]
fn a_fixed_number_of_digits_stands_behind_the_point() {
    check(
        fixed,
        &[
            (2.5, 0, "3"),
            (9.995, 2, "9.99"),
            (-1.5, 1, "1.5"),
            (1.0 / 3.0, 20, "0.33333333333333331400"),
            (f64::NEG_INFINITY, 2, "Inf"),
        ],
    );
}

#[test]
fn a_power_follows_one_digit_and_a_fraction() {
    check(
        with_power,
        &[
            (123_456.789, 6, "1.234568e+05"),
            (123_456.789, 0, "1e+05"),
            (0.0, 2, "0.00e+00"),
            (99_999.5, 1, "1.0e+05"),
            (-1e-7, 3, "1.000e-07"),
            (1.0 / 3.0, 18, "3.333333333333333140e-01"),
            (2.5, 25, "2.5000000000000000000000000e+00"),
            (1e300, 1, "1.0e+300"),
            (f64::INFINITY, 1, "Inf"),
        ],
    );
}

#[test]
fn the_shortest_style_drops_zeros() {
    check(
        shortest,
        &[
            (123_456.789, 6, "123457"),
            (123_456.789, 3, "1.23e+05"),
            (1e20, 6, "1e+20"),
            (1e6, 6, "1e+06"),
            (100.0, 10, "100"),
            (1e-7, 6, "1e-07"),
            (0.0001, 6, "0.0001"),
            (0.00001, 6, "1e-05"),
            (0.0, 6, "0"),
            (2.5, 0, "3"),
            (99_999.5, 5, "1e+05"),
            (1.0 / 3.0, 20, "0.333333333333333314"),
        ],
    );
}

#[test]
fn a_precision_shortens_infinity() {
    check(
        shortest,
        &[
            (f64::NEG_INFINITY, 0, "I"),
            (f64::INFINITY, 1, "I"),
            (f64::INFINITY, 2, "In"),
            (f64::INFINITY, 6, "Inf"),
        ],
    );
}

#[test]
fn digits_can_have_base_16() {
    check(
        hexadecimal,
        &[
            (2.5, 6, "1.400000p+1"),
            (2.5, 0, "1p+1"),
            (1.968_75, 1, "2.0p+0"),
            (1.0 / 3.0, 13, "1.5555555555555p-2"),
            (2.5, 16, "1.4000000000000000p+1"),
            (0.0, 6, "0.000000p+0"),
            (1e-310, 6, "0.012689p-1022"),
            (f64::INFINITY, 6, "1.000000p+1024"),
        ],
    );
}

#[test]
fn zeros_are_only_counted() {
    for style in [fixed, with_power, hexadecimal] {
        let shown = style(1.5, usize::MAX);
        assert!(shown.digits.len() < 1000);
        assert!(shown.zeros_behind > usize::MAX - 1000);
    }
    assert_eq!(shortest(1.5, usize::MAX).digits, b"1.5");
}
