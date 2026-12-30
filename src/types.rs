//! Types, and the numbers of classes and functions.

/// The type of a value. It is `pub` only for the hidden half of public traits:
/// hosts cannot reach this module.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Type {
    /// Kept as 0 or 1.
    Bool,
    Int,
    /// Has no sign.
    Uint,
    Double,
    /// An object of the class or of one below it, or `null`.
    Object(ClassId),
    /// Only `null`, which fits every class.
    Null,
}

impl Type {
    /// Whether it is an `int` or `uint`, which have the same bits.
    pub(crate) const fn is_whole(self) -> bool {
        matches!(self, Self::Int | Self::Uint)
    }

    pub(crate) const fn is_object(self) -> bool {
        matches!(self, Self::Object(_) | Self::Null)
    }

    /// The type as scripts write it. It is missing for the objects of a class.
    pub(crate) const fn word(self) -> Option<&'static str> {
        Some(match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Uint => "uint",
            Self::Double => "double",
            Self::Null => "null",
            Self::Object(_) => return None,
        })
    }
}

/// What a function takes and gives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Signature {
    pub(crate) parameters: Vec<Type>,
    /// Empty if the function is `void`.
    pub(crate) results: Vec<Type>,
}

/// A variable of each object of a class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Field {
    /// Its place among the fields of an object, those of the parents first.
    pub(crate) index: u16,
    /// Missing after an error.
    pub(crate) result: Option<Type>,
    /// Whether it is a `float`, which holds a `double` with 32 bits.
    pub(crate) is_float: bool,
}

/// The place of a class among all classes of the program. It is as hidden from
/// hosts as [`Type`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClassId(u32);

impl ClassId {
    /// There are fewer classes than `u32::MAX`, for the same reason as for
    /// functions.
    pub(crate) fn new(index: usize) -> Self {
        Self(u32::try_from(index).unwrap_or(u32::MAX))
    }

    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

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
