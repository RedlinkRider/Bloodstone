//! Functions whose types are known to fit.

use crate::parse::tree::{BinaryOperator, LogicalOperator, UnaryOperator};
use crate::source::Span;
use crate::types::{FunctionId, Type};

/// The statements of a function, and all expressions in them that are values
/// or calls. The parts of an expression always come before it.
#[derive(Debug, Default)]
pub(crate) struct Body {
    pub(crate) block: Block,
    pub(crate) expressions: Vec<Expression>,
}

/// Statements with variables of their own.
#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct Block {
    pub(crate) statements: Vec<Statement>,
    pub(crate) start: Span,
    /// The closing bracket.
    pub(crate) end: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Statement {
    /// Has a value exactly if the function gives one.
    Return(Span, Option<Root>),
    /// An expression whose value is not used.
    Evaluate(Root),
    Block(Block),
    If {
        /// The conditions in their order, and what runs for the first that holds.
        arms: Vec<(Root, Block)>,
        /// What runs if none does.
        otherwise: Option<Block>,
    },
    /// A new variable with its number. Without a value it starts as 0.
    Local(Span, usize, Option<Root>),
}

impl Block {
    /// Whether the block counts as one that always returns.
    // QUIRK: only its last statement counts, so `return 1; F();` does not,
    // although its end is never reached. Seen in UZDoom 5.0.4.
    pub(crate) fn returns(&self) -> bool {
        self.statements.last().is_some_and(Statement::returns)
    }
}

impl Statement {
    /// Whether the statement counts as one that always returns.
    pub(crate) fn returns(&self) -> bool {
        match self {
            Self::Block(block) => block.returns(),
            Self::If { arms, otherwise } => {
                arms.iter().all(|(_, then)| then.returns())
                    && otherwise.as_ref().is_some_and(Block::returns)
            }
            Self::Return(..) => true,
            Self::Local(..) | Self::Evaluate(_) => false,
        }
    }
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
    /// The type that the expression around it needs, if the bits differ.
    pub(crate) converted: Option<Type>,
    pub(crate) span: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum ExpressionKind {
    Truth(bool),
    Integer(i32),
    /// A variable, counted from 0, the parameters first.
    Local(usize),
    /// Has as many arguments as the function has parameters.
    Call(FunctionId, Vec<ExpressionId>),
    Unary(UnaryOperator, ExpressionId),
    Binary(BinaryOperator, ExpressionId, ExpressionId),
    Logical(LogicalOperator, ExpressionId, ExpressionId),
    /// The condition and both values.
    Conditional(ExpressionId, ExpressionId, ExpressionId),
    /// Sets a variable, and has the value that it was set to.
    Assign(usize, ExpressionId),
}
