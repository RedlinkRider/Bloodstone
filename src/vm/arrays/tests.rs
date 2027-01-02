use super::super::place::Place;
use super::super::row::use_row;
use super::super::run::{Machine, Step};
use super::super::session::CallError;
use super::*;
use crate::bytecode::{Bytecode, Class, MAX_REGISTERS, Register};
use crate::types::{ClassId, References};

const GROWING: LayoutId = LayoutId(0);
const OF_OBJECTS: LayoutId = LayoutId(1);
/// Two arrays of objects.
const OF_ARRAYS: LayoutId = LayoutId(2);
/// Two elements with a text, an object and an array of objects each.
const OF_ALL: LayoutId = LayoutId(3);

fn shared() -> Shared {
    let layout = |width, size, references| ArrayLayout {
        width,
        size,
        references,
    };
    let references = |objects: &[u16], texts: &[u16], arrays: &[u16]| References {
        objects: objects.to_vec(),
        texts: texts.to_vec(),
        arrays: arrays.to_vec(),
    };
    let layouts = vec![
        layout(1, None, references(&[], &[], &[])),
        layout(1, Some(3), references(&[0], &[], &[])),
        layout(1, Some(2), references(&[], &[], &[0])),
        layout(3, Some(2), references(&[1], &[0], &[2])),
    ];
    Shared {
        instructions_left: 1000,
        arrays: Arrays::new(Arc::new(layouts)),
        max_memory: 1000,
        ..Shared::default()
    }
}

fn open(shared: &mut Shared, layout: LayoutId) -> u64 {
    shared.opened(0, layout).unwrap().unwrap()
}

fn set_all(shared: &mut Shared, number: u64, values: &[u64]) {
    let place = shared.arrays.entry(number).unwrap().0;
    shared.arrays.places[place].values = values.to_vec();
}

/// Frees all but these, and gives the objects that were found in them.
fn keep(shared: &mut Shared, numbers: &[u64]) -> Vec<u64> {
    let mut is_reached = shared.arrays.none_reached();
    let mut objects = Vec::new();
    for number in numbers {
        let reach = |it: &mut u64| objects.push(*it);
        shared.arrays.reach(*number, &mut is_reached, reach);
    }
    shared.arrays.sweep(&is_reached);
    objects
}

/// A class whose objects have an array in their second field.
fn with_owner() -> Bytecode {
    let owner = Class {
        name: "Owner".into(),
        value: None,
        parent: None,
        fields: 2,
        references: References {
            arrays: vec![1],
            ..References::default()
        },
        virtuals: Arc::default(),
    };
    Bytecode {
        classes: vec![owner],
        ..Bytecode::default()
    }
}

#[test]
fn an_array_is_made_only_once() {
    let mut shared = shared();
    let first = open(&mut shared, GROWING);
    assert_eq!(first, 1);
    assert_eq!(shared.opened(first, GROWING), Ok(Some(first)));
    assert_eq!(shared.arrays.bytes(), ARRAY_BYTES);
    assert_eq!(open(&mut shared, OF_OBJECTS), 2);
    assert_eq!(shared.arrays.entry(2).unwrap().1.values, [0; 3]);
    assert_eq!(shared.arrays.bytes(), 2 * ARRAY_BYTES + 3 * 8);
}

#[test]
fn numbers_of_unused_arrays_are_used_again() {
    let mut shared = shared();
    for number in 1..5 {
        assert_eq!(open(&mut shared, OF_OBJECTS), number);
    }
    let bytes = shared.arrays.bytes();
    keep(&mut shared, &[0, 1, 3, 99, u64::MAX]);
    assert_eq!(shared.arrays.bytes(), bytes / 2);
    assert_eq!(shared.arrays.used, bytes / 2);
    assert!(shared.arrays.entry(2).is_none());
    keep(&mut shared, &[1, 2, 3]);
    assert_eq!(shared.arrays.bytes(), bytes / 2);
    let numbers = [0; 3].map(|_| open(&mut shared, OF_OBJECTS));
    assert_eq!(numbers, [4, 2, 5]);
}

