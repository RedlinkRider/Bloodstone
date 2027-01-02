//! The names of a session.

use std::cmp::Ordering;
use std::fmt::{self, Display, Formatter};
use std::hash::{Hash, Hasher};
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

/// A `name` of a script, such as `'Imp'`.
///
/// Names are the same in any case, here as in scripts. [`as_str`](Self::as_str) tells
/// how this one is spelled, which is how it was written first. It belongs to no
/// session, so a game can make one once and use it everywhere.
///
/// The default is `'None'`, which an unset variable has too. The empty name `''` is
/// another one, as in scripts.
///
/// ```
/// use bloodstone::{Limits, Name, Natives, Package, Program, Session};
///
/// let script = "class Rules {
///     static name Drop(name monster) { return monster == 'Imp' ? 'Clip' : 'None'; }
/// }";
/// let program = Program::load(&[Package::new("rules.zs", script)])?;
/// let drop = program.function::<(Name,), Name>("Rules", "Drop")?;
/// let mut session = Session::start(&program, &Natives::new(), Limits::default())?;
///
/// assert_eq!(session.call(&drop, (Name::new("IMP"),), &mut ())?, "clip");
/// assert!(session.call(&drop, (Name::new("Demon"),), &mut ())?.is_none());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct Name(Arc<str>);

impl Name {
    /// A name with this spelling.
    #[must_use]
    pub fn new(spelling: &str) -> Self {
        Self(spelling.into())
    }

    /// How it is spelled, with `�` for what is not UTF-8.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Whether it is `'None'`, which stands for no name.
    #[must_use]
    pub fn is_none(&self) -> bool {
        NameValue::is_none(self.0.as_bytes())
    }

    /// Each byte as it is compared.
    fn compared(&self) -> impl Iterator<Item = u8> {
        self.0.bytes().map(|it| it.to_ascii_lowercase())
    }
}

impl Default for Name {
    fn default() -> Self {
        Self::new("None")
    }
}

impl From<&str> for Name {
    fn from(spelling: &str) -> Self {
        Self::new(spelling)
    }
}

impl Display for Name {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(&self.0)
    }
}

impl PartialEq for Name {
    fn eq(&self, other: &Self) -> bool {
        *self == *other.0
    }
}

impl Eq for Name {}

impl PartialEq<str> for Name {
    fn eq(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }
}

impl PartialEq<&str> for Name {
    fn eq(&self, other: &&str) -> bool {
        *self == **other
    }
}

impl Ord for Name {
    fn cmp(&self, other: &Self) -> Ordering {
        self.compared().cmp(other.compared())
    }
}

impl PartialOrd for Name {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Hash for Name {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.compared().for_each(|it| state.write_u8(it));
        // So that two names behind each other are not the same as two others.
        state.write_u8(0xff);
    }
}

/// How much memory a name of the host takes.
pub(super) fn bytes_for(name: &Name) -> usize {
    name.0.len().saturating_add(NAME_BYTES)
}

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
        let known = u32::try_from(self.known.count()).unwrap_or(u32::MAX);
        match number.checked_sub(known) {
            None | Some(0) => self.known.spelling(NameValue(number)),
            Some(made) => self.made.spelling(NameValue(made)),
        }
    }

    fn find(&self, name: &[u8]) -> Option<u32> {
        let known = self.known.find_value(name);
        known.map(|it| it.0).or_else(|| {
            let number = self.made.find(name).map(NameValue::of)?;
            number
                .0
                .checked_add(u32::try_from(self.known.count()).ok()?)
        })
    }

    /// Adds a name that is not there yet. There has to be memory for it.
    fn add(&mut self, name: &[u8]) -> Result<u32, Stop> {
        self.made.add(name);
        self.bytes += name.len() + NAME_BYTES;
        // There are too many only if the limit for memory is as large.
        self.find(name).ok_or(Stop::Memory)
    }

    /// The number of a name of the host, which is added if it is new. There has to be
    /// memory for it.
    pub(super) fn number(&mut self, name: &Name) -> Result<u32, Stop> {
        let name = name.0.as_bytes();
        self.find(name).map_or_else(|| self.add(name), Ok)
    }
}

impl Shared {
    /// The number of the name with this text. Without one, unused texts have to be
    /// freed first.
    // QUIRK(a-name-can-be-empty): but not one that was a text. Seen in UZDoom 5.0.4.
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
        self.names.add(self.texts.get(text)).map(Some)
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
