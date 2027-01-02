//! Types, and the numbers of classes and functions.

use crate::text::Joined;

/// The type of a value. It is `pub` only for the hidden half of public traits:
/// hosts cannot reach this module.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Type {
    /// Kept as 0 or 1.
    Bool,
    Int,
    /// Has no sign.
    Uint,
    Double,
    /// Two `double` in a row, three, and four.
    Vector2,
    Vector3,
    Vector4,
    /// A rotation in space, as four `double` in a row.
    Quat,
    /// A row of bytes. A register holds its number, and 0 if it is empty.
    String,
    /// A register holds its number, and 0 for `'None'`.
    Name,
    /// An object of the class or of one below it, or `null`.
    Object(ClassId),
    /// A struct, which is no value itself. It has a number among the classes.
    Struct(ClassId),
    /// An array, which is no value itself. A register holds its number.
    Array(LayoutId),
    /// Only `null`, which fits every class.
    Null,
}

/// How many registers or fields the widest value takes.
pub(crate) const MAX_WIDTH: usize = 4;

impl Type {
    /// The vector with that many numbers.
    pub(crate) const fn vector(width: usize) -> Option<Self> {
        match width {
            2 => Some(Self::Vector2),
            3 => Some(Self::Vector3),
            4 => Some(Self::Vector4),
            _ => None,
        }
    }

    /// How many registers or fields in a row a value takes. For a struct, that is
    /// the one that holds its place.
    pub(crate) const fn width(self) -> usize {
        match self {
            Self::Vector2 => 2,
            Self::Vector3 => 3,
            Self::Vector4 | Self::Quat => 4,
            _ => 1,
        }
    }

    /// Whether a value is several numbers in a row, also for a `Quat`.
    pub(crate) const fn is_vector(self) -> bool {
        self.width() > 1
    }

    /// Whether it is an `int` or `uint`, which have the same bits.
    pub(crate) const fn is_whole(self) -> bool {
        matches!(self, Self::Int | Self::Uint)
    }

    /// Whether it is one number.
    pub(crate) const fn is_number(self) -> bool {
        self.is_whole() || matches!(self, Self::Bool | Self::Double)
    }

    /// What a value is when it becomes a part of a text.
    pub(crate) const fn joined(self) -> Joined {
        match self {
            Self::Bool | Self::Int => Joined::Int,
            Self::Uint => Joined::Uint,
            Self::Double => Joined::Double,
            Self::Vector2 => Joined::Vector2,
            Self::Vector3 => Joined::Vector3,
            Self::Vector4 | Self::Quat => Joined::Vector4,
            Self::String => Joined::Text,
            Self::Name => Joined::Name,
            Self::Object(_) | Self::Struct(_) | Self::Array(_) | Self::Null => Joined::Object,
        }
    }

    pub(crate) const fn is_object(self) -> bool {
        matches!(self, Self::Object(_) | Self::Null)
    }

    /// The type as scripts write it. It is missing for the objects of a class, for
    /// structs and for arrays.
    pub(crate) const fn word(self) -> Option<&'static str> {
        Some(match self {
            Self::Bool => "bool",
            Self::Int => "int",
            Self::Uint => "uint",
            Self::Double => "double",
            Self::Vector2 => "Vector2",
            Self::Vector3 => "Vector3",
            Self::Vector4 => "Vector4",
            Self::Quat => "Quat",
            Self::String => "string",
            Self::Name => "name",
            Self::Null => "null",
            Self::Object(_) | Self::Struct(_) | Self::Array(_) => return None,
        })
    }
}

/// A parameter of a function. It is `pub` like [`Type`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Parameter {
    pub(crate) needed: Type,
    /// Whether it stands for a variable of the caller. A struct always does.
    pub(crate) is_out: bool,
}

impl Parameter {
    /// One that takes a value.
    pub(crate) const fn of(needed: Type) -> Self {
        Self {
            needed,
            is_out: false,
        }
    }

    /// Whether the register of the parameter holds the place of a value.
    pub(crate) const fn is_place(self) -> bool {
        self.is_out || matches!(self.needed, Type::Struct(_))
    }

