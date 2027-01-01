use std::sync::Arc;

use super::super::texts::Texts;
use super::*;
use crate::bytecode::{MAX_REGISTERS, Register};
use crate::text::Joined;

/// What has the texts 1 to 4 and the name `Imp`, whose number is 1.
fn shared() -> Shared {
    let mut names = Names::default();
    names.add("Imp");
    let constants: [&[u8]; 5] = [b"", b"IMP", b"Baron", b"none", b"bARON"];
    Shared {
        instructions_left: 1000,
        texts: Texts::new(Arc::new(constants.map(Into::into).into())),
        names: SessionNames::new(Arc::new(names)),
        max_memory: 1000,
        ..Shared::default()
    }
}

#[test]
fn texts_become_names_and_back() {
    let mut shared = shared();
    let names = [0, 1, 2, 3, 4, 2].map(|it| shared.name_of_text(it).unwrap().unwrap());
    assert_eq!(names, [0, 1, 2, 0, 2, 2]);

    let spelled = [0, 1, 2, 3].map(|it| shared.names.get(it).to_vec());
    assert_eq!(spelled, [&b"None"[..], b"Imp", b"Baron", b""]);
    let text = shared.text_of_name(2).unwrap().unwrap();
    assert_eq!(shared.texts.get(text), b"Baron");
}

#[test]
fn only_new_names_take_memory() {
    let mut shared = shared();
    for known in [0, 1, 3] {
        shared.name_of_text(known).unwrap();
    }
    assert_eq!(shared.names.bytes(), 0);

    let available = shared.available();
    shared.name_of_text(2).unwrap();
    let bytes = shared.names.bytes();
    assert_eq!(bytes, "Baron".len() + NAME_BYTES);
    assert_eq!(shared.available(), available - bytes);
    shared.name_of_text(4).unwrap();
    assert_eq!(shared.names.bytes(), bytes);

    let mut shared = self::shared();
    shared.max_memory = NAME_BYTES;
    assert_eq!(shared.name_of_text(2), Err(Stop::Memory));
    assert_eq!(shared.name_of_text(1), Ok(Some(1)));
    shared.max_memory = 0;
    assert_eq!(shared.text_of_name(1), Err(Stop::Memory));
}

#[test]
fn names_count_as_work() {
    let mut shared = shared();
    shared.instructions_left = 20;
    assert_eq!(shared.name_of_text(1), Ok(Some(1)));
    assert_eq!(shared.name_of_text(1), Err(Stop::Instructions));
    assert_eq!(shared.text_of_name(1), Err(Stop::Instructions));
}

#[test]
fn unused_texts_are_freed_for_a_name() {
    let mut shared = shared();
    let text = shared.text_of_name(1).unwrap().unwrap();
    assert!(shared.texts.has_new());
    shared.max_memory = shared.texts.bytes() + NAME_BYTES;
    assert_eq!(shared.name_of_text(2), Ok(None));
    assert_eq!(shared.text_of_name(1).unwrap(), Some(text + 1));
}

#[test]
fn joined_names_need_room() {
    let mut shared = shared();
    let registers = [1; MAX_REGISTERS];
    let twice = [(Register(0), Joined::Name); 2];
    let joined = shared.join(&registers, twice).unwrap().unwrap();
    assert_eq!(shared.texts.get(joined), b"ImpImp");

    let mut shared = self::shared();
    shared.join(&registers, twice).unwrap();
    let bytes = shared.texts.bytes();
    for (memory, has_room) in [(bytes, true), (bytes - 1, false)] {
        let mut shared = self::shared();
        shared.max_memory = memory;
        assert_eq!(shared.join(&registers, twice).is_ok(), has_room);
    }
}
