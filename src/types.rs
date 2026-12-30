//! Types, and the numbers of classes and functions.

/// The type of a value. It is `pub` only for the hidden half of public traits:
/// hosts cannot reach this module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Type {
    /// Kept as 0 or 1.
    Bool,
    Int,
    Double,
}

/// What a function takes and gives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Signature {
    pub(crate) parameters: Vec<Type>,
    /// Missing if the function is `void`.
    pub(crate) result: Option<Type>,
}

/// The place of a class among all classes of the program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ClassId(pub(crate) usize);

/// The place of a function among all functions of the program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct FunctionId(u32);

impl FunctionId {
    /// All scripts together have fewer than `u32::MAX` characters, and so
    /// fewer functions. That number therefore names none.
    pub(crate) fn new(index: usize) -> Self {
        Self(u32::try_from(index).unwrap_or(u32::MAX))
    }

    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}
