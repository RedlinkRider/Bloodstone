//! The functions that every text has, as in `text.Left(3)`.

use std::slice;

use crate::types::Type;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextFunction {
    Length,
    CodePointCount,
    IsEmpty,
    IsNotEmpty,
    Left,
    Mid,
    CharAt,
    CharCodeAt,
    ByteAt,
    Compare,
    CompareNoCase,
    IndexOf,
    LastIndexOf,
    RightIndexOf,
    Filter,
    IsInt,
    IsDouble,
    ToInt,
    ToDouble,
    Replace,
    Substitute,
    Truncate,
    Remove,
    AppendCharacter,
    DeleteLastCharacter,
    StripLeft,
    StripRight,
    StripLeftRight,
    MakeUpper,
    MakeLower,
    ToUpper,
    ToLower,
    CharUpper,
    CharLower,
    GetNextCodePoint,
    Format,
    AppendFormat,
}

/// The name and type of a parameter, and its value if a call leaves it out. For a
/// text, any number there means an empty one.
pub(crate) type TextParameter = (&'static str, Type, Option<i32>);

/// What a function has to do with a text.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    Reads,
    /// The variable or field with the text is set to the result.
    Changes,
    /// It belongs to the type, as in `String.CharUpper(97)`.
    HasNone,
}

/// What a script has to know of a function.
struct Entry {
    function: TextFunction,
    name: &'static str,
    /// Without the text itself.
    parameters: &'static [TextParameter],
    result: Type,
    kind: Kind,
}

const fn entry(
    function: TextFunction,
    name: &'static str,
    parameters: &'static [TextParameter],
    result: Type,
) -> Entry {
    Entry {
        function,
        name,
        parameters,
        result,
        kind: Kind::Reads,
    }
}

/// A function that changes a variable or field and gives nothing to the script.
const fn change(
    function: TextFunction,
    name: &'static str,
    parameters: &'static [TextParameter],
) -> Entry {
    Entry {
        function,
        name,
        parameters,
        result: Type::String,
        kind: Kind::Changes,
    }
}

/// A function that gives the same character in another case.
const fn of_character(function: TextFunction, name: &'static str) -> Entry {
    Entry {
        function,
        name,
        parameters: &[("ch", Type::Int, None)],
        result: Type::Int,
        kind: Kind::HasNone,
    }
}

const POSITION: &[TextParameter] = &[("pos", Type::Int, None)];
const OTHER: &[TextParameter] = &[("other", Type::String, None)];

const FORMAT: &[TextParameter] = &[("fmt", Type::String, None)];

const SEARCHED_BACK: &[TextParameter] = &[
    ("substr", Type::String, None),
    ("endIndex", Type::Int, Some(i32::MAX)),
];
const JUNK: &[TextParameter] = &[("junk", Type::String, Some(0))];

