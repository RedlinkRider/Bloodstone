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
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "it chooses the instruction once there are more types"
        )
    )]
    pub(crate) result: Option<Type>,
    pub(crate) span: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ExpressionKind {
    Integer(i32),
    /// A parameter of the function, counted from 0.
    Parameter(usize),
    /// Has as many arguments as the function has parameters.
    Call(FunctionId, Vec<ExpressionId>),
    Binary(BinaryOperator, ExpressionId, ExpressionId),
}
