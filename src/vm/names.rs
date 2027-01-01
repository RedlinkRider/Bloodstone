//! The names of a session.

use std::sync::Arc;

use super::run::{Shared, Stop};
use crate::names::{NameValue, Names};

/// All names that scripts can have. Each has a number, which a [`NameValue`] holds.
/// Unlike texts, they are never freed, as a field could still have one.
#[derive(Debug, Default)]
pub(super) struct SessionNames {
    /// Those of the program.
    known: Arc<Names>,
    /// Those that scripts have made, whose numbers come behind.
    made: Names,
    /// How much memory all that were made take.
    bytes: usize,
}

/// What a name takes besides its bytes, with some room for lists that grow and for
/// the administration of the memory.
const NAME_BYTES: usize = 96;

impl SessionNames {
    pub(super) fn new(known: Arc<Names>) -> Self {
        Self {
            known,
            ..Self::default()
        }
    }

    pub(super) const fn bytes(&self) -> usize {
        self.bytes
    }

    /// The spelling of a name.
    pub(super) fn get(&self, number: u32) -> &[u8] {
        let Some(id) = NameValue(number).id() else {
            return b"None";
        };
        let made = || {
            let number = number.checked_sub(u32::try_from(self.known.count()).ok()?)?;
            self.made.text(NameValue(number).id()?)
        };
        self.known.text(id).or_else(made).unwrap_or_default()
    }

    fn find(&self, name: &[u8]) -> Option<u32> {
        if NameValue::is_none(name) {
            return Some(NameValue::NONE.0);
        }
        let known = self.known.find(name).map(|it| NameValue::of(it).0);
        known.or_else(|| {
            let number = self.made.find(name).map(NameValue::of)?;
            number
                .0
                .checked_add(u32::try_from(self.known.count()).ok()?)
        })
    }
}

impl Shared {
    /// The number of the name with this text. Without one, unused texts have to be
    /// freed first.
    // Seen in UZDoom 5.0.4: no text becomes a name that is empty itself.
    pub(super) fn name_of_text(&mut self, text: u32) -> Result<Option<u32>, Stop> {
        let length = self.texts.get(text).len();
        if length == 0 {
            return Ok(Some(NameValue::NONE.0));
        }
        self.count_new(length)?;
        let found = self.names.find(self.texts.get(text));
        if found.is_some() {
            return Ok(found);
        }
        let bytes = length + NAME_BYTES;
        if !self.has_room(bytes)? {
            return Ok(None);
        }
        let name = self.texts.get(text);
        self.names.made.add(name);
        self.names.bytes += bytes;
        // There are too many only if the limit for memory is as large.
        self.names.find(name).map(Some).ok_or(Stop::Memory)
    }

    /// The number of a text with this name. Without one, unused texts have to be freed
    /// first.
    pub(super) fn text_of_name(&mut self, name: u32) -> Result<Option<u32>, Stop> {
        let length = self.names.get(name).len();
        if !self.has_room(length)? {
            return Ok(None);
        }
        self.count_new(length)?;
        self.texts.add(self.names.get(name).to_vec()).map(Some)
    }
}

#[cfg(test)]
mod tests;
