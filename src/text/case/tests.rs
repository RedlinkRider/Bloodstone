use super::*;

#[test]
fn letters_have_a_case() {
    let all = |case: Case| (-1..70_000).map(move |it| (it, case.of(it)));
    // As many as in UZDoom 5.0.4, and the same ones.
    for (case, count, sum) in [
        (Case::Upper, 716, 129_367_889_327),
        (Case::Lower, 715, 129_367_003_360),
    ] {
        let changed = all(case).filter(|(it, found)| it != found);
        let changed: Vec<_> = changed.collect();
        assert_eq!(changed.len(), count, "{case:?}");
        let weighed = changed
            .iter()
            .map(|(it, found)| i64::from(*it) * i64::from(*found));
        assert_eq!(weighed.sum::<i64>(), sum, "{case:?}");
    }
    for (small, capital) in [
        ('a', 'A'),
        ('é', 'É'),
        ('ß', 'ẞ'),
        ('ÿ', 'Ÿ'),
        ('σ', 'Σ'),
        ('ж', 'Ж'),
    ] {
        let [small, capital] = [small, capital].map(|it| u32::from(it).cast_signed());
        assert_eq!(Case::Upper.of(small), capital);
        assert_eq!(Case::Lower.of(capital), small);
        assert_eq!(Case::Upper.of(capital), capital);
        assert_eq!(Case::Lower.of(small), small);
    }
}

#[test]
fn texts_change_their_case() {
    let texts = [Case::Upper, Case::Lower].map(|case| {
        move |text: &[u8]| {
            let mut found = Vec::new();
            case.write(text, &mut found);
            assert_eq!(case.length(text), found.len());
            found
        }
    });
    let [upper, lower] = &texts;
    assert_eq!(upper("aßéñÿµ1\0".as_bytes()), "AẞÉÑŸµ1\0".as_bytes());
    assert_eq!(upper("σςжıi".as_bytes()), "ΣΣЖII".as_bytes());
    assert_eq!(lower("ÀÉŸẞΣЖİI😀".as_bytes()), "àéÿßσжii😀".as_bytes());
    assert_eq!(upper(b"\xe9\x80"), "É€".as_bytes());
    assert_eq!(lower(b""), b"");
}
