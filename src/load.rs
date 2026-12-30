//! Loading: the only place where all stages meet.

use crate::check::check;
use crate::compile::compile;
use crate::error::{Errors, LoadError};
use crate::parse::parse;
use crate::resolve::resolve;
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
    /// **This always fails for now.** Classes, functions, sums and calls
    /// are read, checked and compiled, and mistakes in them reported, but
    /// nothing can run the result yet.
    ///
    /// # Errors
    ///
    /// Reports all errors found, not only the first.
    ///
    /// ```
    /// use bloodstone::{Package, Program};
    ///
    /// let error = Program::load(&[Package::new("rules.zs", "class Rules\n{ int }")]).unwrap_err();
    ///
    /// assert_eq!(error.to_string(), "rules.zs:2: expected the name of the function, found `}`");
    /// ```
    pub fn load(packages: &[Package<'_>]) -> Result<Self, LoadError> {
        let mut sources = Sources::default();
        let mut errors = Errors::default();
        let mut trees = Vec::new();
        for package in packages {
            let Ok(whole) = sources.add(package.name, package.text) else {
                let empty = sources.add(package.name, "");
                errors.report(empty.unwrap_or_default(), "the script is too large");
                break;
            };
            trees.push(parse(package.text, whole.start, &mut errors));
        }
        // What failed to parse is missing, so later errors would mislead.
        errors.finish(&sources)?;

        let mut errors = Errors::default();
        let resolved = resolve(trees, &mut errors);
        errors.finish(&sources)?;

        let mut errors = Errors::default();
        let bodies = check(&resolved, &mut errors);
        errors.finish(&sources)?;

        let mut errors = Errors::default();
        let bytecode = compile(&resolved, &bodies, &mut errors);
        errors.finish(&sources)?;

        let mut errors = Errors::default();
        if let Err((function, problem)) = bytecode.verify() {
            let function = resolved.functions.get(function.index());
            let span = function.map(|it| it.name.span).unwrap_or_default();
            errors.report(span, format!("a fault in Bloodstone: {problem}"));
        }
        errors.report(Default::default(), "running scripts is not supported yet");
        errors.finish(&sources)?;
        Ok(Self(()))
    }
}
