use std::hash::BuildHasher;

use rustc_hash::FxBuildHasher;

use super::{MAX_STEPS, Names};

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
fn ordinary_names_keep_the_fast_hashing() {
    let mut names = Names::default();
    for index in 0..50_000 {
        assert_eq!(names.add(&format!("Name{index}")).index(), index);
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
        .filter(|name| FxBuildHasher.hash_one(name.as_str()).is_multiple_of(1024))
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
