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

impl NameId {
    pub(crate) fn index(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

/// All names of a program, without regard to case.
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
    /// In lower case.
    text: Box<str>,
    /// The name added to the same place before this one.
    previous: Option<NameId>,
}

impl Names {
    /// The number of a name, which is added if it is new.
    pub(crate) fn add(&mut self, name: &str) -> NameId {
        let text = name.to_ascii_lowercase();
        let (found, steps) = self.search(&text);
        if steps > MAX_STEPS && self.keyed.is_none() {
            self.keyed = Some(RandomState::new());
            self.arrange(self.places.len());
        }
        if let Some(id) = found {
            return id;
        }
        // Each name takes at least one byte of a script, and the positions in
        // all scripts together fit in 32 bits.
        let id = NameId(u32::try_from(self.entries.len()).unwrap_or(u32::MAX));
        let (text, previous) = (text.into(), None);
        self.entries.push(Entry { text, previous });
        if self.entries.len() > self.places.len() {
            self.arrange((self.places.len() * 2).max(64));
        } else {
            self.link(id);
        }
        id
    }

    /// The number of a name, if it was added.
    pub(crate) fn find(&self, name: &str) -> Option<NameId> {
        self.search(&name.to_ascii_lowercase()).0
    }

    /// Finds a name in lower case, and tells how many others were passed.
    fn search(&self, text: &str) -> (Option<NameId>, usize) {
        let mut steps = 0;
        let mut next = self.places.get(self.place(text)).copied().flatten();
        while let Some(id) = next {
            let Some(entry) = self.entries.get(id.index()) else {
                break;
            };
            if *entry.text == *text {
                return (Some(id), steps);
            }
            steps += 1;
            next = entry.previous;
        }
        (None, steps)
    }

    /// Where a name in lower case belongs.
    fn place(&self, text: &str) -> usize {
        let hash = self.keyed.as_ref().map_or_else(
            || FxBuildHasher.hash_one(text),
            |keyed| keyed.hash_one(text),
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
        let text = self.entries.get(id.index()).map(|entry| &*entry.text);
        let place = self.place(text.unwrap_or_default());
        if let (Some(entry), Some(place)) =
            (self.entries.get_mut(id.index()), self.places.get_mut(place))
        {
            entry.previous = place.replace(id);
        }
    }
}

#[cfg(test)]
mod tests;
