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
    /// A struct, which is no value itself. It has a number among the classes.
    Struct(ClassId),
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

    /// The type as scripts write it. It is missing for the objects of a class
    /// and for structs.
    pub(crate) const fn word(self) -> Option<&'static str> {
        Some(match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Uint => "uint",
            Self::Double => "double",
            Self::Null => "null",
            Self::Object(_) | Self::Struct(_) => return None,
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

impl Signature {
    /// Whether a function of the host with these types can stand for one that a
    /// script declares, or call it. Any class fits what is only `null` here.
    pub(crate) fn fits(&self, declared: &Self) -> bool {
        let fit = |own: &[Type], declared: &[Type]| {
            let mut pairs = own.iter().zip(declared);
            own.len() == declared.len()
                && pairs.all(|(own, it)| own == it || *own == Type::Null && it.is_object())
        };
        fit(&self.parameters, &declared.parameters) && fit(&self.results, &declared.results)
    }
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

/// The place of a class or struct among all of the program. It is as hidden from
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
