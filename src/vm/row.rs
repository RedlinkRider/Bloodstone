//! Instructions for values that take several registers in a row.

use std::array;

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
        Instruction::MoveRow { to, from, width } => {
            let values = row(registers, from);
            fill(registers, to, width, &values);
        }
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
            copy(fields, &row(registers, from));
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
                copy(fields, &row(registers, from));
            }
            Place::Register(index) => return Ok(Some(Step::StorePlaces(index, from, width))),
            Place::Nowhere => return Err(Stop::NullObject),
        },
        _ => return Err(Stop::Broken),
    }
    Ok(None)
}

/// The values from a register on, of which the first ones are meant.
fn row(registers: &Window, from: Register) -> [u64; MAX_WIDTH] {
    let first = usize::from(from.0);
    array::from_fn(|index| registers.get(first + index).copied().unwrap_or(0))
}

fn fill(registers: &mut Window, to: Register, width: u8, values: &[u64]) {
    let row = registers.iter_mut().skip(to.0.into());
    row.take(width.into())
        .zip(values)
        .for_each(|(to, from)| *to = *from);
}

fn copy(to: &mut [u64], from: &[u64]) {
    to.iter_mut().zip(from).for_each(|(to, from)| *to = *from);
}
