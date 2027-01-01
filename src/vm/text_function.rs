//! Calls of the functions that every text has.

use super::run::{Shared, Stop, Window, int_to_bits, uint};
use crate::bytecode::Register;
use crate::text::{self, TextFunction};
use crate::types::Type;

/// What a function of a text gives.
enum Made<'text> {
    /// The bits of a number.
    Number(u64),
    /// A part of the text.
    Part(&'text [u8]),
}

impl Shared {
    /// Calls a function whose text and arguments stand from a register on. Gives
    /// the bits of the result. Without them, unused texts have to be freed first.
    pub(super) fn call_text(
        &mut self,
        function: TextFunction,
        registers: &Window,
        from: Register,
    ) -> Result<Option<u64>, Stop> {
        let at = |index: u8| Register(from.0.saturating_add(index));
        // Reading a few bytes is no work. For the other functions, this is the most
        // that they look at.
        let mut length = match function {
            TextFunction::CodePointCount => self.texts.get(uint(registers, from)).len(),
            _ => 0,
        };
        for (index, parameter) in (1..).zip(function.parameters()) {
            if parameter.1 == Type::String {
                length += self.texts.get(uint(registers, at(index))).len();
            }
        }
        self.count_work(length)?;
        let made = self.made(function, registers, at);
        let part = match made {
            Made::Number(bits) => return Ok(Some(bits)),
            Made::Part(part) => part,
        };
        if !self.has_room(part.len())? {
            return Ok(None);
        }
        let part = part.to_vec();
        self.count_new(part.len())?;
        self.texts.add(part).map(|it| Some(it.into()))
    }

    fn made(
        &self,
        function: TextFunction,
        registers: &Window,
        at: impl Fn(u8) -> Register,
    ) -> Made<'_> {
        let text = self.texts.get(uint(registers, at(0)));
        let other = || self.texts.get(uint(registers, at(1)));
        // QUIRK(negative-positions-in-a-text): they count as very large ones. Seen
        // in UZDoom 5.0.4.
        let position = |index| uint(registers, at(index)) as usize;
        let number = match function {
            TextFunction::Length => i32::try_from(text.len()).unwrap_or(i32::MAX),
            TextFunction::CodePointCount => text::count_characters(text),
            TextFunction::IsEmpty => text.is_empty().into(),
            TextFunction::IsNotEmpty => (!text.is_empty()).into(),
            TextFunction::ByteAt => text.get(position(1)).copied().unwrap_or(0).into(),
            TextFunction::CharCodeAt => {
                let byte = text.get(position(1)).copied().unwrap_or(0);
                // QUIRK(charcodeat-can-be-negative): seen in UZDoom 5.0.4.
                byte.cast_signed().into()
            }
            TextFunction::Compare => text::difference(text, other(), u8::clone),
            TextFunction::CompareNoCase => text::difference(text, other(), u8::to_ascii_lowercase),
            TextFunction::Left => return Made::Part(text::part(text, 0, position(1))),
            TextFunction::Mid => return Made::Part(text::part(text, position(1), position(2))),
            TextFunction::CharAt => return Made::Part(text::part(text, position(1), 1)),
        };
        Made::Number(int_to_bits(number))
    }
}
