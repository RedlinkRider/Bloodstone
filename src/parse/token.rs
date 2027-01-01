// Adapted from zscript_parser, copyright 2022 Jessica Russell (Gutawer), MIT license.
// Original: src/tokenizer.rs, commit d3b41b8f34907ef645183a6ffceee260667eabd1.

//! The words and signs of ZScript.

use std::sync::LazyLock;

use crate::source::Span;

/// One word, sign or number of a script.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Token<'text> {
    pub(crate) kind: TokenKind<'text>,
    pub(crate) span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TokenKind<'text> {
    Identifier(&'text str),
    Keyword(Keyword),
    Sign(Sign),
    /// An integer. One marked with `u` is a `uint` with the same 32 bits.
    Integer {
        value: i32,
        unsigned: bool,
    },
    /// A number with a fraction or an exponent.
    Double(f64),
    /// What stands between quotes, as the script writes it.
    Text(&'text str),
    /// The same between single quotes, which is a name.
    QuotedName(&'text str),
    /// What is not supported yet or no part of the language. An error was
    /// reported for it.
    Unreadable,
}

/// A version of the ZScript language: major, minor and revision.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Version(pub(crate) u16, pub(crate) u16, pub(crate) u16);

impl Version {
    /// The version of a script that does not name one.
    pub(crate) const UNNAMED: Self = Self(2, 3, 0);
    /// The newest version, whose rules all scripts follow for now.
    pub(crate) const NEWEST: Self = Self(5, 0, 0);
}

macro_rules! keywords {
    ($( $since:expr => $( $name:ident )* ; )*) => {
        /// A word that cannot be used as a name.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(crate) enum Keyword {
            $($( $name, )*)*
        }

        /// Every keyword, with its spelling in any case and the version of
        /// ZScript that reserved it.
        const KEYWORDS: &[(&str, Version, Keyword)] = &[
            $($( (stringify!($name), $since, Keyword::$name), )*)*
        ];
    };
}

// QUIRK(names-of-types-are-not-reserved): they are missing here, because UZDoom
// accepts them as names of other things too, for example of a parameter. So is
// `property`.
keywords! {
    Version::UNNAMED =>
        Abstract Action AlignOf Auto Break Case Char Class Const Continue Cross Default Deprecated
        Do Dot Else Enum Extend False Final For Goto If In Is Let Long Meta Mixin Native Null Out
        Override Private Protected ReadOnly Replaces Return SizeOf States Static Stop Struct Super
        Switch Transient True ULong Until Var VarArg Virtual Volatile While;
    Version(2, 4, 0) => ClearScope Play UI Version VirtualScope;
    Version(3, 4, 0) => Internal;
    Version(3, 7, 0) => FlagDef;
    Version(4, 9, 0) => NullPtr;
    Version(4, 10, 0) => ForEach;
    Version(4, 12, 0) => Function Sealed;
    Version(4, 15, 1) => NoRollback Unsafe;
}

impl Keyword {
    /// The keyword that `word` is in this version of ZScript, if any.
    pub(crate) fn find(word: &str, version: Version) -> Option<Self> {
        static FOUND: LazyLock<ByFirst<(Version, Keyword)>> =
            LazyLock::new(|| ByFirst::new(KEYWORDS.iter().map(|it| (it.0, (it.1, it.2)))));
        let mut found = FOUND.starting_like(word).iter();
        found.find_map(|&(spelling, (since, keyword))| {
            (since <= version && spelling.eq_ignore_ascii_case(word)).then_some(keyword)
        })
    }
}

/// Spellings by their first character in lower case, as each word of a script
/// would otherwise be compared with all of them.
struct ByFirst<T>(Vec<Vec<(&'static str, T)>>);

impl<T> ByFirst<T> {
    fn new(spellings: impl Iterator<Item = (&'static str, T)>) -> Self {
        let mut lists: Vec<Vec<_>> = (0..=u8::MAX).map(|_| Vec::new()).collect();
        for (spelling, value) in spellings {
            if let Some(list) = first_of(spelling).and_then(|first| lists.get_mut(first)) {
                list.push((spelling, value));
            }
        }
        Self(lists)
    }

    /// Those with the same first character as `text`, in their given order.
    fn starting_like(&self, text: &str) -> &[(&'static str, T)] {
        let list = first_of(text).and_then(|first| self.0.get(first));
        list.map(Vec::as_slice).unwrap_or_default()
    }
}

fn first_of(text: &str) -> Option<usize> {
    let first = text.bytes().next()?;
    Some(first.to_ascii_lowercase().into())
}

macro_rules! signs {
    ($( $spelling:literal $name:ident )*) => {
        /// An operator or a punctuation mark.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub(crate) enum Sign {
            $( $name, )*
        }

        /// Every sign, the longer before the shorter ones they start with.
        const SIGNS: &[(&str, Sign)] = &[ $( ($spelling, Sign::$name), )* ];
    };
}

signs! {
    ">>>=" UnsignedShiftRightAssign

    ">>>" UnsignedShiftRight    ">>=" ShiftRightAssign    "<<=" ShiftLeftAssign
    "~==" ApproximatelyEqual    "<>=" LessGreaterEqual    "<=>" LessEqualGreater
    "..." Ellipsis

    "+=" PlusAssign    "-=" MinusAssign    "*=" TimesAssign    "/=" DivideAssign
    "%=" ModuloAssign  "&=" AndAssign      "^=" XorAssign      "|=" OrAssign
    "++" Increment     "--" Decrement      "**" Power          "->" Arrow
    ">>" ShiftRight    "<<" ShiftLeft      ".." DotDot         "::" DoubleColon
    "==" Equal         "!=" NotEqual       ">=" GreaterEqual   "<=" LessEqual
    "&&" LogicalAnd    "||" LogicalOr

    "+" Plus           "-" Minus           "*" Times           "/" Divide
    "%" Modulo         "&" And             "^" Xor             "|" Or
    "~" Not            "!" LogicalNot      "<" Less            ">" Greater
    "(" LeftRound      ")" RightRound      "[" LeftSquare      "]" RightSquare
    "{" LeftCurly      "}" RightCurly      "=" Assign          "," Comma
    ":" Colon          ";" Semicolon       "." Dot             "?" Question
    "#" Hash           "@" At
}

impl Sign {
    /// The longest sign that `text` starts with, and its length.
    pub(crate) fn at_start(text: &str) -> Option<(Self, usize)> {
        static FOUND: LazyLock<ByFirst<Sign>> =
            LazyLock::new(|| ByFirst::new(SIGNS.iter().copied()));
        let mut signs = FOUND.starting_like(text).iter();
        let &(spelling, sign) = signs.find(|(spelling, _)| text.starts_with(spelling))?;
        Some((sign, spelling.len()))
    }
}
