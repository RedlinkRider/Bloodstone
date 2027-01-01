//! The functions that every text has, as in `text.Left(3)`.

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
}

/// The name and type of a parameter, and its value if a call leaves it out.
pub(crate) type TextParameter = (&'static str, Type, Option<i32>);

/// What a script has to know of a function.
struct Entry {
    function: TextFunction,
    name: &'static str,
    /// Without the text itself.
    parameters: &'static [TextParameter],
    result: Type,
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
    }
}

const POSITION: &[TextParameter] = &[("pos", Type::Int, None)];
const OTHER: &[TextParameter] = &[("other", Type::String, None)];

const SEARCHED_BACK: &[TextParameter] = &[
    ("substr", Type::String, None),
    ("endIndex", Type::Int, Some(i32::MAX)),
];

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
];

impl TextFunction {
    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|it| it.name.eq_ignore_ascii_case(name));
        found.map(|it| it.function)
    }

    fn entry(self) -> Option<&'static Entry> {
        ALL.iter().find(|it| it.function == self)
    }

    pub(crate) fn name(self) -> &'static str {
        self.entry().map_or("", |it| it.name)
    }

    /// The parameters behind the text itself.
    pub(crate) fn parameters(self) -> &'static [TextParameter] {
        self.entry().map_or(&[], |it| it.parameters)
    }

    pub(crate) fn result(self) -> Type {
        self.entry().map_or(Type::Int, |it| it.result)
    }

    /// How many registers the text and the arguments take together.
    pub(crate) fn width(self) -> usize {
        1 + self.parameters().len()
    }
}
