//! Instructions for values that take several registers in a row.

use super::place::Place;
use super::run::{Shared, Step, Stop, Window, get, uint};
use crate::bytecode::{Instruction, Register};
use crate::types::MAX_WIDTH;

/// Carries out such an instruction. Gives a step if it uses registers that can be
/// those of another function.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_row(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<Option<Step>, Stop> {
    let behind = |registers: &Window, place, field| {
        let place = Place::from_bits(get(registers, place));
        place.field(field).ok_or(Stop::Broken)
    };
    match instruction {
        Instruction::MoveRow { to, from, width } => match width {
            2 => set_row(registers, to, row::<2>(registers, from)),
            3 => set_row(registers, to, row::<3>(registers, from)),
            _ => set_row(registers, to, row::<MAX_WIDTH>(registers, from)),
        },
        Instruction::LoadFields {
            to,
            object,
            field,
            width,
        } => {
            let object = uint(registers, object);
            fill(
                registers,
                to,
                width,
                shared.objects.row(object, field, width)?,
            );
        }
        Instruction::StoreFields {
            object,
            field,
            from,
            width,
        } => {
            let object = uint(registers, object);
            let fields = shared.objects.row_mut(object, field, width)?;
            let values = registers.iter().skip(from.0.into());
            copy(fields, values);
        }
        Instruction::LoadPlaces {
            to,
            place,
            field,
            width,
        } => match behind(registers, place, field)? {
            Place::Field(object, field) => {
                fill(
                    registers,
                    to,
                    width,
                    shared.objects.row(object, field, width)?,
                );
            }
            Place::Element(array, index) => {
                let values = shared.arrays.row(array, index, width)?;
                fill(registers, to, width, values);
            }
            Place::Register(index) => return Ok(Some(Step::LoadPlaces(index, to, width))),
            Place::Nowhere => return Err(Stop::NullObject),
        },
        Instruction::StorePlaces {
            place,
            field,
            from,
            width,
        } => match behind(registers, place, field)? {
            Place::Field(object, field) => {
                let fields = shared.objects.row_mut(object, field, width)?;
                let values = registers.iter().skip(from.0.into());
                copy(fields, values);
            }
            Place::Element(array, index) => {
                let values = shared.arrays.row_mut(array, index, width)?;
                copy(values, registers.iter().skip(from.0.into()));
            }
            Place::Register(index) => return Ok(Some(Step::StorePlaces(index, from, width))),
            Place::Nowhere => return Err(Stop::NullObject),
        },
        _ => return Err(Stop::Broken),
    }
    Ok(None)
}

/// The values from a register on.
///
/// Reads no more than that, because processors wait when they read at once what was
/// just written in parts.
pub(super) fn row<const WIDTH: usize>(registers: &Window, from: Register) -> [u64; WIDTH] {
    let rest = registers.get(from.0.into()..).unwrap_or_default();
    rest.first_chunk().copied().unwrap_or([0; WIDTH])
}

pub(super) fn set_row<const WIDTH: usize>(
    registers: &mut Window,
    to: Register,
    values: [u64; WIDTH],
) {
    let rest = registers.get_mut(to.0.into()..).unwrap_or_default();
    if let Some(row) = rest.first_chunk_mut() {
        *row = values;
    }
}

fn fill(registers: &mut Window, to: Register, width: u8, values: &[u64]) {
    let row = registers.iter_mut().skip(to.0.into());
    copy(row.take(width.into()), values);
}

fn copy<'a>(to: impl IntoIterator<Item = &'a mut u64>, from: impl IntoIterator<Item = &'a u64>) {
    to.into_iter().zip(from).for_each(|(to, from)| *to = *from);
}
