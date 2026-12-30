//! Loading: the only place where all stages meet.

use crate::check::check;
use crate::compile::compile;
use crate::error::{Errors, LoadError};
use crate::parse::parse;
use crate::resolve::resolve;
use crate::source::Sources;
use crate::vm::Program;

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

/// What every script can use without declaring it. As in UZDoom, `Object` is the
/// parent of each class that names no other.
// QUIRK(an-object-is-destroyed-after-ondestroy): so one that destroys itself
// there starts over. Seen in UZDoom 5.0.4.
const BUILT_IN: Package<'_> = Package::new(
    "built in",
    "class Object
{
    bool bDestroyed;
    virtual void OnDestroy() {}
    void Destroy()
    {
        if (bDestroyed) return;
        OnDestroy();
        bDestroyed = true;
    }
}",
);

impl Program {
    /// Loads scripts, in the order of `packages`.
    ///
    /// For now they can contain classes with `static` functions that take and
    /// give `int`, `double` and `bool`, have variables, calculate, compare, decide
    /// with `if` and `switch`, repeat with loops, call each other and give several
    /// results, constants and enumerations. A class can have a parent, and variables that
    /// nothing can use yet. Anything else is an error that says so.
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
    /// assert_eq!(error.to_string(), "rules.zs:2: expected the name of a variable or function, found `}`");
    /// ```
    pub fn load(packages: &[Package<'_>]) -> Result<Self, LoadError> {
        let mut sources = Sources::default();
        let mut errors = Errors::default();
        let mut trees = Vec::new();
        for package in [&BUILT_IN].into_iter().chain(packages) {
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
            let function = bytecode.function(function);
            let span = function.map(|it| it.span).unwrap_or_default();
            errors.report(span, format!("a fault in Bloodstone: {problem}"));
        }
        errors.finish(&sources)?;
        Ok(Self::new(resolved.index, bytecode, sources))
    }
}