    /// How many registers it takes.
    pub(crate) const fn width(self) -> usize {
        if self.is_place() {
            1
        } else {
            self.needed.width()
        }
    }
}

/// What a function takes and gives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct Signature {
    pub(crate) parameters: Vec<Parameter>,
    /// Empty if the function is `void`.
    pub(crate) results: Vec<Type>,
    /// Whether the last parameter is a format, behind which a call gives the values. The
    /// function gets the text that they make.
    pub(crate) has_format: bool,
}

impl Signature {
    /// How many registers all parameters take together.
    pub(crate) fn parameters_width(&self) -> usize {
        self.parameters.iter().map(|it| it.width()).sum()
    }

    /// The same for the results.
    pub(crate) fn results_width(&self) -> usize {
        self.results.iter().map(|it| it.width()).sum()
    }

    /// Whether a function of the host with these types can stand for one that a
    /// script declares, or call it. Any class fits what is only `null` here.
    pub(crate) fn fits(&self, declared: &Self) -> bool {
        let fit = |own: Type, it: Type| own == it || own == Type::Null && it.is_object();
        let mut parameters = self.parameters.iter().zip(&declared.parameters);
        let mut results = self.results.iter().zip(&declared.results);
        self.has_format == declared.has_format
            && self.parameters.len() == declared.parameters.len()
            && self.results.len() == declared.results.len()
            && parameters.all(|(own, it)| own.is_out == it.is_out && fit(own.needed, it.needed))
            && results.all(|(own, it)| fit(*own, *it))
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

impl Field {
    /// A variable by itself, as if it was the only field of a struct.
    pub(crate) const fn whole(result: Type) -> Self {
        Self {
            index: 0,
            result: Some(result),
            is_float: false,
        }
    }
}

/// Which fields of an object or struct hold what has to be found again, before
/// anything else is freed.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct References {
    pub(crate) objects: Vec<u16>,
    pub(crate) texts: Vec<u16>,
    pub(crate) arrays: Vec<u16>,
}

impl References {
    /// Those of a value by itself, unless it is a struct.
    pub(crate) fn of(result: Option<Type>) -> Self {
        let mut found = Self::default();
        match result {
            Some(Type::String) => found.texts.push(0),
            Some(Type::Array(_)) => found.arrays.push(0),
            Some(it) if it.is_object() => found.objects.push(0),
            _ => {}
        }
        found
    }

    /// Adds those of a part that starts at the field `first`.
    pub(crate) fn add(&mut self, part: &Self, first: usize) {
        let moved = |it: &u16| u16::try_from(first + usize::from(*it)).ok();
        self.objects.extend(part.objects.iter().filter_map(moved));
        self.texts.extend(part.texts.iter().filter_map(moved));
        self.arrays.extend(part.arrays.iter().filter_map(moved));
    }

    pub(crate) const fn count(&self) -> usize {
        self.objects.len() + self.texts.len() + self.arrays.len()
    }

    /// All of them.
    pub(crate) fn fields(&self) -> impl Iterator<Item = u16> {
        let fields = self.objects.iter().chain(&self.texts).chain(&self.arrays);
        fields.copied()
    }
}

/// How the elements of an array lie in memory.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ArrayLayout {
    /// How many values in a row each element takes.
    pub(crate) width: usize,
    /// How many elements there are. Missing if that can change, and then there are none
    /// at the start.
    pub(crate) size: Option<u32>,
    /// Which values of an element hold what has to be found again.
    pub(crate) references: References,
}

impl ArrayLayout {
    /// How many values a new array has.
    pub(crate) fn values(&self) -> usize {
        let size = self.size.map_or(0, |it| it as usize);
        size.saturating_mul(self.width)
    }
}

/// The number of a layout among all of the program. Each type of an array has its own.
/// It is as hidden from hosts as [`Type`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct LayoutId(pub(crate) u16);

impl LayoutId {
    pub(crate) const fn index(self) -> usize {
        self.0 as usize
    }
}

/// The place of a class or struct among all of the program. It is as hidden from
/// hosts as [`Type`].
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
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

/// The number of a text that is known while loading.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct TextId(pub(crate) u32);

impl TextId {
    /// The text without any bytes.
    pub(crate) const EMPTY: Self = Self(0);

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
