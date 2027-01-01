use std::hash::BuildHasher;

use rustc_hash::FxBuildHasher;

use super::{MAX_STEPS, NameValue, Names};

/// The most names that a search in this table can pass.
fn longest_search(names: &Names) -> usize {
    let entries = names.entries.iter();
    entries.map(|it| names.search(&it.text).1).max().unwrap()
}

#[test]
fn names_are_the_same_in_any_case() {
    let mut names = Names::default();

    let attack = names.add("Attack");
    let hurt = names.add("hurt");

    assert_ne!(attack, hurt);
    assert_eq!(names.add("ATTACK"), attack);
    assert_eq!(names.find("aTTaCK"), Some(attack));
    assert_eq!(names.find("Hurt"), Some(hurt));
    assert_eq!(names.find("Heal"), None);
    assert_eq!(Names::default().find("Attack"), None);
}

#[test]
fn a_name_keeps_its_first_spelling() {
    let mut names = Names::default();
    let imp = names.add("Imp");
    let broken = names.add(b"\xC3");
    names.add("IMP");

    assert_eq!(names.count(), 2);
    assert_eq!(names.text(imp), Some(&b"Imp"[..]));
    assert_eq!(names.text(broken), Some(&b"\xC3"[..]));
    // Only the letters A to Z are the same in any case.
    assert_eq!(names.find("\u{E9}"), names.find("missing"));
    names.add("\u{E9}");
    assert_eq!(names.find("\u{C9}"), None);
}

#[test]
fn no_name_has_the_number_0() {
    let mut names = Names::default();
    let value = NameValue::of(names.add("Imp"));
    assert_eq!(value, NameValue(1));
    assert_eq!(value.id(), names.find("imp"));
    assert_eq!(NameValue::NONE.id(), None);
    assert!(NameValue::is_none(b"nONE"));
    assert!(!NameValue::is_none(b""));
}

#[test]
fn ordinary_names_keep_the_fast_hashing() {
    let mut names = Names::default();
    for index in 0..50_000 {
        assert_eq!(names.add(format!("Name{index}")).index(), index);
    }

    assert!(names.keyed.is_none());
    assert!(longest_search(&names) < MAX_STEPS / 2);
    assert_eq!(names.find("name49999").unwrap().index(), 49_999);
}

/// Names chosen as an attacker would: they all belong in one place, whatever
/// the size of the table up to 1024.
#[test]
fn hostile_names_cannot_make_searches_long() {
    let hostile: Vec<_> = (0_u32..)
        .map(|index| format!("x{index}"))
        .filter(|name| FxBuildHasher.hash_one(name.as_bytes()).is_multiple_of(1024))
        .take(500)
        .collect();
    let mut names = Names::default();

    for (index, name) in hostile.iter().enumerate() {
        assert_eq!(names.add(name).index(), index);
        // Changing the hashing loses no name.
        assert_eq!(names.find(&hostile[0]).unwrap().index(), 0);
    }

    assert!(names.keyed.is_some());
    assert!(longest_search(&names) <= MAX_STEPS);
    for (index, name) in hostile.iter().enumerate() {
        assert_eq!(names.add(name).index(), index);
    }
}
