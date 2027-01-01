use super::*;

/// All texts of up to seven letters that are `a` or `b`.
fn all() -> impl Iterator<Item = Vec<u8>> {
    (0..8).flat_map(|length| {
        let text = move |bits: u32| (0..length).map(move |it| b'a' + (bits >> it & 1) as u8);
        (0..1 << length).map(move |bits| text(bits).collect())
    })
}

#[test]
fn the_results_are_those_of_comparing_everywhere() {
    for text in all() {
        for pattern in all().filter(|it| it.len() < 5) {
            let starts = || (0..=text.len()).filter(|it| text[*it..].starts_with(&pattern));
            let last = starts().next_back().map(|it| it + pattern.len());
            assert_eq!(last_end(&text, &pattern), last, "{text:?} {pattern:?}");
            for from in 0..text.len() {
                let first = starts().find(|it| *it >= from);
                let found = first_start(&text, &pattern, from);
                assert_eq!(found, first, "{text:?} {pattern:?} {from}");
            }
        }
    }
}

#[test]
fn matches_are_replaced() {
    for text in all().map(|it| String::from_utf8(it).unwrap()) {
        for pattern in all().filter(|it| (1..5).contains(&it.len())) {
            let pattern = String::from_utf8(pattern).unwrap();
            for with in ["", "a", "aba"] {
                let expected = text.replace(&pattern, with);
                let [text, pattern, with] = [&text, &pattern, with].map(str::as_bytes);
                let mut found = Vec::new();
                match Replaced::new(text, pattern, with) {
                    Some(it) => {
                        it.write(&mut found);
                        assert_eq!(found.len(), it.length);
                    }
                    None => found.extend(text),
                }
                assert_eq!(found, expected.as_bytes(), "{text:?} {pattern:?}");
            }
        }
    }
    assert!(Replaced::new(b"ab", b"", b"c").is_none());
}

#[test]
fn nothing_is_found_behind_the_end() {
    assert_eq!(first_start(b"", b"", 0), Some(0));
    assert_eq!(first_start(b"", b"a", 0), None);
    for from in [3, 4, usize::MAX] {
        assert_eq!(first_start(b"abc", b"", from), None);
        assert_eq!(first_start(b"abc", b"c", from), None);
    }
}

// Comparing at every position would take days.
#[test]
fn a_hostile_pattern_is_found_quickly() {
    let text = vec![b'a'; 2_000_000];
    let mut pattern = vec![b'a'; 1_000_000];
    pattern.push(b'b');
    assert_eq!(first_start(&text, &pattern, 0), None);
    assert_eq!(last_end(&text, &pattern), None);
}
