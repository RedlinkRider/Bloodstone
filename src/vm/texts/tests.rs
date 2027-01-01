use std::sync::Arc;

use super::super::run::int_to_bits;
use super::*;
use crate::bytecode::MAX_REGISTERS;
use crate::text::TextFunction;
use crate::types::ClassId;

const R0: Register = Register(0);
const R1: Register = Register(1);

/// What has the constants 1 and 2.
fn shared() -> Shared {
    let constants: [&[u8]; 3] = [b"", b"one", b"two"];
    Shared {
        instructions_left: 1000,
        texts: Texts::new(Arc::new(constants.map(Into::into).into())),
        max_memory: 1000,
        ..Shared::default()
    }
}

fn window(values: &[u64]) -> Window {
    let mut window = [0; MAX_REGISTERS];
    window[..values.len()].copy_from_slice(values);
    window
}

/// Joins the texts with these numbers, without freeing any.
fn join(shared: &mut Shared, left: (u32, Joined), right: (u32, Joined)) -> Result<u32, Stop> {
    let registers = window(&[left.0.into(), right.0.into()]);
    // As if it had just been looked for unused ones.
    shared.texts.has_new = false;
    let number = shared.join(&registers, [(R0, left.1), (R1, right.1)])?;
    Ok(number.expect("nothing is new"))
}

const fn old(number: u32) -> (u32, Joined) {
    (number, Joined::Text)
}

const fn new(number: u32) -> (u32, Joined) {
    (number, Joined::NewText)
}

#[test]
fn texts_are_joined_and_stay_as_they_were() {
    let mut shared = shared();
    let first = join(&mut shared, old(1), old(2)).unwrap();
    let second = join(&mut shared, old(first), old(1)).unwrap();
    let third = join(&mut shared, old(first), old(0)).unwrap();
    assert_eq!([first, second, third], [3, 4, 5]);
    let texts = [1, first, second, third].map(|it| shared.texts.get(it));
    let expected: [&[u8]; 4] = [b"one", b"onetwo", b"onetwoone", b"onetwo"];
    assert_eq!(texts, expected);
    // So that it counts as false.
    assert_eq!(join(&mut shared, old(0), old(0)), Ok(0));
    assert_eq!(shared.texts.get(99), b"");
}

#[test]
fn without_constants_0_is_still_the_empty_text() {
    let mut shared = Shared {
        texts: Texts::default(),
        ..shared()
    };
    let number = join(&mut shared, (1, Joined::Int), old(0));
    assert_eq!(number, Ok(1));
    assert_eq!(shared.texts.get(1), b"1");
    assert_eq!(shared.texts.get(0), b"");
}

#[test]
fn new_texts_are_used_up() {
    let mut shared = shared();
    let first = join(&mut shared, old(1), old(2)).unwrap();
    let bytes = shared.texts.bytes();
    assert!(bytes >= 6);
    let second = join(&mut shared, new(first), old(1)).unwrap();
    assert_eq!(shared.texts.get(second), b"onetwoone");
    assert_eq!(second, first);
    assert_eq!(shared.texts.bytes(), bytes + 3);

    let third = join(&mut shared, old(2), old(2)).unwrap();
    let joined = join(&mut shared, old(1), new(third)).unwrap();
    assert_eq!(shared.texts.get(joined), b"onetwotwo");
    let all = join(&mut shared, new(second), new(joined)).unwrap();
    assert_eq!(shared.texts.get(all), b"onetwooneonetwotwo");
    assert_eq!(
        shared.texts.made.iter().filter(|it| !it.is_empty()).count(),
        1
    );
    // A constant cannot be used up, and neither can an empty text.
    let joined = join(&mut shared, new(1), new(0)).unwrap();
    assert_eq!(shared.texts.get(joined), b"");
    assert_eq!(shared.texts.get(1), b"one");
}

