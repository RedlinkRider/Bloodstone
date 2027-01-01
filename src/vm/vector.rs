//! Instructions that calculate with vectors.

use std::array;

use super::row::{row, set_row};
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
        } => join(registers, to, left, right, width, |a, b| a + b),
        Instruction::SubVector {
            to,
            left,
            right,
            width,
        } => join(registers, to, left, right, width, |a, b| a - b),
        Instruction::ScaleVector {
            to,
            from,
            by,
            width,
        } => {
            let factor = number(registers, by.0.into());
            change(registers, to, from, width, |it| it * factor);
        }
        // QUIRK(vectors-can-be-divided-by-0): seen in UZDoom 5.0.4.
        Instruction::DivideVector {
            to,
            from,
            by,
            width,
        } => {
            let divisor = number(registers, by.0.into());
            change(registers, to, from, width, |it| it / divisor);
        }
        Instruction::NegVector { to, from, width } => change(registers, to, from, width, |it| -it),
        Instruction::Dot {
            to,
            left,
            right,
            width,
        } => {
            let products = pairs(registers, left, right, width).map(|(a, b)| a * b);
            let sum = products.reduce(|a, b| a + b);
            set(registers, to, sum.unwrap_or_default().to_bits());
        }
        Instruction::Cross { to, left, right } => {
            let ([ax, ay, az], [bx, by, bz]) =
                (numbers(registers, left), numbers(registers, right));
            let product = [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx];
            fill(registers, to, &product);
        }
        Instruction::MulQuat { to, left, right } => {
            let product = product(numbers(registers, left), numbers(registers, right));
            fill(registers, to, &product);
        }
        Instruction::TurnVector { to, quat, vector } => {
            let turned = turned(numbers(registers, quat), numbers(registers, vector));
            fill(registers, to, &turned);
        }
        Instruction::Quat { to, from, function } => {
            let from = usize::from(from.0);
            let numbers = array::from_fn(|index| number(registers, from + index));
            fill(registers, to, &function.of(numbers));
        }
        Instruction::EqualVector {
            to,
            left,
            right,
            width,
        } => {
            #[expect(clippy::float_cmp, reason = "scripts ask for exactly this")]
            let is_same = |(left, right): (f64, f64)| left == right;
            let is_so = pairs(registers, left, right, width).all(is_same);
            set(registers, to, is_so.into());
        }
        Instruction::LikeVector {
            to,
            left,
            right,
            width,
        } => {
            let is_so = pairs(registers, left, right, width)
                .all(|(left, right)| double::is_like(left, right));
            set(registers, to, is_so.into());
        }
        _ => return Err(Stop::Broken),
    }
    Ok(())
}

/// Calculates each number of a vector from those of two others.
fn join(
    registers: &mut Window,
    to: Register,
    left: Register,
    right: Register,
    width: u8,
    with: impl Fn(f64, f64) -> f64,
) {
    match width {
        2 => join_row::<2>(registers, to, left, right, with),
        3 => join_row::<3>(registers, to, left, right, with),
        _ => join_row::<MAX_WIDTH>(registers, to, left, right, with),
    }
}

fn join_row<const WIDTH: usize>(
    registers: &mut Window,
    to: Register,
    left: Register,
    right: Register,
    with: impl Fn(f64, f64) -> f64,
) {
    let left = numbers::<WIDTH>(registers, left);
    let mut right = numbers::<WIDTH>(registers, right).into_iter();
    let joined = left.map(|left| with(left, right.next().unwrap_or_default()));
    fill::<WIDTH>(registers, to, &joined);
}

/// Calculates each number of a vector from that of another.
fn change(
    registers: &mut Window,
    to: Register,
    from: Register,
    width: u8,
    with: impl Fn(f64) -> f64,
) {
    match width {
        2 => fill(registers, to, &numbers::<2>(registers, from).map(with)),
        3 => fill(registers, to, &numbers::<3>(registers, from).map(with)),
        _ => fill(
            registers,
            to,
            &numbers::<MAX_WIDTH>(registers, from).map(with),
        ),
    }
}

/// The numbers from a register on.
fn numbers<const WIDTH: usize>(registers: &Window, from: Register) -> [f64; WIDTH] {
    row(registers, from).map(f64::from_bits)
}

fn pairs(
    registers: &Window,
    left: Register,
    right: Register,
    width: u8,
) -> impl Iterator<Item = (f64, f64)> {
    let numbers = move |from: Register| {
        let row = registers.iter().skip(from.0.into());
        row.take(width.into()).map(|bits| f64::from_bits(*bits))
    };
    numbers(left).zip(numbers(right))
}

fn number(registers: &Window, index: usize) -> f64 {
    f64::from_bits(registers.get(index).copied().unwrap_or(0))
}

fn fill<const WIDTH: usize>(registers: &mut Window, to: Register, values: &[f64; WIDTH]) {
    set_row(registers, to, values.map(f64::to_bits));
}
