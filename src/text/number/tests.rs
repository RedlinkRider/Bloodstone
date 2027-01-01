use super::*;

// All results were seen in UZDoom 5.0.4.

#[test]
fn whole_numbers_are_recognized() {
    for (text, expected) in [
        ("0", true),
        ("99999999999", true),
        ("-5", true),
        ("+5", true),
        ("0x1F", true),
        ("0X1f", true),
        ("010", true),
        (" 7 ", true),
        ("\t\r\n7\u{b}\u{c}", true),
        ("", false),
        (" ", false),
        ("-", false),
        ("0x", false),
        ("0xg", false),
        ("08", false),
        ("018", false),
        ("1e3", false),
        ("12a", false),
        ("5.", false),
        (" 0", false),
        ("-0", false),
        ("- 5", false),
        ("1 2", false),
    ] {
        assert_eq!(is_int(text.as_bytes()), expected, "{text:?}");
    }
}

#[test]
fn fractions_are_recognized() {
    for (text, expected) in [
        ("", true),
        (" ", true),
        ("-", true),
        ("-5", true),
        ("1e3", true),
        ("1e", true),
        ("1d-2", true),
        ("+.5e-1", true),
        (" 7 ", true),
        ("12.25", true),
        ("0x1F", false),
        ("1.5x", false),
        ("inf", false),
        ("nan", false),
        (".", false),
        ("5.", false),
        ("e5", false),
        ("1e3.5", false),
    ] {
        assert_eq!(is_double(text.as_bytes()), expected, "{text:?}");
    }
}

#[test]
fn whole_numbers_are_read() {
    for (text, base, expected) in [
        ("12abc", 0, 12),
        ("99999999999", 0, 1_215_752_191),
        ("-99999999999", 0, -1_215_752_191),
        ("99999999999999999999", 0, -1),
        ("-99999999999999999999", 0, 0),
        ("0x1F", 0, 31),
        ("-0x1F", 16, -31),
        ("0x1F", 10, 0),
        ("0xg", 0, 0),
        ("0x", 16, 0),
        ("1F", 16, 31),
        ("010", 0, 8),
        ("010", 10, 10),
        ("08", 0, 0),
        ("10", 2, 2),
        (" 7 ", 0, 7),
        ("zZ", 36, 1295),
        ("5", 1, 0),
        ("5", 37, 0),
        ("5", -1, 0),
        ("1e3", 0, 1),
        ("+5", 0, 5),
        ("- 5", 0, 0),
        ("", 0, 0),
    ] {
        assert_eq!(to_int(text.as_bytes(), base), expected, "{text:?} {base}");
    }
}

#[test]
fn fractions_are_read() {
    for (text, expected) in [
        ("12abc", 12.0),
        ("1e3", 1000.0),
        ("1e", 1.0),
        ("1e+", 1.0),
        ("-1.5e-1x", -0.15),
        ("1.5x", 1.5),
        (" +.5", 0.5),
        ("", 0.0),
        (".", 0.0),
        ("x", 0.0),
        ("5.", 5.0),
        ("1d3", 1.0),
        ("0.1", 0.1),
        ("1e999", f64::INFINITY),
        ("-inf", f64::NEG_INFINITY),
        ("Infinity", f64::INFINITY),
        ("infx", f64::INFINITY),
        ("0x1F", 31.0),
        ("-0x.8", -0.5),
        ("0x1.8p3", 12.0),
        ("0x10p-1", 8.0),
        ("0x1p", 1.0),
        ("0x1P+2", 4.0),
        ("0x", 0.0),
        ("0xg", 0.0),
        ("0x1p99999999999999999999", f64::INFINITY),
        ("0x1p-99999999999999999999", 0.0),
        ("0x1p18446744073709551617", f64::INFINITY),
        ("0x.1p-9223372036854775807", 0.0),
        ("0x20000000000001", 9_007_199_254_740_992.0),
        ("0x200000000000010001", 590_295_810_358_705_782_784.0),
        ("0x1000000000000000000", 4_722_366_482_869_645_213_696.0),
    ] {
        let found = to_double(text.as_bytes());
        assert_eq!(
            found.to_bits(),
            expected.to_bits(),
            "{text:?} gives {found}"
        );
    }
    assert!(to_double(b"nan").is_nan());
}