#[test]
fn elements_are_found_again() {
    let mut shared = shared();
    let layouts = [
        OF_ALL, OF_ARRAYS, OF_OBJECTS, OF_OBJECTS, OF_OBJECTS, GROWING,
    ];
    let numbers = layouts.map(|it| open(&mut shared, it));
    assert_eq!(numbers, [1, 2, 3, 4, 5, 6]);
    set_all(&mut shared, 1, &[11, 12, 3, 14, 15, 0]);
    set_all(&mut shared, 2, &[3, 4]);
    set_all(&mut shared, 3, &[31, 32, 33]);
    set_all(&mut shared, 4, &[41, 42, 43]);
    set_all(&mut shared, 6, &[61]);
    let texts = |shared: &Shared| -> Vec<u64> {
        let texts = shared.arrays.texts();
        texts.filter(|it| *it != 0).collect()
    };
    assert_eq!(texts(&shared), [11, 14]);

    // The array with the number 3 is only gone through once.
    assert_eq!(keep(&mut shared, &[1, 2]), [12, 15, 31, 32, 33, 41, 42, 43]);
    assert!(shared.arrays.entry(5).is_none());
    assert_eq!(keep(&mut shared, &[2]), [41, 42, 43, 31, 32, 33]);
    assert_eq!(texts(&shared), []);
    assert!(shared.arrays.entry(6).is_none());
}

#[test]
fn a_search_comes_before_an_error() {
    let mut shared = shared();
    shared.max_memory = bytes_for(3);
    let first = open(&mut shared, OF_OBJECTS);
    assert_eq!(shared.opened(0, GROWING), Ok(None));
    keep(&mut shared, &[first]);
    assert_eq!(shared.opened(0, GROWING), Err(Stop::Memory));
    keep(&mut shared, &[]);
    assert_eq!(shared.arrays.bytes(), 0);
    assert_eq!(shared.opened(0, GROWING), Ok(Some(1)));
}

#[test]
fn a_search_is_due_once_as_much_is_new_as_was_in_use() {
    let mut shared = shared();
    let due = |shared: &Shared, bytes| shared.arrays.is_due(bytes);
    assert!(!due(&shared, LEAST_NEW * 2), "nothing is new");
    shared.arrays.has_new = true;
    assert!(!due(&shared, LEAST_NEW));
    assert!(due(&shared, LEAST_NEW + 1));
    shared.arrays.used = LEAST_NEW * 2;
    assert!(!due(&shared, LEAST_NEW * 4));
    assert!(due(&shared, LEAST_NEW * 4 + 1));
    shared.arrays.set_looked_at(LEAST_NEW);
    assert!(!due(&shared, LEAST_NEW * 10));
    assert!(due(&shared, LEAST_NEW * 10 + 1));
}

#[test]
fn a_large_array_counts_as_work() {
    let mut shared = shared();
    // For its 6 values, 560 bytes count.
    shared.instructions_left = 17;
    open(&mut shared, OF_ALL);
    assert_eq!(shared.instructions_left, 0);
    assert_eq!(shared.opened(0, OF_ALL), Err(Stop::Instructions));
}

#[test]
fn objects_in_an_array_live_as_long_as_its_owner() {
    let mut shared = shared();
    let bytecode = with_owner();
    for number in 1..=5 {
        let created = shared.objects.create(ClassId::new(0), 2);
        assert_eq!(created, Ok(number));
    }
    // 1 has 2 and 3, and 4 has 5.
    for (object, elements) in [(1, [2, 3, 0]), (4, [5, 0, 0])] {
        let array = open(&mut shared, OF_OBJECTS);
        set_all(&mut shared, array, &elements);
        shared.objects.set_field(object, 1, array).unwrap();
    }
    open(&mut shared, OF_OBJECTS);
    shared.objects.set_destroyed(3);
    let kept = shared.objects.object(1).unwrap();
    shared.objects.keep(kept).unwrap();

    let sweep = |shared: &mut Shared| shared.objects.sweep(&mut shared.arrays, &bytecode);
    let values = |shared: &Shared, number| Some(shared.arrays.entry(number)?.1.values.clone());
    assert_eq!(sweep(&mut shared), [5, 4]);
    let one = bytes_for(3);
    assert_eq!(shared.arrays.bytes(), 2 * one);
    let object = super::super::objects::bytes(2);
    assert_eq!(shared.objects.used, 2 * object + one);
    assert_eq!(shared.objects.born(3), 0);
    assert_eq!(values(&shared, 1), Some(vec![2, 0, 0]));
    assert_eq!(values(&shared, 2), Some(vec![5, 0, 0]));
    assert_eq!(values(&shared, 3), None);

    for number in [4, 5] {
        shared.objects.set_destroyed(number);
    }
    assert!(sweep(&mut shared).is_empty());
    assert_eq!(values(&shared, 2), None);
    assert_eq!(shared.objects.bytes(), 2 * object);
}