#[test]
fn all_values_can_be_joined() {
    let minus = int_to_bits(-5);
    let [half, two] = [0.5f64, -2.0].map(f64::to_bits);
    for (kind, values, expected) in [
        (Joined::Int, &[minus][..], "-5"),
        (Joined::Uint, &[minus], "4294967291"),
        (Joined::Double, &[half], "0.50000"),
        (Joined::Vector2, &[half, two], "(0.50000, -2.00000)"),
        (
            Joined::Vector3,
            &[half, two, 0],
            "(0.50000, -2.00000, 0.00000)",
        ),
        (
            Joined::Vector4,
            &[half, two, 0, half],
            "(0.50000, -2.00000, 0.00000, 0.50000)",
        ),
        (Joined::Object, &[0], "null"),
        (Joined::Object, &[0x2a], "000000000000002a"),
    ] {
        let mut shared = shared();
        let registers = window(values);
        let parts = [(Register(9), Joined::Text), (R0, kind)];
        let number = shared.join(&registers, parts).unwrap().unwrap();
        assert_eq!(shared.texts.get(number), expected.as_bytes());
        let number = shared.join(&registers, [(R0, kind); 2]).unwrap().unwrap();
        let twice = [expected, expected].concat();
        assert_eq!(shared.texts.get(number), twice.as_bytes());
    }
}

#[test]
fn texts_count_as_memory_and_work() {
    let mut shared = shared();
    shared.instructions_left = 1_000_000;
    let mut text = join(&mut shared, old(1), old(2)).unwrap();
    let stop = loop {
        match join(&mut shared, old(text), old(text)) {
            Ok(joined) => text = joined,
            Err(stop) => break stop,
        }
        assert!(shared.texts.bytes() <= shared.max_memory);
    };
    assert_eq!(stop, Stop::Memory);
    assert!(shared.texts.bytes() > shared.max_memory / 2);

    // Objects and texts share it.
    let available = shared.available();
    shared.objects.create(ClassId::new(0), 0).unwrap();
    assert!(shared.available() < available);

    shared.max_memory = 1 << 20;
    shared.instructions_left = 1000;
    let long = Vec::from([b'x'; 3200]);
    let long = shared.texts.add(long).unwrap();
    assert!(join(&mut shared, old(long), old(long)).is_ok());
    assert_eq!(shared.instructions_left, 1000 - 200 - 16);

    shared.instructions_left = 16;
    assert!(join(&mut shared, old(0), old(1)).is_ok());
    assert_eq!(shared.instructions_left, 0);
    assert_eq!(join(&mut shared, old(0), old(1)), Err(Stop::Instructions));
}

#[test]
fn only_texts_that_are_needed_stay() {
    let mut shared = shared();
    let numbers = [1, 2, 1, 2].map(|it| join(&mut shared, old(it), old(it)).unwrap());
    assert_eq!(numbers, [3, 4, 5, 6]);
    let bytes = shared.texts.bytes();
    let values = [0, 1, 2, 4, 6, 7, 1 << 32 | 3, u64::MAX];
    assert_eq!(shared.texts.sweep(values.into_iter()), 4 + 8);
    let left = numbers.map(|it| shared.texts.get(it).len());
    assert_eq!(left, [0, 6, 0, 6]);
    assert_eq!(shared.texts.bytes(), bytes / 2);
    assert_eq!(shared.texts.get(1), b"one");

    shared.texts.sweep([6].into_iter());
    assert_eq!(shared.texts.get(6), b"twotwo");
    let numbers = [1, 2, 1, 2].map(|it| join(&mut shared, old(it), old(it)).unwrap());
    let mut places = numbers.to_vec();
    places.sort_unstable();
    assert_eq!(places, [3, 4, 5, 7]);
}

#[test]
fn it_is_time_to_free_texts_once_as_much_is_new_as_was_in_use() {
    let mut texts = Texts::default();
    let plenty = usize::MAX;
    let length = LEAST_NEW - TEXT_BYTES;
    assert!(!texts.is_due(plenty / 2, 0), "nothing is new");
    let first = texts.add(vec![b'x'; length]).unwrap();
    assert!(texts.is_due(0, plenty));
    texts.sweep([first.into()].into_iter());
    assert!(!texts.is_due(length, 0), "nothing is new");
    texts.add(vec![b'x'; length / 2]).unwrap();
    assert!(!texts.is_due(length / 2 - TEXT_BYTES, plenty));
    assert!(texts.is_due(length / 2 + 1, plenty));
    assert!(texts.is_due(length / 2 - TEXT_BYTES, 100));

    // Many values make it longer.
    texts.sweep((0..100_000).map(|_| 0));
    texts.add(vec![b'x'; length * 5]).unwrap();
    assert!(!texts.is_due(length, plenty));
    texts.add(vec![b'x'; length * 8]).unwrap();
    assert!(texts.is_due(length, plenty));
}

