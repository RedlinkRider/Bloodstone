//! Where something stands in the scripts being loaded.

use std::ops::Range;

/// The largest script that is read. UZDoom has no such limit, but a position
/// has to fit in 32 bits, and a script must not use up the memory. All of
/// UZDoom's own scripts together are far smaller.
const MAX_SCRIPT_BYTES: usize = 16 * 1024 * 1024;

/// A piece of script text, as byte positions counted through all files of one
/// load, so that it also tells which file it is in.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Span {
    pub(crate) start: u32,
    pub(crate) end: u32,
}

/// The names and line starts of all files of one load, but not their text.
#[derive(Debug, Default)]
pub(crate) struct Sources {
    files: Vec<File>,
}

#[derive(Debug)]
struct File {
    name: String,
    /// Where each line starts. The first entry is the start of the file.
    lines: Vec<u32>,
    end: u32,
}

/// A script that is too large, alone or together with those before it.
#[derive(Debug)]
pub(crate) struct TooLarge;

impl Sources {
    /// Adds a file and returns the span of its whole text.
    pub(crate) fn add(&mut self, name: &str, text: &str) -> Result<Span, TooLarge> {
        // One position is left free after each file, so that its end, where an
        // error may stand, belongs to it alone.
        let start = self.files.last().map_or(0, |file| file.end + 1);
        let length = u32::try_from(text.len()).map_err(|_| TooLarge)?;
        let end = start.checked_add(length).ok_or(TooLarge)?;
        if text.len() > MAX_SCRIPT_BYTES || end == u32::MAX {
            return Err(TooLarge);
        }
        let starts = (start + 1..).zip(text.bytes());
        let lines = starts.filter_map(|(next, byte)| (byte == b'\n').then_some(next));
        self.files.push(File {
            name: name.to_owned(),
            lines: std::iter::once(start).chain(lines).collect(),
            end,
        });
        Ok(Span { start, end })
    }

    /// The file name and line, counted from 1, where `span` starts.
    pub(crate) fn locate(&self, span: Span) -> (&str, usize) {
        let index = self.files.partition_point(|file| file.end < span.start);
        self.files.get(index).map_or(("", 0), |file| {
            let line = file.lines.partition_point(|&start| start <= span.start);
            (&file.name, line)
        })
    }

    /// Whether a place is in the first file, which is built in.
    pub(crate) fn is_built_in(&self, span: Span) -> bool {
        self.files.first().is_some_and(|it| span.start <= it.end)
    }

    /// The bytes that `span` covers, counted from the start of its file.
    pub(crate) fn range(&self, span: Span) -> Range<usize> {
        let index = self.files.partition_point(|file| file.end < span.start);
        let first = self.files.get(index).and_then(|file| file.lines.first());
        let within = |position: u32| {
            let offset = position.saturating_sub(first.copied().unwrap_or(0));
            usize::try_from(offset).unwrap_or(0)
        };
        within(span.start)..within(span.end)
    }
}

#[cfg(test)]
mod tests;