#[test]
fn arrays_and_their_texts_stay_while_something_has_them() {
    let bytecode = with_owner();
    let mut machine = Machine::default();
    machine.shared = shared();
    machine.shared.max_memory = 1 << 20;
    machine.make_room(&bytecode, 0, 0).unwrap();
    let mut text_bytes = Vec::new();
    for number in 1..=3 {
        let text = machine.shared.texts.add(vec![b'a'; 10]).unwrap().into();
        assert_eq!(open(&mut machine.shared, OF_ALL), number);
        set_all(&mut machine.shared, number, &[0, 0, 0, text, 0, 0]);
        text_bytes.push(machine.shared.texts.bytes());
    }
    // A register has the first one and an object the second one.
    machine.set_at(Place::Register(0), 1).unwrap();
    assert_eq!(machine.shared.objects.create(ClassId::new(0), 2), Ok(1));
    machine.shared.objects.set_field(1, 1, 2).unwrap();

    let count = machine.free_unused(&bytecode, MAX_REGISTERS);
    let arrays = &machine.shared.arrays;
    assert_eq!(arrays.bytes(), 2 * bytes_for(6));
    assert!(arrays.entry(3).is_none());
    assert_eq!(machine.shared.texts.bytes(), text_bytes[1]);
    assert!(count > MAX_REGISTERS);
    assert_eq!(arrays.looked_at, count);

    // No register counts any more.
    machine.free_unused(&bytecode, 0);
    assert_eq!(machine.shared.arrays.bytes(), bytes_for(6));
    assert_eq!(machine.shared.texts.bytes(), text_bytes[0]);
}

const fn outside(index: i32, size: u32) -> Stop {
    Stop::Outside { index, size }
}

fn push(shared: &mut Shared, array: u32, value: u64) -> Result<Option<u32>, Stop> {
    let mut registers = [0; MAX_REGISTERS];
    registers[3] = value;
    shared.call_array(ArrayFunction::Push, &registers, array, Register(3))
}

#[test]
fn elements_are_read_and_set() {
    let mut shared = shared();
    open(&mut shared, GROWING);
    open(&mut shared, OF_ALL);
    let arrays = &mut shared.arrays;
    assert_eq!(arrays.set_value(2, 5, 9), Ok(()));
    assert_eq!(arrays.value(2, 5), Ok(9));
    assert_eq!(arrays.row(2, 3, 3), Ok(&[0, 0, 9][..]));
    arrays.row_mut(2, 1, 2).unwrap().fill(4);
    assert_eq!(arrays.values(2), [0, 4, 4, 0, 0, 9]);
    assert_eq!(arrays.place(2, 1), Ok(Place::Element(2, 3)));

    // The errors name the element, and not the value in it.
    assert_eq!(arrays.value(2, 6), Err(outside(2, 2)));
    assert_eq!(arrays.set_value(2, 10, 1), Err(outside(3, 2)));
    assert_eq!(arrays.row(2, 6, 1), Err(outside(2, 2)));
    assert_eq!(arrays.row_mut(2, 6, 1), Err(outside(2, 2)));
    assert_eq!(arrays.place(2, 2), Err(outside(2, 2)));
    assert_eq!(arrays.place(2, u32::MAX), Err(outside(-1, 2)));
    for array in [0, 1, 3, u32::MAX] {
        assert_eq!(arrays.value(array, 0), Err(outside(0, 0)), "{array}");
        assert_eq!(arrays.place(array, 0), Err(outside(0, 0)), "{array}");
    }
}

