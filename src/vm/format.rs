//! Texts that a script makes with a format.

use super::run::{Shared, Stop, Window, double, get, int, uint};
use super::session::CallError;
use crate::bytecode::Register;
use crate::format::template::{Mistake, Value, write};
use crate::text::Joined;

/// Filling a place takes at most as long as making this many bytes.
const WORK_OF_PLACE: usize = 4096;

impl Shared {
    /// Makes a text with a format that stands in a register, and with the values of
    /// these kinds behind it. Gives its number. Without one, unused texts have to be
    /// freed first.
    // On its own, so that the loop stays small for all other instructions.
    #[inline(never)]
    pub(super) fn format(
        &mut self,
        registers: &Window,
        from: Register,
        kinds: &[Joined],
    ) -> Result<Option<u32>, Stop> {
        let length = self.texts.get(uint(registers, from)).len();
        self.count_work(length)?;
        let format = self.texts.get(uint(registers, from));
        // One place can be used again and again, so the values do not limit it.
        let places = format.iter().filter(|it| **it == b'%').count();
        self.count_work(places.saturating_mul(WORK_OF_PLACE))?;
        let mut values = Vec::with_capacity(kinds.len());
        let mut next = from;
        for kind in kinds {
            next = Register(next.0.saturating_add(1));
            let width = match kind {
                Joined::Text | Joined::NewText => {
                    values.push(Value::Text(self.texts.get(uint(registers, next))));
                    continue;
                }
                Joined::Name => {
                    values.push(Value::Text(self.names.get(uint(registers, next))));
                    continue;
                }
                // QUIRK(a-format-forgets-that-a-uint-has-no-sign): seen in UZDoom 5.0.4.
                Joined::Int | Joined::Uint => {
                    values.push(Value::Int(int(registers, next)));
                    continue;
                }
                Joined::Object => {
                    values.push(Value::Object(get(registers, next)));
                    continue;
                }
                Joined::Double => 1,
                Joined::Vector2 => 2,
                Joined::Vector3 => 3,
                Joined::Vector4 => 4,
            };
            let last = next.0.saturating_add(width - 1);
            values.extend((next.0..=last).map(|it| Value::Double(double(registers, Register(it)))));
            next = Register(last);
        }
        let format = self.texts.get(uint(registers, from));
        let mut text = Vec::new();
        match write(format, &values, self.available(), &mut text) {
            Ok(()) => {}
            Err(Mistake::TooLong) if self.texts.has_new() => return Ok(None),
            Err(Mistake::TooLong) => return Err(Stop::Memory),
            Err(Mistake::InScript(message)) => {
                return Err(Stop::Other(Box::new(CallError::wrong_format(&message))));
            }
        }
        text.shrink_to_fit();
        if !self.has_room(text.len())? {
            return Ok(None);
        }
        self.count_new(text.len())?;
        self.texts.add(text).map(Some)
    }
}

#[cfg(test)]
mod tests;
