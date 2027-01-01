//! Calls of the functions that every text has.

use std::borrow::Cow;

use super::run::{Shared, Stop, Window, int, int_to_bits, uint};
use crate::bytecode::Register;
use crate::text::search::{self, Replaced};
use crate::text::{self, TextFunction, number};
use crate::types::Type;

/// What a function of a text gives.
enum Made<'text> {
    /// The bits of a number.
    Number(u64),
    /// A part of the text.
    Part(&'text [u8]),
    /// A part of the text and what comes behind it.
    Two(&'text [u8], Cow<'text, [u8]>),
    /// What a function writes that gets the text. It is never longer than the text.
    Written(fn(&[u8], &mut Vec<u8>)),
    Replaced(Replaced<'text>),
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
        let length = self.texts.get(uint(registers, from)).len();
        // The most bytes that it looks at. A few are no work.
        let mut work = match function {
            TextFunction::Length
            | TextFunction::IsEmpty
            | TextFunction::IsNotEmpty
            | TextFunction::Left
            | TextFunction::Mid
            | TextFunction::CharAt
            | TextFunction::CharCodeAt
            | TextFunction::ByteAt
            | TextFunction::Compare
            | TextFunction::CompareNoCase
            | TextFunction::Truncate
            | TextFunction::Remove
            | TextFunction::AppendCharacter => 0,
            TextFunction::CodePointCount
            | TextFunction::IndexOf
            | TextFunction::LastIndexOf
            | TextFunction::RightIndexOf
            | TextFunction::Filter
            | TextFunction::IsInt
            | TextFunction::IsDouble
            | TextFunction::ToInt
            | TextFunction::ToDouble
            | TextFunction::Replace
            | TextFunction::Substitute
            | TextFunction::DeleteLastCharacter
            | TextFunction::StripLeft
            | TextFunction::StripRight
            | TextFunction::StripLeftRight => length,
        };
        for (index, parameter) in (1..).zip(function.parameters()) {
            if parameter.1 == Type::String {
                work += self.texts.get(uint(registers, at(index))).len();
            }
        }
        self.count_work(work)?;
        if let TextFunction::IndexOf
        | TextFunction::LastIndexOf
        | TextFunction::RightIndexOf
        | TextFunction::Replace
        | TextFunction::Substitute = function
        {
            let searched = self.texts.get(uint(registers, at(1)));
            if !self.has_room(search::memory_for(searched))? {
                return Ok(None);
            }
        }
        let made = self.made(function, registers, at);
        let most = match &made {
            Made::Number(bits) => return Ok(Some(*bits)),
            // Nothing is left out.
            Made::Part(part) if part.len() == length => {
                return Ok(Some(uint(registers, from).into()));
            }
            Made::Part(part) => part.len(),
            Made::Two(first, second) => first.len() + second.len(),
            Made::Written(_) => length,
            Made::Replaced(it) => it.length,
        };
        if !self.has_room(most)? {
            return Ok(None);
        }
        let mut text = Vec::with_capacity(most);
        match made {
            Made::Number(_) => {}
            Made::Part(part) => text.extend_from_slice(part),
            Made::Two(first, second) => {
                text.extend_from_slice(first);
                text.extend_from_slice(&second);
            }
            Made::Written(write) => write(self.texts.get(uint(registers, from)), &mut text),
            Made::Replaced(it) => it.write(&mut text),
        }
        self.count_new(text.len())?;
        self.texts.add(text).map(|it| Some(it.into()))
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
        let whole = |position: usize| i32::try_from(position).unwrap_or(i32::MAX);
        let number = match function {
            TextFunction::Length => whole(text.len()),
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
            TextFunction::IndexOf => {
                let from = int(registers, at(2)).max(0).unsigned_abs() as usize;
                search::first_start(text, other(), from).map_or(-1, whole)
            }
            // QUIRK(lastindexof-gives-the-end): seen in UZDoom 5.0.4.
            TextFunction::LastIndexOf => {
                let end = search::last_end(text::part(text, 0, position(2)), other());
                end.and_then(|it| it.checked_sub(1)).map_or(-1, whole)
            }
            TextFunction::RightIndexOf => {
                let pattern = other();
                let end = i64::from(int(registers, at(2))).cast_unsigned();
                // QUIRK(rightindexof-with-a-negative-end): only the sum tells whether it
                // is inside. Seen in UZDoom 5.0.4.
                let end = end.wrapping_add(pattern.len() as u64);
                let end = usize::try_from(end).unwrap_or(usize::MAX);
                let end = search::last_end(text::part(text, 0, end), pattern);
                end.map_or(-1, |it| whole(it - pattern.len()))
            }
            TextFunction::IsInt => number::is_int(text).into(),
            TextFunction::IsDouble => number::is_double(text).into(),
            TextFunction::ToInt => number::to_int(text, int(registers, at(1))),
            TextFunction::ToDouble => return Made::Number(number::to_double(text).to_bits()),
            TextFunction::Filter => return Made::Written(text::unescaped),
            TextFunction::Left | TextFunction::Truncate => {
                return Made::Part(text::part(text, 0, position(1)));
            }
            TextFunction::Mid => return Made::Part(text::part(text, position(1), position(2))),
            TextFunction::CharAt => return Made::Part(text::part(text, position(1), 1)),
            TextFunction::Remove => {
                let (start, rest) = (position(1), position(1).saturating_add(position(2)));
                let rest = text.get(rest..).unwrap_or_default();
                return Made::Two(text::part(text, 0, start), rest.into());
            }
            TextFunction::AppendCharacter => {
                let character = text::encoded(int(registers, at(1)));
                return Made::Two(text, character.into());
            }
            TextFunction::DeleteLastCharacter => return Made::Part(text::without_last(text)),
            TextFunction::StripLeft => {
                return Made::Part(text::stripped(text, other(), true, false));
            }
            TextFunction::StripRight => {
                return Made::Part(text::stripped(text, other(), false, true));
            }
            TextFunction::StripLeftRight => {
                return Made::Part(text::stripped(text, other(), true, true));
            }
            TextFunction::Replace | TextFunction::Substitute => {
                let with = self.texts.get(uint(registers, at(2)));
                return match Replaced::new(text, other(), with) {
                    Some(it) => Made::Replaced(it),
                    None => Made::Part(text),
                };
            }
        };
        Made::Number(int_to_bits(number))
    }
}