#[test]
fn an_array_grows_and_is_cleared() {
    let mut shared = shared();
    open(&mut shared, GROWING);
    let mut rooms = Vec::new();
    for index in 0..10 {
        let value = u64::from(index) + 20;
        assert_eq!(push(&mut shared, 1, value), Ok(Some(index)));
        assert_eq!(shared.arrays.value(1, index), Ok(value));
        let room = shared.arrays.places[0].values.capacity();
        assert_eq!(shared.arrays.bytes(), bytes_for(room));
        rooms.push(room);
    }
    assert_eq!(rooms, [4, 4, 4, 4, 6, 6, 9, 9, 9, 13]);
    let call = |shared: &mut Shared, function| {
        shared.call_array(function, &[0; MAX_REGISTERS], 1, Register(0))
    };
    assert_eq!(call(&mut shared, ArrayFunction::Size), Ok(Some(10)));
    assert_eq!(call(&mut shared, ArrayFunction::Clear), Ok(Some(0)));
    assert_eq!(call(&mut shared, ArrayFunction::Size), Ok(Some(0)));
    assert_eq!(shared.arrays.value(1, 0), Err(outside(0, 0)));
    assert_eq!(push(&mut shared, 1, 5), Ok(Some(0)));
    // It keeps its room.
    assert_eq!(shared.arrays.bytes(), bytes_for(13));
}

#[test]
fn an_array_takes_no_more_memory_than_allowed() {
    let mut shared = shared();
    // Enough for 5 values, but not for 6.
    shared.max_memory = bytes_for(5) + 7;
    open(&mut shared, GROWING);
    for index in 0..4 {
        assert_eq!(push(&mut shared, 1, 1), Ok(Some(index)));
    }
    assert_eq!(push(&mut shared, 1, 1), Ok(None), "unused ones may help");
    keep(&mut shared, &[1]);
    assert_eq!(push(&mut shared, 1, 1), Ok(Some(4)));
    keep(&mut shared, &[1]);
    assert_eq!(push(&mut shared, 1, 1), Err(Stop::Memory));
    assert_eq!(shared.arrays.values(1), [1; 5]);

    // With less room than wanted, it takes half of that.
    set_all(&mut shared, 1, &[1; 40]);
    keep(&mut shared, &[1]);
    shared.max_memory = shared.arrays.bytes() + 10 * 8;
    assert!(!shared.has_new());
    assert_eq!(push(&mut shared, 1, 1), Ok(Some(40)));
    assert!(shared.has_new(), "a search can find something again");
    assert_eq!(shared.arrays.places[0].values.capacity(), 45);

    shared.max_memory = usize::MAX;
    let more = [MAX_VALUES + 1 - 41, usize::MAX];
    for more in more {
        assert_eq!(shared.make_room(1, more), Err(Stop::Memory), "{more}");
    }
}

#[test]
fn moved_values_count_as_work() {
    let mut shared = shared();
    shared.max_memory = 1 << 20;
    open(&mut shared, GROWING);
    set_all(&mut shared, 1, &[0; 400]);
    shared.instructions_left = 100;
    assert_eq!(push(&mut shared, 1, 1), Ok(Some(400)));
    assert_eq!(shared.instructions_left, 0);
    assert_eq!(push(&mut shared, 1, 1), Ok(Some(401)), "nothing moves");
    set_all(&mut shared, 1, &[0; 400]);
    assert_eq!(push(&mut shared, 1, 1), Err(Stop::Instructions));
}

#[test]
fn an_array_at_a_place_is_made_only_once() {
    let mut shared = shared();
    open(&mut shared, OF_ALL);
    assert_eq!(shared.objects.create(ClassId::new(0), 3), Ok(1));
    let [to, place] = [0, 1].map(Register);
    let load = |shared: &mut Shared, at: Place| {
        let mut registers = [0; MAX_REGISTERS];
        set(&mut registers, place, at.to_bits());
        let load = Instruction::LoadPlaceArray {
            to,
            place,
            field: 2,
            layout: OF_OBJECTS,
        };
        let step = use_array(load, &mut registers, shared)?;
        Ok((registers[0], step))
    };
    for (at, number) in [(Place::Element(1, 3), 2), (Place::Field(1, 0), 3)] {
        for _ in 0..2 {
            let (found, step) = load(&mut shared, at).unwrap();
            assert_eq!(found, number);
            assert!(step.is_none());
        }
    }
    assert_eq!(shared.arrays.value(1, 5), Ok(2));
    assert_eq!(shared.objects.field(1, 2), Ok(3));

    let (_, step) = load(&mut shared, Place::Register(300)).unwrap();
    assert!(matches!(
        step,
        Some(Step::LoadPlace(302, Register(0), false))
    ));
    let error = |shared: &mut Shared, at| load(shared, at).map(|it| it.0);
    assert_eq!(error(&mut shared, Place::Nowhere), Err(Stop::NullObject));
    let behind = Place::Element(1, 4);
    assert_eq!(error(&mut shared, behind), Err(outside(2, 2)));
    shared.max_memory = shared.arrays.bytes() + shared.objects.bytes();
    let (_, step) = load(&mut shared, Place::Element(1, 0)).unwrap();
    assert!(matches!(step, Some(Step::FreeUnused)));
    assert_eq!(shared.arrays.value(1, 2), Ok(0));
}

