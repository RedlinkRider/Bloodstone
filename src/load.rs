//! Loading: the only place where all stages meet.

use crate::error::{Errors, LoadError};
use crate::source::Sources;

/// The script of one mod, or of the game itself.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Package<'text> {
    name: &'text str,
    text: &'text str,
}

impl<'text> Package<'text> {
    /// Creates a package from its script. Errors in the script give `name` as
    /// the file; nothing is opened under that name.
    #[must_use]
    pub const fn new(name: &'text str, text: &'text str) -> Self {
        Self { name, text }
    }
}

/// Everything loaded from scripts.
#[derive(Clone, Debug)]
pub struct Program(());

impl Program {
    /// Loads scripts, in the order of `packages`.
    ///
    /// **This always fails for now**, because no part of the language is built.
    ///
    /// # Errors
    ///
    /// Reports all errors found, not only the first.
    ///
    /// ```
    /// use bloodstone::{Package, Program};
    ///
    /// let error = Program::load(&[Package::new("rules.zs", "class Rules {}")]).unwrap_err();
    ///
    /// assert_eq!(error.to_string(), "rules.zs:1: running scripts is not supported yet");
    /// ```
    pub fn load(packages: &[Package<'_>]) -> Result<Self, LoadError> {
        let mut sources = Sources::default();
        let mut errors = Errors::default();
        for package in packages {
            if sources.add(package.name, package.text).is_err() {
                let empty = sources.add(package.name, "");
                errors.report(empty.unwrap_or_default(), "the script is too large");
                break;
            }
        }
        errors.finish(&sources)?;

        let mut errors = Errors::default();
        errors.report(Default::default(), "running scripts is not supported yet");
        errors.finish(&sources)?;
        Ok(Self(()))
    }
}
