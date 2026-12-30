//! Errors in scripts, for the people who write them.

use std::error::Error;
use std::fmt::{self, Display, Formatter};
use std::ops::Range;

use crate::source::{Sources, Span};

/// How many errors are kept. A damaged script can have one for each character.
const MAX_ERRORS: usize = 100;

/// How much of a script's own text a message quotes.
const MAX_QUOTED_CHARACTERS: usize = 40;

/// One mistake in a script, in words for its author.
///
/// It is displayed as `rules.zs:8: unexpected character`, without line breaks
/// or control characters, whatever the script contains.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ScriptError {
    file: String,
    line: usize,
    range: Range<usize>,
    message: String,
}

impl ScriptError {
    /// The name that the host gave the file.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The line, counted from 1.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }

    /// The bytes of the script that are at fault, as a range within the text
    /// that the host gave. It can be empty, as at the end of a script.
    ///
    /// ```
    /// use bloodstone::{Package, Program};
    ///
    /// let script = "class Rules { static int Bonus() { return luck; } }";
    /// let error = Program::load(&[Package::new("rules.zs", script)]).unwrap_err();
    ///
    /// assert_eq!(&script[error.errors()[0].range()], "luck");
    /// ```
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// What is wrong, without file and line.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for ScriptError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let place = shown_place(&self.file, self.line);
        write!(formatter, "{place}: {}", self.message)
    }
}

impl Error for ScriptError {}

/// Why scripts could not be loaded: every error found, in the order of the
/// files and lines.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LoadError {
    errors: Vec<ScriptError>,
    left_out: usize,
}

impl LoadError {
    /// The errors, of which there is at least one. Only the first 100 found
    /// are kept.
    #[must_use]
    pub fn errors(&self) -> &[ScriptError] {
        &self.errors
    }

    /// How many more errors were found than [`errors`](Self::errors) holds.
    #[must_use]
    pub const fn left_out(&self) -> usize {
        self.left_out
    }
}

impl Display for LoadError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        for (index, error) in self.errors.iter().enumerate() {
            let separator = if index == 0 { "" } else { "\n" };
            write!(formatter, "{separator}{error}")?;
        }
        if self.left_out > 0 {
            write!(formatter, "\nand {} more", self.left_out)?;
        }
        Ok(())
    }
}

impl Error for LoadError {}

/// Collects errors while the stages run.
#[derive(Debug, Default)]
pub(crate) struct Errors {
    found: Vec<(Span, String)>,
    left_out: usize,
}

impl Errors {
    /// Adds an error. Text that comes from a script has to be [`quoted`].
    pub(crate) fn report(&mut self, span: Span, message: impl Into<String>) {
        if self.found.len() < MAX_ERRORS {
            self.found.push((span, message.into()));
        } else {
            self.left_out += 1;
        }
    }

    /// Fails if there was any error.
    pub(crate) fn finish(mut self, sources: &Sources) -> Result<(), LoadError> {
        if self.found.is_empty() {
            return Ok(());
        }
        self.found.sort_by_key(|(span, _)| *span);
        let located = self.found.into_iter().map(|(span, message)| {
            let (file, line) = sources.locate(span);
            ScriptError {
                file: file.to_owned(),
                line,
                range: sources.range(span),
                message,
            }
        });
        Err(LoadError {
            errors: located.collect(),
            left_out: self.left_out,
        })
    }
}

/// Text from a script, fit for a message: marked, short, and unable to send
/// control codes to a terminal.
pub(crate) fn quoted(text: &str) -> String {
    format!("`{}`", shortened(text))
}

/// The same without marks.
pub(crate) fn shortened(text: &str) -> String {
    let mut shown = escaped(text.chars().take(MAX_QUOTED_CHARACTERS));
    if text.chars().nth(MAX_QUOTED_CHARACTERS).is_some() {
        shown.push_str("...");
    }
    shown
}

/// A file and line, unable to send control codes to a terminal.
pub(crate) fn shown_place(file: &str, line: usize) -> String {
    format!("{}:{line}", escaped(file.chars()))
}

/// Replaces control characters, and the invisible ones that change the
/// direction of text, by their code.
pub(crate) fn escaped(characters: impl Iterator<Item = char>) -> String {
    let mut result = String::new();
    for character in characters {
        match character {
            '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {
                result.extend(character.escape_unicode());
            }
            _ if character.is_control() => result.extend(character.escape_default()),
            _ => result.push(character),
        }
    }
    result
}

#[cfg(test)]
mod tests;
