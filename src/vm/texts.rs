//! The texts of a session.

use std::fmt::Arguments;
use std::io::Write;
use std::sync::Arc;

use super::run::{Shared, Stop, Window, double, get, int, set, uint};
use crate::bytecode::{Instruction, Register};
use crate::format::write_fixed;
use crate::text::Joined;

/// All texts that scripts can have. Each has a number, and 0 is the empty one.
/// A text never changes while two places can have its number.
#[derive(Debug, Default)]
pub(super) struct Texts {
    /// Those of the program.
    constants: Arc<Vec<Arc<[u8]>>>,
    /// Those that scripts have made, whose numbers come behind. None is empty,
    /// except in a place that is free.
    made: Vec<Vec<u8>>,
    /// The numbers of free places.
    free: Vec<u32>,
    /// How much memory all that were made take.
    bytes: usize,
    /// Only for a moment: the numbers that become part of a text.
    written: Vec<u8>,
}

/// What a text takes besides its bytes, with some room for the administration of
/// the memory.
const TEXT_BYTES: usize = size_of::<Vec<u8>>() + 16;

impl Texts {
    pub(super) fn new(constants: Arc<Vec<Arc<[u8]>>>) -> Self {
        Self {
            constants,
            ..Self::default()
        }
    }

    pub(super) const fn bytes(&self) -> usize {
        self.bytes
    }

    pub(super) fn get(&self, number: u32) -> &[u8] {
        if let Some(text) = self.constants.get(number as usize) {
            return text;
        }
        let place = self.place(number);
        let text = place.and_then(|it| self.made.get(it));
        text.map(|it| &**it).unwrap_or_default()
    }

    /// The place of a text that a script has made.
    fn place(&self, number: u32) -> Option<usize> {
        (number as usize).checked_sub(self.first())
    }

    /// The number of the first text that a script makes.
    fn first(&self) -> usize {
        self.constants.len().max(1)
    }

    /// Gives a new text a number.
    fn add(&mut self, text: Vec<u8>) -> Result<u32, Stop> {
        if text.is_empty() {
            return Ok(0);
        }
        let bytes = text.capacity() + TEXT_BYTES;
        let number = if let Some(number) = self.free.pop() {
            let place = self.place(number).and_then(|it| self.made.get_mut(it));
            *place.ok_or(Stop::Broken)? = text;
            number
        } else {
            let number = u32::try_from(self.first() + self.made.len());
            let number = number.map_err(|_| Stop::Memory)?;
            self.made.push(text);
            number
        };
        self.bytes += bytes;
        Ok(number)
    }

    /// Takes away a text that a script has made, and frees its number.
    fn take(&mut self, number: u32) -> Vec<u8> {
        let place = self.place(number).and_then(|it| self.made.get_mut(it));
        let Some(text) = place.filter(|it| !it.is_empty()) else {
            return Vec::new();
        };
        let text = std::mem::take(text);
        self.bytes -= text.capacity() + TEXT_BYTES;
        self.free.push(number);
        text
    }

    /// Appends a value, which can be a text.
    fn append(&mut self, registers: &Window, from: Register, kind: Joined, text: &mut Vec<u8>) {
        if matches!(kind, Joined::Text | Joined::NewText) {
            let number = uint(registers, from);
            text.extend(self.get(number));
            if kind == Joined::NewText {
                self.take(number);
            }
            return;
        }
        self.written.clear();
        write_value(registers, from, kind, &mut self.written);
        text.reserve_exact(self.written.len());
        text.extend(&self.written);
    }
}

/// How many bytes are as much work as one instruction.
const BYTES_PER_INSTRUCTION: usize = 32;

/// How many bytes it is as much work to make any text as to copy.
const WORK_OF_TEXT: usize = 512;

impl Shared {
    /// Counts the work with that many bytes as instructions, so that a script
    /// cannot run for ever with a few that take long.
    fn count_work(&mut self, bytes: usize) -> Result<(), Stop> {
        let work = u64::try_from(bytes / BYTES_PER_INSTRUCTION).unwrap_or(u64::MAX);
        let left = self.instructions_left.checked_sub(work);
        self.instructions_left = left.ok_or(Stop::Instructions)?;
        Ok(())
    }

    /// Makes a text of two values and gives its number.
    fn join(&mut self, registers: &Window, parts: [(Register, Joined); 2]) -> Result<u32, Stop> {
        let length = |(from, kind): (Register, Joined)| match kind {
            Joined::Text | Joined::NewText => self.texts.get(uint(registers, from)).len(),
            // Most are shorter.
            _ => 16,
        };
        let [left, right] = parts.map(length);
        if left + right + TEXT_BYTES > self.available() {
            return Err(Stop::Memory);
        }
        self.count_work(left + right + WORK_OF_TEXT)?;
        // Nothing else has a new one, so it can grow.
        let (mut text, rest) = match parts {
            [(from, Joined::NewText), rest] => {
                let mut text = self.texts.take(uint(registers, from));
                text.reserve_exact(right);
                (text, &[rest][..])
            }
            _ => (Vec::with_capacity(left + right), &parts[..]),
        };
        for (from, kind) in rest {
            self.texts.append(registers, *from, *kind, &mut text);
        }
        self.texts.add(text)
    }
}

/// Writes a value that is no text.
fn write_value(registers: &Window, from: Register, kind: Joined, text: &mut Vec<u8>) {
    let width = match kind {
        Joined::Vector2 => 2,
        Joined::Vector3 => 3,
        Joined::Vector4 => 4,
        Joined::Double => return write_fixed(double(registers, from), DECIMALS, text),
        Joined::Int => return append(text, format_args!("{}", int(registers, from))),
        Joined::Uint => return append(text, format_args!("{}", uint(registers, from))),
        // QUIRK(an-object-in-a-text-is-a-number): seen in UZDoom 5.0.4.
        Joined::Object => {
            return match get(registers, from) {
                0 => text.extend(b"null"),
                number => append(text, format_args!("{number:016x}")),
            };
        }
        Joined::Text | Joined::NewText => return,
    };
    for index in 0..width {
        text.extend(if index == 0 { "(" } else { ", " }.bytes());
        let from = Register(from.0.saturating_add(index));
        write_fixed(double(registers, from), DECIMALS, text);
    }
    text.push(b')');
}

/// How many digits a fraction has behind the point.
const DECIMALS: usize = 5;

fn append(text: &mut Vec<u8>, shown: Arguments<'_>) {
    // There is always room in memory for it.
    let _written = text.write_fmt(shown);
}

/// Carries out an instruction that works with text.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_text(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<(), Stop> {
    match instruction {
        Instruction::CompareText {
            to,
            left,
            right,
            relation,
        } => {
            let (left, right) = (uint(registers, left), uint(registers, right));
            let least = [left, right].map(|it| shared.texts.get(it).len());
            shared.count_work(least.into_iter().min().unwrap_or(0))?;
            let is_so = relation.holds(shared.texts.get(left), shared.texts.get(right));
            set(registers, to, is_so.into());
        }
        Instruction::JoinText {
            to,
            left,
            left_kind,
            right,
            right_kind,
        } => {
            let number = shared.join(registers, [(left, left_kind), (right, right_kind)])?;
            set(registers, to, number.into());
        }
        _ => return Err(Stop::Broken),
    }
    Ok(())
}

#[cfg(test)]
mod tests;
