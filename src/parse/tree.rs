//! The syntax tree: what a script says, before anyone asks what it means.

use crate::source::Span;

/// The classes of one package, in the order of its text.
#[derive(Debug, Default)]
pub(crate) struct Tree<'text> {
    pub(crate) classes: Vec<Class<'text>>,
}

/// A name as the script spells it. Names are the same in any case.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Name<'text> {
    pub(crate) text: &'text str,
    pub(crate) span: Span,
}

#[derive(Debug)]
pub(crate) struct Class<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) functions: Vec<Function<'text>>,
}

#[derive(Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) is_static: bool,
    pub(crate) is_native: bool,
    pub(crate) result: TypeName,
    pub(crate) parameters: Vec<Parameter<'text>>,
    /// Missing if the declaration ends with a semicolon.
    pub(crate) body: Option<Body<'text>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TypeName {
    Void,
    Int,
}

#[derive(Debug)]
pub(crate) struct Parameter<'text> {
    pub(crate) type_name: TypeName,
    pub(crate) name: Name<'text>,
}

/// The statements of a function, and all expressions in them.
///
/// An expression refers to its parts by number, and they always come before
/// it. A later stage can therefore go through the list once from the start,
/// and no script can nest so deeply that this uses up the stack.
#[derive(Debug, Default)]
pub(crate) struct Body<'text> {
    pub(crate) statements: Vec<Statement>,
    pub(crate) expressions: Vec<Expression<'text>>,
    /// The closing brace.
    pub(crate) end: Span,
}

#[derive(Debug)]
pub(crate) enum Statement {
    Return(Span, Option<ExpressionId>),
    /// An expression whose value is not used, such as a call.
    Evaluate(ExpressionId),
}

/// The place of an expression in its [`Body`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct ExpressionId(pub(crate) usize);

#[derive(Debug)]
pub(crate) struct Expression<'text> {
    pub(crate) kind: ExpressionKind<'text>,
    pub(crate) span: Span,
}

#[derive(Debug)]
pub(crate) enum ExpressionKind<'text> {
    Integer {
        value: i32,
        #[cfg_attr(
            not(test),
            expect(dead_code, reason = "it matters once there is `uint`")
        )]
        unsigned: bool,
    },
    Name(&'text str),
    /// `object.name`
    Member(ExpressionId, Name<'text>),
    /// `function(arguments)`
    Call(ExpressionId, Vec<ExpressionId>),
    Binary(BinaryOperator, ExpressionId, ExpressionId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BinaryOperator {
    Add,
    Subtract,
}
