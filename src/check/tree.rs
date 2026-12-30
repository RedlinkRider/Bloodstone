//! Functions whose types are known to fit.

use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::types::{FunctionId, Type};

/// The statements of a function, and all expressions in them that are values
/// or calls. The parts of an expression always come before it.
#[derive(Debug, Default)]
pub(crate) struct Body {
    pub(crate) statements: Vec<Statement>,
    pub(crate) expressions: Vec<Expression>,
    /// The closing bracket.
    pub(crate) end: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Statement {
    /// Has a value exactly if the function gives one.
    Return(Span, Option<Root>),
    /// An expression whose value is not used.
    Evaluate(Root),
    Block(Vec<Statement>),
    /// A new variable. They come in the order of their numbers. Without a
    /// value it starts as 0.
    Local(Span, Option<Root>),
}

/// An expression that is not a part of another one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Root {
    pub(crate) id: ExpressionId,
    /// The first of its parts. All of them stand between that and `id`.
    pub(crate) first: ExpressionId,
}

/// The place of an expression in its [`Body`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExpressionId(pub(crate) usize);

#[derive(Debug)]
pub(crate) struct Expression {
    pub(crate) kind: ExpressionKind,
    /// Missing for a call of a `void` function.
    pub(crate) result: Option<Type>,
    pub(crate) span: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ExpressionKind {
    Integer(i32),
    /// A variable, counted from 0, the parameters first.
    Local(usize),
    /// Has as many arguments as the function has parameters.
    Call(FunctionId, Vec<ExpressionId>),
    Binary(BinaryOperator, ExpressionId, ExpressionId),
    /// Sets a variable, and has the value that it was set to.
    Assign(usize, ExpressionId),
}
