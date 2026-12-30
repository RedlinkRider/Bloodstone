//! Types, and the numbers of classes and functions.

/// The type of a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Type {
    Int,
}

/// What a function takes and gives.
#[derive(Debug, Eq, PartialEq)]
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
pub(crate) struct FunctionId(pub(crate) usize);
