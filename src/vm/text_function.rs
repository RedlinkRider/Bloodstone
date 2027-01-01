//! Calls of the functions that every text has.

use std::borrow::Cow;

use super::run::{Shared, Stop, Window, int, int_to_bits, uint};
use crate::bytecode::Register;
use crate::text::case::Case;
use crate::text::search::{self, Replaced};
use crate::text::{self, TextFunction, number};
use crate::types::Type;

/// What a function of a text gives.
enum Made<'text> {
    /// The bits of a number.
    Number(u64),
    /// Those of two numbers.
    Two(u64, u64),
    /// A part of the text.
    Part(&'text [u8]),
    /// A part of the text and what comes behind it.
    Joined(&'text [u8], Cow<'text, [u8]>),
    /// How long the new text is at most, and the function that writes it.
    Written(usize, fn(&[u8], &mut Vec<u8>)),
    Replaced(Replaced<'text>),
}

impl Shared {
    /// Calls a function whose text and arguments stand from a register on. Gives
    /// the bits of its results, usually of one. Without them, unused texts have to be
    /// freed first.
    pub(super) fn call_text(
        &mut self,
        function: TextFunction,
        registers: &Window,
        from: Register,
    ) -> Result<Option<(u64, Option<u64>)>, Stop> {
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
            | TextFunction::AppendCharacter
            | TextFunction::CharUpper
            | TextFunction::CharLower
            | TextFunction::GetNextCodePoint => 0,
            // These have an instruction of their own.
            TextFunction::Format | TextFunction::AppendFormat => return Err(Stop::Broken),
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
            | TextFunction::StripLeftRight
            | TextFunction::ToUpper
            | TextFunction::ToLower => length,
            // It takes longer to look at a character than at a byte.
            TextFunction::MakeUpper | TextFunction::MakeLower => length.saturating_mul(16),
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
            Made::Number(bits) => return Ok(Some((*bits, None))),
            Made::Two(first, second) => return Ok(Some((*first, Some(*second)))),
            // Nothing is left out.
            Made::Part(part) if part.len() == length => {
                return Ok(Some((uint(registers, from).into(), None)));
            }
            Made::Part(part) => part.len(),
            Made::Joined(first, second) => first.len() + second.len(),
            Made::Written(most, _) => *most,
            Made::Replaced(it) => it.length,
        };
        if !self.has_room(most)? {
            return Ok(None);
        }
        let mut text = Vec::with_capacity(most);
        match made {
            Made::Number(_) | Made::Two(..) => {}
            Made::Part(part) => text.extend_from_slice(part),
            Made::Joined(first, second) => {
                text.extend_from_slice(first);
                text.extend_from_slice(&second);
            }
            Made::Written(_, write) => write(self.texts.get(uint(registers, from)), &mut text),
            Made::Replaced(it) => it.write(&mut text),
        }
        self.count_new(text.len())?;
        self.texts.add(text).map(|it| Some((it.into(), None)))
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
            TextFunction::CharUpper => Case::Upper.of(int(registers, at(0))),
            TextFunction::CharLower => Case::Lower.of(int(registers, at(0))),
            TextFunction::GetNextCodePoint => {
                let position = int(registers, at(1));
                let start = usize::try_from(position).ok();
                let next = start.and_then(|it| text::first_character(text.get(it..)?));
                let (character, length) = next.unwrap_or((0, 1));
                let length = i32::try_from(length).unwrap_or(1);
                let next = position.saturating_add(length);
                return Made::Two(int_to_bits(character), int_to_bits(next));
            }
            TextFunction::MakeUpper => {
                let length = Case::Upper.length(text);
                return Made::Written(length, |text, to| Case::Upper.write(text, to));
            }
            TextFunction::MakeLower => {
                let length = Case::Lower.length(text);
                return Made::Written(length, |text, to| Case::Lower.write(text, to));
            }
            // QUIRK(other-functions-change-only-a-to-z): seen in UZDoom 5.0.4.
            TextFunction::ToUpper => {
                return Made::Written(text.len(), |text, to| {
                    to.extend(text.iter().map(u8::to_ascii_uppercase));
                });
            }
            TextFunction::ToLower => {
                return Made::Written(text.len(), |text, to| {
                    to.extend(text.iter().map(u8::to_ascii_lowercase));
                });
            }
            TextFunction::IsInt => number::is_int(text).into(),
            TextFunction::IsDouble => number::is_double(text).into(),
            TextFunction::ToInt => number::to_int(text, int(registers, at(1))),
            TextFunction::ToDouble => return Made::Number(number::to_double(text).to_bits()),
            TextFunction::Filter => return Made::Written(text.len(), text::unescaped),
            TextFunction::Format | TextFunction::AppendFormat => return Made::Part(text),
            TextFunction::Left | TextFunction::Truncate => {
                return Made::Part(text::part(text, 0, position(1)));
            }
            TextFunction::Mid => return Made::Part(text::part(text, position(1), position(2))),
            TextFunction::CharAt => return Made::Part(text::part(text, position(1), 1)),
            TextFunction::Remove => {
                let (start, rest) = (position(1), position(1).saturating_add(position(2)));
                let rest = text.get(rest..).unwrap_or_default();
                return Made::Joined(text::part(text, 0, start), rest.into());
            }
            TextFunction::AppendCharacter => {
                let character = text::encoded(int(registers, at(1)));
                return Made::Joined(text, character.into());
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
