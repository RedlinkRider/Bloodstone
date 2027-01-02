use std::sync::Arc;

use super::super::run::int_to_bits;
use super::super::texts::Texts;
use super::*;
use crate::bytecode::MAX_REGISTERS;

const R0: Register = Register(0);

/// What has this format as the constant 1, and the text `one` as 2.
fn shared(format: &str) -> Shared {
    let constants = ["", format, "one"].map(|it| Arc::from(it.as_bytes()));
    Shared {
        instructions_left: 1_000_000,
        texts: Texts::new(Arc::new(constants.into())),
        max_memory: 10_000,
        ..Shared::default()
    }
}

/// Fills the format with values behind it.
fn fill(shared: &mut Shared, values: &[u64], kinds: &[Joined]) -> Result<Option<String>, Stop> {
    let mut registers = [0; MAX_REGISTERS];
    registers[0] = 1;
    registers[1..=values.len()].copy_from_slice(values);
    let number = shared.format(&registers, R0, kinds)?;
    Ok(number.map(|it| String::from_utf8(shared.texts.get(it).to_vec()).unwrap()))
}

#[test]
fn values_stand_behind_the_format() {
    let mut shared = shared("%s %d %d %g %g %g %g %g %g %g %g %g %g %p %s");
    let numbers: Vec<_> = (0..10).map(|it| f64::from(it).to_bits()).collect();
    let mut values = vec![2, int_to_bits(-5), u32::MAX.into()];
    values.extend(numbers);
    values.extend([0xAB, 0]);
    let kinds = [
        Joined::Text,
        Joined::Int,
        Joined::Uint,
        Joined::Double,
        Joined::Vector2,
        Joined::Vector3,
        Joined::Vector4,
        Joined::Object,
        Joined::Name,
    ];
    let expected = "one -5 -1 0 1 2 3 4 5 6 7 8 9 00000000000000AB None";
    let found = fill(&mut shared, &values, &kinds);
    assert_eq!(found, Ok(Some(expected.to_owned())));
}

#[test]
fn a_wrong_format_tells_why() {
    let error = fill(&mut shared("%d"), &[2], &[Joined::Text]).unwrap_err();
    let expected = "`%d` in the format needs a number as value 1";
    assert_eq!(
        error,
        Stop::Other(Box::new(CallError::wrong_format(expected)))
    );
}

#[test]
fn a_huge_width_needs_too_much_memory() {
    for format in ["%999999999d", "%.999999999f", "%9990d"] {
        let found = fill(&mut shared(format), &[1], &[Joined::Int]);
        assert_eq!(found, Err(Stop::Memory), "{format}");
    }
    let found = fill(&mut shared("%9800d"), &[1], &[Joined::Int]);
    assert_eq!(found.unwrap().unwrap().len(), 9800);
}

#[test]
fn unused_texts_are_freed_before_the_memory_ends() {
    let mut shared = shared("%6000d");
    let fill = |shared: &mut Shared| fill(shared, &[1], &[Joined::Int]);
    assert!(fill(&mut shared).unwrap().is_some());
    // The first one may be unused.
    assert_eq!(fill(&mut shared), Ok(None));
    shared.texts.sweep([3].into_iter());
    assert_eq!(fill(&mut shared), Err(Stop::Memory));
    shared.texts.sweep(std::iter::empty());
    assert!(fill(&mut shared).unwrap().is_some());
}

#[test]
fn places_and_lengths_count_as_work() {
    let used = |format: &str| {
        let mut shared = shared(format);
        fill(&mut shared, &[0], &[Joined::Int]).unwrap();
        1_000_000 - shared.instructions_left
    };
    let least = used("");
    assert!(used(&"%1$.0x".repeat(100)) >= least + 100 * 128);
    assert!(used(&" ".repeat(3200)) >= least + 2 * 100);
    assert!(used("%3200d") >= least + 100);

    let mut shared = shared("%d");
    shared.instructions_left = 10;
    let found = fill(&mut shared, &[0], &[Joined::Int]);
    assert_eq!(found, Err(Stop::Instructions));
}
