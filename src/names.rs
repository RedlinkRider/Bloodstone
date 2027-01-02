//! Names as numbers, so that later steps compare and find them quickly.

use std::hash::{BuildHasher, RandomState};

use rustc_hash::FxBuildHasher;

/// How many names a search may pass before the table distrusts its hashing.
/// Ordinary names stay far below it: a place holds one name on average.
const MAX_STEPS: usize = 32;

/// The number of a name. Two names are the same in ZScript exactly if their
/// numbers are. They count up in the order in which names were added.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct NameId(u32);

/// A name as a value of a script. 0 is `'None'`, which stands for no name.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct NameValue(pub(crate) u32);

impl NameValue {
    pub(crate) const NONE: Self = Self(0);

    /// Whether a name with this spelling is no name.
    pub(crate) const fn is_none(name: &[u8]) -> bool {
        name.eq_ignore_ascii_case(b"None")
    }

    /// The value of a name in the table.
    pub(crate) const fn of(id: NameId) -> Self {
        Self(id.0.saturating_add(1))
    }

    /// The opposite of [`Self::of`].
    pub(crate) fn id(self) -> Option<NameId> {
        self.0.checked_sub(1).map(NameId)
    }
}

impl NameId {
    pub(crate) fn index(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

/// A table of names, without regard to case.
///
/// `rustc-hash` is fast but predictable: a hostile script can choose names
/// that all belong in the same place, so that each search passes all of them.
/// When a search gets too long, the table therefore changes to the hashing of
/// the standard library, whose random key no script can know.
#[derive(Debug, Default)]
pub(crate) struct Names {
    entries: Vec<Entry>,
    /// The last name added to each place. Their count is a power of two.
    places: Vec<Option<NameId>>,
    /// Set once the names look hostile.
    keyed: Option<RandomState>,
}

#[derive(Debug)]
struct Entry {
    /// As it was spelled when it was added.
    text: Box<[u8]>,
    /// The name added to the same place before this one.
    previous: Option<NameId>,
}

impl Names {
    /// The number of a name, which is added if it is new.
    pub(crate) fn add(&mut self, name: impl AsRef<[u8]>) -> NameId {
        let name = name.as_ref();
        let (found, steps) = self.search(name);
        if steps > MAX_STEPS && self.keyed.is_none() {
            self.keyed = Some(RandomState::new());
            self.arrange(self.places.len());
        }
        if let Some(id) = found {
            return id;
        }
        // Each name of a program takes at least one byte of a script, and the positions
        // in all scripts together fit in 32 bits. Those of a session need memory.
        let id = NameId(u32::try_from(self.entries.len()).unwrap_or(u32::MAX));
        let (text, previous) = (name.into(), None);
        self.entries.push(Entry { text, previous });
        if self.entries.len() > self.places.len() {
            self.arrange((self.places.len() * 2).max(64));
        } else {
            self.link(id);
        }
        id
    }

    /// A name as a value of a script, which is added if it is new.
    pub(crate) fn value(&mut self, name: &[u8]) -> NameValue {
        if NameValue::is_none(name) {
            NameValue::NONE
        } else {
            NameValue::of(self.add(name))
        }
    }

    /// The same without adding it.
    pub(crate) fn find_value(&self, name: &[u8]) -> Option<NameValue> {
        if NameValue::is_none(name) {
            return Some(NameValue::NONE);
        }
        self.find(name).map(NameValue::of)
    }

    /// The number of a name, if it was added.
    pub(crate) fn find(&self, name: impl AsRef<[u8]>) -> Option<NameId> {
        self.search(name.as_ref()).0
    }

    /// A name as it was spelled when it was added.
    pub(crate) fn text(&self, id: NameId) -> Option<&[u8]> {
        self.entries.get(id.index()).map(|it| &*it.text)
    }

    /// The same for a value of a script. It is empty for one that is not in the table.
    pub(crate) fn spelling(&self, name: NameValue) -> &[u8] {
        let Some(id) = name.id() else {
            return b"None";
        };
        self.text(id).unwrap_or_default()
    }

    pub(crate) const fn count(&self) -> usize {
        self.entries.len()
    }

    /// Finds a name, and tells how many others were passed.
    fn search(&self, name: &[u8]) -> (Option<NameId>, usize) {
        let mut steps = 0;
        let mut next = self.places.get(self.place(name)).copied().flatten();
        while let Some(id) = next {
            let Some(entry) = self.entries.get(id.index()) else {
                break;
            };
            if entry.text.eq_ignore_ascii_case(name) {
                return (Some(id), steps);
            }
            steps += 1;
            next = entry.previous;
        }
        (None, steps)
    }

    /// Where a name belongs.
    fn place(&self, name: &[u8]) -> usize {
        let name = name.to_ascii_lowercase();
        let hash = self.keyed.as_ref().map_or_else(
            || FxBuildHasher.hash_one(&name),
            |keyed| keyed.hash_one(&name),
        );
        let last = u64::try_from(self.places.len().saturating_sub(1)).unwrap_or(u64::MAX);
        usize::try_from(hash & last).unwrap_or(0)
    }

    /// Puts every name in its place again, among `count` places.
    fn arrange(&mut self, count: usize) {
        self.places = vec![None; count];
        for id in (0..).map(NameId).take(self.entries.len()) {
            self.link(id);
        }
    }

    /// Puts a name in its place, before those that are there already.
    fn link(&mut self, id: NameId) {
        let place = self.place(self.text(id).unwrap_or_default());
        if let (Some(entry), Some(place)) =
            (self.entries.get_mut(id.index()), self.places.get_mut(place))
        {
            entry.previous = place.replace(id);
        }
    }
}

#[cfg(test)]
mod tests;