#[test]
fn several_values_of_an_element_are_read_and_set() {
    let mut shared = shared();
    open(&mut shared, OF_ALL);
    set_all(&mut shared, 1, &[1, 2, 3, 4, 5, 6]);
    let [to, array, index, place] = [0, 4, 5, 6].map(Register);
    let mut registers = [0; MAX_REGISTERS];
    set(&mut registers, array, 1);
    set(&mut registers, index, 1);
    let of_element = Instruction::PlaceOfElement {
        to: place,
        array,
        index,
    };
    assert!(use_array(of_element, &mut registers, &mut shared).is_ok());
    let (field, width) = (1, 2);
    let load = Instruction::LoadPlaces {
        to,
        place,
        field,
        width,
    };
    assert!(use_row(load, &mut registers, &mut shared).is_ok());
    assert_eq!(registers[..3], [5, 6, 0]);
    let store = Instruction::StorePlaces {
        place,
        field: 0,
        from: to,
        width,
    };
    assert!(use_row(store, &mut registers, &mut shared).is_ok());
    assert_eq!(shared.arrays.values(1), [1, 2, 3, 5, 6, 6]);
}

#[test]
fn a_destroyed_object_reads_as_null() {
    let mut shared = shared();
    open(&mut shared, OF_OBJECTS);
    for number in 1..=3 {
        let created = shared.objects.create(ClassId::new(0), 2);
        assert_eq!(created, Ok(number));
    }
    set_all(&mut shared, 1, &[1, 2, 0]);
    shared.objects.set_destroyed(2);
    let [to, array, index] = [0, 1, 2].map(Register);
    let found = [0, 1, 2].map(|it| {
        let mut registers = [1; MAX_REGISTERS];
        set(&mut registers, index, it);
        let load = Instruction::LoadElementObject { to, array, index };
        assert!(use_array(load, &mut registers, &mut shared).is_ok());
        registers[0]
    });
    assert_eq!(found, [1, 0, 0]);
}

#[test]
fn the_host_is_told_of_elements_that_are_gone() {
    let mut machine = Machine::default();
    machine.shared = shared();
    open(&mut machine.shared, GROWING);
    assert_eq!(push(&mut machine.shared, 1, 7), Ok(Some(0)));
    let place = Place::Element(1, 0);
    machine.set_at(place, 8).unwrap();
    assert_eq!(machine.at(place), Ok(8));
    set_all(&mut machine.shared, 1, &[]);
    let message = "the index 0 is outside of an array with no elements";
    assert_eq!(machine.at(place).unwrap_err().to_string(), message);
    assert_eq!(machine.set_at(place, 8).unwrap_err().to_string(), message);

    let message = |index, size| CallError::outside(index, size).to_string();
    let expected = "the index -1 is outside of an array with 1 element";
    assert_eq!(message(-1, 1), expected);
    let expected = "the index 5 is outside of an array with 3 elements";
    assert_eq!(message(5, 3), expected);
}

#[test]
fn texts_and_arrays_make_room_for_each_other() {
    let mut shared = shared();
    shared.max_memory = bytes_for(4);
    open(&mut shared, OF_OBJECTS);
    assert_eq!(shared.has_room(20), Ok(false));
    keep(&mut shared, &[1]);
    assert_eq!(shared.has_room(20), Err(Stop::Memory));
    shared.texts.add(b"a".to_vec()).unwrap();
    assert_eq!(shared.opened(0, GROWING), Ok(None));
    shared.texts.sweep(std::iter::empty());
    assert_eq!(shared.opened(0, GROWING), Err(Stop::Memory));
}