#[test]
fn a_part_is_a_new_text() {
    let mut shared = shared();
    let registers = window(&[2, 1, 9]);
    let mid = |shared: &mut Shared| shared.call_text(TextFunction::Mid, &registers, R0);
    assert_eq!(mid(&mut shared), Ok(Some(3)));
    assert_eq!(shared.texts.get(3), b"wo");
    assert_eq!(shared.texts.get(2), b"two");
    // Nothing is made for an empty part, and there has to be room for the others.
    let nothing = shared.call_text(TextFunction::Left, &window(&[2, 0]), R0);
    assert_eq!(nothing, Ok(Some(0)));
    shared.texts.has_new = false;
    let bytes = shared.texts.bytes();
    shared.max_memory = bytes + 2;
    assert_eq!(mid(&mut shared), Err(Stop::Memory));
    // The same goes for what searching needs, and for texts that are as long.
    for function in [
        TextFunction::IndexOf,
        TextFunction::Replace,
        TextFunction::Filter,
    ] {
        shared.max_memory = bytes + TEXT_BYTES + 2;
        let result = shared.call_text(function, &registers, R0);
        assert_eq!(result, Err(Stop::Memory), "{function:?}");
        shared.max_memory = bytes + TEXT_BYTES + 24;
        assert!(shared.call_text(function, &registers, R0).is_ok());
        shared.texts.has_new = false;
    }
}

#[test]
fn looking_at_a_text_is_work() {
    let mut shared = shared();
    let left = shared.instructions_left;
    let long = shared.texts.add(vec![b'x'; 3200]).unwrap().into();
    let registers = window(&[long, long, long]);
    for (function, work) in [
        (TextFunction::Length, 0),
        (TextFunction::ByteAt, 0),
        (TextFunction::CodePointCount, 100),
        (TextFunction::Compare, 100),
        (TextFunction::IndexOf, 200),
        (TextFunction::LastIndexOf, 200),
        (TextFunction::RightIndexOf, 200),
        (TextFunction::IsInt, 100),
        (TextFunction::IsDouble, 100),
        (TextFunction::ToInt, 100),
        (TextFunction::ToDouble, 100),
        // The last three also make a new text.
        (TextFunction::Replace, 300 + 116),
        (TextFunction::StripLeft, 200 + 16),
        (TextFunction::DeleteLastCharacter, 100 + 115),
    ] {
        shared.instructions_left = left;
        shared.max_memory = 50_000;
        shared.texts.has_new = false;
        shared.call_text(function, &registers, R0).unwrap();
        assert_eq!(left - shared.instructions_left, work, "{function:?}");
    }
}

#[test]
fn a_text_that_grows_needs_room() {
    let mut shared = shared();
    let long = shared.texts.add(vec![b'x'; 200]).unwrap();
    shared.texts.has_new = false;
    shared.max_memory = 100_000;
    let one = shared.texts.add(b"x".to_vec()).unwrap();
    // 200 times 200 bytes.
    let registers = window(&[long.into(), one.into(), long.into()]);
    shared.instructions_left = 10_000;
    shared.texts.has_new = false;
    let result = shared.call_text(TextFunction::Replace, &registers, R0);
    let number = u32::try_from(result.unwrap().unwrap()).unwrap();
    assert_eq!(shared.texts.get(number).len(), 40_000);
    shared.max_memory = 50_000;
    shared.texts.has_new = false;
    let result = shared.call_text(TextFunction::Replace, &registers, R0);
    assert_eq!(result, Err(Stop::Memory));
    // What changes nothing makes no new text.
    let registers = window(&[long.into(), 1, 1]);
    let result = shared.call_text(TextFunction::Replace, &registers, R0);
    assert_eq!(result, Ok(Some(long.into())));
}
