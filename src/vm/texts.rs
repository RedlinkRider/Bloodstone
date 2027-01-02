//! The texts of a session.

use std::fmt::Arguments;
use std::io::Write;
use std::sync::Arc;

use super::collect::LEAST_NEW;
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
    /// How much they took after the last search for unused ones.
    used: usize,
    /// How many values that search looked at.
    looked_at: usize,
    /// Whether any was made since then.
    has_new: bool,
    /// Only for a moment: the numbers that become part of a text.
    written: Vec<u8>,
}

/// What a text takes besides its bytes, with some room for the administration of
/// the memory.
const TEXT_BYTES: usize = size_of::<Vec<u8>>() + 16;

/// How much memory a text of the host takes.
pub(super) const fn bytes_for(length: usize) -> usize {
    match length {
        0 => 0,
        _ => length.saturating_add(TEXT_BYTES),
    }
}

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

    /// How much memory a text takes, if a script has made it.
    pub(super) fn bytes_of(&self, value: u64) -> usize {
        let place = u32::try_from(value).ok().and_then(|it| self.place(it));
        let text = place.and_then(|it| self.made.get(it));
        text.map_or(0, |it| it.capacity() + TEXT_BYTES)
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
    pub(super) fn add(&mut self, text: Vec<u8>) -> Result<u32, Stop> {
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
        self.has_new = true;
        Ok(number)
    }

    pub(super) const fn has_new(&self) -> bool {
        self.has_new
    }

    /// Whether it is time to look for unused texts before another one of this
    /// length is made. Right after a search it never is, as there is nothing new.
    fn is_due(&self, length: usize) -> bool {
        #[cfg(test)]
        if self.has_new && ALWAYS_DUE.get() {
            return true;
        }
        // So that searching takes no more time than making them.
        let worth = (self.looked_at * size_of::<u64>()).max(LEAST_NEW);
        let bytes = length + TEXT_BYTES;
        self.has_new && self.bytes + bytes > self.used + self.used.max(worth)
    }

    /// Frees all texts but those whose numbers are among the values. Gives how many
    /// values there are, and how many places for texts.
    // A value can be another number that only looks like that of a text. That one
    // stays for now.
    pub(super) fn sweep(&mut self, values: impl Iterator<Item = u64>) -> usize {
        let mut are_needed = vec![false; self.made.len()];
        self.looked_at = are_needed.len();
        for value in values {
            self.looked_at += 1;
            let place = usize::try_from(value).ok();
            let place = place.and_then(|it| it.checked_sub(self.first()));
            if let Some(is_needed) = place.and_then(|it| are_needed.get_mut(it)) {
                *is_needed = true;
            }
        }
        for (place, is_needed) in are_needed.into_iter().enumerate() {
            if !is_needed && let Ok(number) = u32::try_from(self.first() + place) {
                self.take(number);
            }
        }
        self.has_new = false;
        self.used = self.bytes;
        self.looked_at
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

    /// Appends a value, which can be a text but not a name.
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

#[cfg(test)]
thread_local! {
    /// Lets unused texts be freed before each new one.
    pub(super) static ALWAYS_DUE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// How many bytes are as much work as one instruction.
const BYTES_PER_INSTRUCTION: usize = 32;

/// How many bytes it is as much work to make any text as to copy.
const WORK_OF_TEXT: usize = 512;

impl Shared {
    /// Counts the work with that many bytes as instructions, so that a script
    /// cannot run for ever with a few that take long.
    pub(super) fn count_work(&mut self, bytes: usize) -> Result<(), Stop> {
        let work = u64::try_from(bytes / BYTES_PER_INSTRUCTION).unwrap_or(u64::MAX);
        let left = self.instructions_left.checked_sub(work);
        self.instructions_left = left.ok_or(Stop::Instructions)?;
        Ok(())
    }

    /// Whether another text of this length can be made. If not, unused texts have to
    /// be freed first.
    pub(super) fn has_room(&self, length: usize) -> Result<bool, Stop> {
        let available = self.available();
        let is_short = length.saturating_add(TEXT_BYTES) > available;
        if self.texts.is_due(length) || (is_short && self.has_new()) {
            return Ok(false);
        }
        if is_short {
            return Err(Stop::Memory);
        }
        Ok(true)
    }

    /// Counts the work of making a text of this length.
    pub(super) fn count_new(&mut self, length: usize) -> Result<(), Stop> {
        self.count_work(length + WORK_OF_TEXT)
    }

    /// Makes a text of two values and gives its number. Without one, unused texts
    /// have to be freed first.
    pub(super) fn join(
        &mut self,
        registers: &Window,
        parts: [(Register, Joined); 2],
    ) -> Result<Option<u32>, Stop> {
        let length = |(from, kind): (Register, Joined)| match kind {
            Joined::Text | Joined::NewText => self.texts.get(uint(registers, from)).len(),
            Joined::Name => self.names.get(uint(registers, from)).len(),
            // Most are shorter.
            _ => 16,
        };
        let [left, right] = parts.map(length);
        if !self.has_room(left + right)? {
            return Ok(None);
        }
        self.count_new(left + right)?;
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
            if *kind == Joined::Name {
                text.extend(self.names.get(uint(registers, *from)));
            } else {
                self.texts.append(registers, *from, *kind, &mut text);
            }
        }
        self.texts.add(text).map(Some)
    }
}

/// Writes a value that is neither text nor name.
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
        Joined::Text | Joined::NewText | Joined::Name => return,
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

/// Carries out an instruction that works with text. Gives `false` if it did
/// nothing, as unused texts have to be freed first.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_text(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<bool, Stop> {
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
            let parts = [(left, left_kind), (right, right_kind)];
            let Some(number) = shared.join(registers, parts)? else {
                return Ok(false);
            };
            set(registers, to, number.into());
        }
        Instruction::TextToName { to, from } => {
            let Some(name) = shared.name_of_text(uint(registers, from))? else {
                return Ok(false);
            };
            set(registers, to, name.into());
        }
        Instruction::NameToText { to, from } => {
            let Some(number) = shared.text_of_name(uint(registers, from))? else {
                return Ok(false);
            };
            set(registers, to, number.into());
        }
        Instruction::Text { to, from, function } => {
            let Some((bits, second)) = shared.call_text(function, registers, from)? else {
                return Ok(false);
            };
            set(registers, to, bits);
            if let Some(bits) = second {
                set(registers, Register(to.0.saturating_add(1)), bits);
            }
        }
        _ => return Err(Stop::Broken),
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
