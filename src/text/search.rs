//! Finding a text in another, in time that grows only with the length of both.
// Comparing at every position would let a hostile script take their product.

/// Finds a pattern of at least one byte.
struct Search<'text> {
    pattern: &'text [u8],
    /// For each start of the pattern: how long its longest end is that is also a
    /// start of the pattern, other than itself.
    repeated: Vec<usize>,
}

impl<'text> Search<'text> {
    fn new(pattern: &'text [u8]) -> Self {
        let mut search = Self {
            pattern,
            repeated: Vec::with_capacity(pattern.len()),
        };
        let mut matched = 0;
        for (index, byte) in pattern.iter().enumerate() {
            if index > 0 {
                matched = search.step(matched, *byte);
            }
            search.repeated.push(matched);
        }
        search
    }

    /// How much of the pattern stands at the end of a text that goes on with this
    /// byte, if that much stood there before.
    fn step(&self, mut matched: usize, byte: u8) -> usize {
        while matched > 0 && self.pattern.get(matched) != Some(&byte) {
            matched = self.repeated.get(matched - 1).copied().unwrap_or(0);
        }
        matched + usize::from(self.pattern.get(matched) == Some(&byte))
    }

    /// Where the pattern ends in a text, also if one begins inside another.
    fn ends(&self, text: &[u8]) -> impl Iterator<Item = usize> {
        let mut matched = 0;
        (1..).zip(text).filter_map(move |(end, byte)| {
            matched = self.step(matched, *byte);
            (matched == self.pattern.len()).then_some(end)
        })
    }
}

/// How many bytes looking for a pattern needs.
pub(crate) const fn memory_for(pattern: &[u8]) -> usize {
    pattern.len().saturating_mul(size_of::<usize>())
}

/// Where a pattern begins first, from a position on.
pub(crate) fn first_start(text: &[u8], pattern: &[u8], from: usize) -> Option<usize> {
    if from > 0 && from >= text.len() {
        return None;
    }
    if pattern.is_empty() {
        return Some(from);
    }
    let end = Search::new(pattern).ends(text.get(from..)?).next()?;
    Some(from + end - pattern.len())
}

/// Where a pattern ends last.
pub(crate) fn last_end(text: &[u8], pattern: &[u8]) -> Option<usize> {
    if pattern.is_empty() {
        return Some(text.len());
    }
    Search::new(pattern).ends(text).last()
}

#[cfg(test)]
mod tests;