/// All functions, in the order of [`TextFunction`].
const ALL: &[Entry] = &[
    // QUIRK(the-length-of-a-text-has-no-sign): seen in UZDoom 5.0.4.
    entry(TextFunction::Length, "Length", &[], Type::Uint),
    entry(
        TextFunction::CodePointCount,
        "CodePointCount",
        &[],
        Type::Int,
    ),
    entry(TextFunction::IsEmpty, "IsEmpty", &[], Type::Bool),
    entry(TextFunction::IsNotEmpty, "IsNotEmpty", &[], Type::Bool),
    entry(
        TextFunction::Left,
        "Left",
        &[("len", Type::Int, None)],
        Type::String,
    ),
    entry(
        TextFunction::Mid,
        "Mid",
        &[
            ("pos", Type::Int, Some(0)),
            ("len", Type::Int, Some(i32::MAX)),
        ],
        Type::String,
    ),
    entry(TextFunction::CharAt, "CharAt", POSITION, Type::String),
    entry(TextFunction::CharCodeAt, "CharCodeAt", POSITION, Type::Int),
    entry(TextFunction::ByteAt, "ByteAt", POSITION, Type::Int),
    entry(TextFunction::Compare, "Compare", OTHER, Type::Int),
    entry(
        TextFunction::CompareNoCase,
        "CompareNoCase",
        OTHER,
        Type::Int,
    ),
    entry(
        TextFunction::IndexOf,
        "IndexOf",
        &[
            ("substr", Type::String, None),
            ("startIndex", Type::Int, Some(0)),
        ],
        Type::Int,
    ),
    entry(
        TextFunction::LastIndexOf,
        "LastIndexOf",
        SEARCHED_BACK,
        Type::Int,
    ),
    entry(
        TextFunction::RightIndexOf,
        "RightIndexOf",
        SEARCHED_BACK,
        Type::Int,
    ),
    entry(TextFunction::Filter, "Filter", &[], Type::String),
    entry(TextFunction::IsInt, "IsInt", &[], Type::Bool),
    entry(TextFunction::IsDouble, "IsDouble", &[], Type::Bool),
    entry(
        TextFunction::ToInt,
        "ToInt",
        &[("base", Type::Int, Some(0))],
        Type::Int,
    ),
    entry(TextFunction::ToDouble, "ToDouble", &[], Type::Double),
    change(
        TextFunction::Replace,
        "Replace",
        &[
            ("pattern", Type::String, None),
            ("replacement", Type::String, None),
        ],
    ),
    // Does the same.
    change(
        TextFunction::Substitute,
        "Substitute",
        &[("str", Type::String, None), ("replace", Type::String, None)],
    ),
    change(
        TextFunction::Truncate,
        "Truncate",
        &[("newlen", Type::Int, None)],
    ),
    change(
        TextFunction::Remove,
        "Remove",
        &[("index", Type::Int, None), ("remlen", Type::Int, None)],
    ),
    change(
        TextFunction::AppendCharacter,
        "AppendCharacter",
        &[("c", Type::Int, None)],
    ),
    change(
        TextFunction::DeleteLastCharacter,
        "DeleteLastCharacter",
        &[],
    ),
    change(TextFunction::StripLeft, "StripLeft", JUNK),
    change(TextFunction::StripRight, "StripRight", JUNK),
    change(TextFunction::StripLeftRight, "StripLeftRight", JUNK),
    entry(TextFunction::MakeUpper, "MakeUpper", &[], Type::String),
    entry(TextFunction::MakeLower, "MakeLower", &[], Type::String),
    change(TextFunction::ToUpper, "ToUpper", &[]),
    change(TextFunction::ToLower, "ToLower", &[]),
    of_character(TextFunction::CharUpper, "CharUpper"),
    of_character(TextFunction::CharLower, "CharLower"),
    entry(
        TextFunction::GetNextCodePoint,
        "GetNextCodePoint",
        &[("position", Type::Int, None)],
        Type::Int,
    ),
    Entry {
        function: TextFunction::Format,
        name: "Format",
        parameters: FORMAT,
        result: Type::String,
        kind: Kind::HasNone,
    },
    change(TextFunction::AppendFormat, "AppendFormat", FORMAT),
];

impl TextFunction {
    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|it| it.name.eq_ignore_ascii_case(name));
        found.map(|it| it.function)
    }

    fn entry(self) -> Option<&'static Entry> {
        ALL.get(self as usize)
    }

    pub(crate) fn name(self) -> &'static str {
        self.entry().map_or("", |it| it.name)
    }

    /// The parameters behind the text itself.
    pub(crate) fn parameters(self) -> &'static [TextParameter] {
        self.entry().map_or(&[], |it| it.parameters)
    }

    /// What a call gives to the script, if anything.
    pub(crate) fn results(self) -> &'static [Type] {
        if self == Self::GetNextCodePoint {
            // The character and where the one behind it begins.
            return &[Type::Int, Type::Int];
        }
        let entry = self.entry().filter(|it| it.kind != Kind::Changes);
        entry.map_or(&[], |it| slice::from_ref(&it.result))
    }

    /// Whether the variable or field with the text becomes the result.
    pub(crate) fn changes(self) -> bool {
        self.entry().is_some_and(|it| it.kind == Kind::Changes)
    }

    /// Whether it belongs to the type and not to a text.
    pub(crate) fn is_static(self) -> bool {
        self.entry().is_some_and(|it| it.kind == Kind::HasNone)
    }

    /// Whether any number of values follow the last parameter, which is a format.
    pub(crate) const fn has_format(self) -> bool {
        matches!(self, Self::Format | Self::AppendFormat)
    }

    /// How many registers the text, if it has one, and the arguments take together.
    pub(crate) fn width(self) -> usize {
        usize::from(!self.is_static()) + self.parameters().len()
    }
}

#[cfg(test)]
mod tests;
