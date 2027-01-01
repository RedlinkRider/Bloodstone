use super::{Mistake, Value, write};

use Value::{Double, Int, Object, Text};

fn filled(format: &str, values: &[Value<'_>]) -> Result<Vec<u8>, Mistake> {
    let mut text = Vec::new();
    write(format.as_bytes(), values, 10_000, &mut text).map(|()| text)
}

fn check(expected: &[(&str, &[Value<'_>], &str)]) {
    for (format, values, expected) in expected {
        let found = filled(format, values).map(|it| String::from_utf8(it).unwrap());
        assert_eq!(found.as_deref(), Ok(*expected), "{format} with {values:?}");
    }
}

fn mistake(format: &str, values: &[Value<'_>]) -> String {
    match filled(format, values) {
        Err(Mistake::InScript(message)) => message,
        other => panic!("{format} gives {other:?}"),
    }
}

#[test]
fn whole_numbers() {
    check(&[
        ("%d", &[Int(i32::MIN)], "-2147483648"),
        ("%+d|%+d", &[Int(42), Int(-42)], "+42|-42"),
        ("% d|%+ d|% +d", &[Int(4), Int(4), Int(4)], " 4| 4| 4"),
        ("%05d|%-5d|%5d|", &[Int(42); 3], "00042|42   |   42|"),
        ("%.3d|%05.3d|%+05d", &[Int(42); 3], "042|0042|+0042"),
        (
            "%u|%x|%o|%i",
            &[Int(-1); 4],
            "4294967295|ffffffff|37777777777|-1",
        ),
        ("%#x|%#X|%#x", &[Int(255), Int(255), Int(0)], "0xff|0XFF|0"),
        ("%#o|%#B|%B", &[Int(8), Int(5), Int(5)], "010|0B101|101"),
        ("%08x|%#08x|%.4x", &[Int(255); 3], "000000ff|0x0000ff|00ff"),
        ("%06.3x|%.0x|%.0d", &[Int(255), Int(0), Int(0)], "0000ff||0"),
        ("%.0x", &[Int(255)], "ff"),
        ("%d %d", &[Double(2.9), Double(-2.9)], "2 -2"),
        ("%d %x", &[Double(f64::INFINITY); 2], "-2147483648 80000000"),
    ]);
}

#[test]
fn fractions() {
    let d = Double(123_456.789);
    check(&[
        ("%f|%.0f|%.2f", &[d; 3], "123456.789000|123457|123456.79"),
        (
            "%e|%E|%g|%a",
            &[d, d, d, Double(-2.5)],
            "1.234568e+05|1.234568E+05|123457|-0x1.400000p+1",
        ),
        ("%A|%G", &[Double(2.5), Double(1e-7)], "0x1.400000P+1|1E-07"),
        (
            "%+.1f|% .1f|%08.1f",
            &[Double(2.5), Double(2.5), Double(-2.5)],
            "+2.5| 2.5|-00002.5",
        ),
        ("%-8.1f|%+08.1f", &[Double(2.5); 2], "2.5     |+00002.5"),
        ("%F|%8F|%.2F", &[d; 3], "F|F|F"),
        ("%.1f", &[Double(-0.0)], "-0.0"),
        ("%f", &[Double(-f64::NAN)], "NaN"),
        ("%.600f", &[Double(f64::INFINITY)], "Inf"),
        (
            "%f|%.1g",
            &[Int(3), Double(f64::NEG_INFINITY)],
            "3.000000|-I",
        ),
    ]);
}

#[test]
fn texts_and_characters() {
    check(&[
        ("%5s|%-5s|%05s", &[Text(b"ab"); 3], "   ab|ab   |000ab"),
        ("%.0s|%.2s|%.9s|%5.1s", &[Text(b"abc"); 4], "|ab|abc|    a"),
        ("%+s|% 5s|%#s", &[Text(b"q"); 3], "q|    q|q"),
        (
            "%5c|%-3c|%03c",
            &[Int(65), Int(66), Int(67)],
            "    A|B  |00C",
        ),
        (
            "%c%c%c",
            &[Int(233), Int(0), Int(0x11_0000)],
            "\u{e9}\0\u{fffd}",
        ),
    ]);
    let bytes = filled("%c%c", &[Int(-5), Int(-128)]);
    assert_eq!(bytes, Ok(vec![251, 128]));
    let strange = filled("%c%c", &[Int(-129), Int(0xD800)]);
    assert_eq!(strange, Ok(b"\xEF\xBF\xBD\xED\xA0\x80".to_vec()));
    // Bytes that are no character stay as they are.
    assert_eq!(filled("%s", &[Text(&[0xFF])]), Ok(vec![0xFF]));
}

#[test]
fn objects() {
    check(&[
        (
            "%p|%#p",
            &[Object(0xAB); 2],
            "00000000000000AB|0X00000000000000AB",
        ),
        (
            "%p|%5p|%#p",
            &[Object(0); 3],
            "0000000000000000|0000000000000000|0000000000000000",
        ),
    ]);
}

#[test]
fn objects_get_no_zeros_for_their_width() {
    check(&[("%020p|", &[Object(0)], "    0000000000000000|")]);
}

#[test]
fn a_place_can_choose_its_value() {
    let values = &[Int(42), Int(7)];
    check(&[
        ("%2$5d|%1$-5d|%1$d", values, "    7|42   |42"),
        ("%2$s %1$d", &[Int(42), Text(b"q")], "q 42"),
        ("%01$d %+1$d", values, "42 42"),
        ("%1$2$d", values, "7"),
        ("%1$q %d|%q %1$d", &[Int(6)], "%q 6|%q 6"),
    ]);
    for format in ["%1$d %d", "%d %1$d"] {
        let message = mistake(format, values);
        assert!(message.contains("either all"), "{message}");
    }
    for number in ["0", "3", "-1", "", "+ 1", "99999999999999999999"] {
        let message = mistake(&format!("%{number}$d"), values);
        let expected = format!("the format asks for value `{number}`, but has 2");
        assert_eq!(message, expected);
    }
}

#[test]
fn a_mistake_shows_only_a_part_of_a_long_number() {
    let message = mistake(&format!("%{}$d", "0".repeat(5000)), &[Int(1)]);
    assert!(message.len() < 200, "{message}");
}

#[test]
fn a_value_can_tell_the_width() {
    check(&[
        ("%*d|%0*d", &[Int(5), Int(42), Int(4), Int(7)], "   42|0007"),
        (
            "%*.1f %d",
            &[Double(8.7), Double(2.5), Int(42)],
            "     2.5 42",
        ),
        ("%1$*d", &[Int(6), Int(42)], "    42"),
        ("%*d", &[Int(-5), Int(42)], "42"),
        ("%-*d|", &[Int(5), Int(42)], "%-*d|"),
    ]);
}

#[test]
fn other_places_stay_or_end_the_text() {
    check(&[
        ("", &[], ""),
        ("%%d%%%d%%", &[Int(42)], "%d%42%"),
        ("100%", &[], "100"),
        ("a%5", &[], "a"),
        ("%b %n %'d", &[], "%b %n %'d"),
        ("%5% %d", &[Int(42)], "%5% 42"),
        ("%l %ld|%  d", &[Int(42)], "%l %ld|%  d"),
        ("%.2.3f|%0-5d|%5+d", &[Int(4); 3], ".3f|-5d|+d"),
        ("%d", &[Int(1), Int(2)], "1"),
    ]);
}

#[test]
fn every_place_needs_a_value_of_its_kind() {
    let text = Text(b"5");
    for (format, value, needed) in [
        ("%s", Int(5), "`%s` in the format needs a text as value 1"),
        (
            "%s",
            Object(0),
            "`%s` in the format needs a text as value 1",
        ),
        (
            "%p",
            Int(5),
            "`%p` in the format needs an object as value 1",
        ),
        ("%d", text, "`%d` in the format needs a number as value 1"),
        ("%c", text, "`%c` in the format needs a number as value 1"),
        (
            "%x",
            Object(0),
            "`%x` in the format needs a number as value 1",
        ),
        ("%f", text, "`%f` in the format needs a number as value 1"),
        ("%F", text, "`%F` in the format needs a number as value 1"),
        ("%*d", text, "`%d` in the format needs a number as value 1"),
    ] {
        assert_eq!(mistake(format, &[value]), needed);
    }
    let message = mistake("%d %d", &[Int(1)]);
    assert_eq!(message, "the format needs more values than 1");
}

#[test]
fn a_text_has_a_limit() {
    let fill = |format: &str, value, most| {
        let mut text = Vec::new();
        let result = write(format.as_bytes(), &[value], most, &mut text);
        assert!(text.capacity() <= 2 * most.max(8), "{format}");
        result
    };
    assert_eq!(fill("%5d%%", Int(1), 6), Ok(()));
    assert_eq!(fill("%5d%%", Int(1), 5), Err(Mistake::TooLong));
    for format in [
        "%999999999d",
        "%.999999999f",
        "%.99999999999999999999x",
        "%-999999999s.",
    ] {
        let value = if format.contains('s') {
            Text(b"a")
        } else {
            Int(1)
        };
        assert_eq!(fill(format, value, 1000), Err(Mistake::TooLong), "{format}");
    }
}
