//! Instructions that calculate with vectors.

use std::array;

use super::run::{Stop, Window, set};
use crate::bytecode::{Instruction, Register};
use crate::double;
use crate::quaternion::{product, turned};
use crate::types::MAX_WIDTH;

/// Carries out such an instruction.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_vector(instruction: Instruction, registers: &mut Window) -> Result<(), Stop> {
    match instruction {
        Instruction::AddVector {
            to,
            left,
            right,
            width,
        } => {
            let sums = pairs(registers, left, right).map(|(left, right)| left + right);
            fill(registers, to, width, &sums);
        }
        Instruction::SubVector {
            to,
            left,
            right,
            width,
        } => {
            let differences = pairs(registers, left, right).map(|(left, right)| left - right);
            fill(registers, to, width, &differences);
        }
        Instruction::ScaleVector {
            to,
            from,
            by,
            width,
        } => {
            let factor = number(registers, by.0.into());
            let products = numbers(registers, from).map(|it| it * factor);
            fill(registers, to, width, &products);
        }
        // QUIRK(vectors-can-be-divided-by-0): seen in UZDoom 5.0.4.
        Instruction::DivideVector {
            to,
            from,
            by,
            width,
        } => {
            let divisor = number(registers, by.0.into());
            let quotients = numbers(registers, from).map(|it| it / divisor);
            fill(registers, to, width, &quotients);
        }
        Instruction::NegVector { to, from, width } => {
            let opposites = numbers(registers, from).map(|it| -it);
            fill(registers, to, width, &opposites);
        }
        Instruction::Dot {
            to,
            left,
            right,
            width,
        } => {
            let products = pairs(registers, left, right).map(|(left, right)| left * right);
            let sum = products.into_iter().take(width.into()).reduce(|a, b| a + b);
            set(registers, to, sum.unwrap_or_default().to_bits());
        }
        Instruction::Cross { to, left, right } => {
            let [(ax, bx), (ay, by), (az, bz), _] = pairs(registers, left, right);
            let product = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
            fill(registers, to, 3, &product);
        }
        Instruction::MulQuat { to, left, right } => {
            let product = product(numbers(registers, left), numbers(registers, right));
            fill(registers, to, 4, &product);
        }
        Instruction::TurnVector { to, quat, vector } => {
            let [a, b, c, _] = numbers(registers, vector);
            let turned = turned(numbers(registers, quat), [a, b, c]);
            fill(registers, to, 3, &turned);
        }
        Instruction::Quat { to, from, function } => {
            let from = usize::from(from.0);
            let numbers = array::from_fn(|index| number(registers, from + index));
            fill(registers, to, 4, &function.of(numbers));
        }
        Instruction::EqualVector {
            to,
            left,
            right,
            width,
        } => {
            #[expect(clippy::float_cmp, reason = "scripts ask for exactly this")]
            let is_same = |(left, right): (f64, f64)| left == right;
            let pairs = pairs(registers, left, right).into_iter();
            let is_so = pairs.take(width.into()).all(is_same);
            set(registers, to, is_so.into());
        }
        Instruction::LikeVector {
            to,
            left,
            right,
            width,
        } => {
            let pairs = pairs(registers, left, right).into_iter();
            let mut pairs = pairs.take(width.into());
            let is_so = pairs.all(|(left, right)| double::is_like(left, right));
            set(registers, to, is_so.into());
        }
        _ => return Err(Stop::Broken),
    }
    Ok(())
}

/// The numbers from a register on, of which the first ones are meant.
fn numbers(registers: &Window, from: Register) -> [f64; MAX_WIDTH] {
    array::from_fn(|index| number(registers, usize::from(from.0) + index))
}

fn pairs(registers: &Window, left: Register, right: Register) -> [(f64, f64); MAX_WIDTH] {
    let (left, right) = (usize::from(left.0), usize::from(right.0));
    array::from_fn(|it| (number(registers, left + it), number(registers, right + it)))
}

fn number(registers: &Window, index: usize) -> f64 {
    f64::from_bits(registers.get(index).copied().unwrap_or(0))
}

fn fill(registers: &mut Window, to: Register, width: u8, values: &[f64]) {
    let row = registers.iter_mut().skip(to.0.into());
    row.take(width.into())
        .zip(values)
        .for_each(|(to, from)| *to = from.to_bits());
}
