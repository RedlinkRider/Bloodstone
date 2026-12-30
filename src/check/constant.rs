//! Calculates expressions made of constants, with the same results as at run
//! time. A condition needs that to know what it rules out.

use super::Checker;
use super::tree::{ExpressionId, ExpressionKind};
use crate::integer;
use crate::parse::tree::{BinaryOperator, LogicalOperator, UnaryOperator};

impl Checker<'_, '_> {
    /// The value of an expression that is a constant. `true` is 1.
    pub(super) fn constant(&self, id: ExpressionId) -> Option<i32> {
        match self.checked.expressions.get(id.0)?.kind {
            ExpressionKind::Truth(value) => Some(value.into()),
            ExpressionKind::Integer(value) => Some(value),
            _ => None,
        }
    }

    /// The value of an expression whose parts make it a constant, and the first
    /// of those parts, which are not needed any more.
    pub(super) fn calculated(&self, kind: &ExpressionKind) -> Option<(i32, ExpressionId)> {
        match *kind {
            ExpressionKind::Unary(operator, value) => {
                Some((unary(operator, self.constant(value)?), value))
            }
            ExpressionKind::Binary(operator, left, right) => {
                let result = binary(operator, self.constant(left)?, self.constant(right)?);
                Some((result?, left))
            }
            ExpressionKind::Logical(operator, left, right) => {
                let settles = operator == LogicalOperator::Or;
                let values = [self.constant(left), self.constant(right)];
                let is_settled = |value: &Option<i32>| value.is_some_and(|it| (it != 0) == settles);
                // QUIRK: `F() || true` is a constant too, and so does not even
                // call the function. Seen in UZDoom 5.0.4.
                if values.iter().any(is_settled) {
                    Some((settles.into(), self.start(left)))
                } else if values.iter().all(Option::is_some) {
                    Some(((!settles).into(), left))
                } else {
                    None
                }
            }
            ExpressionKind::Conditional(condition, then, otherwise) => {
                let is_so = self.constant(condition)? != 0;
                let chosen = if is_so { then } else { otherwise };
                Some((self.constant(chosen)?, condition))
            }
            _ => None,
        }
    }

    /// The first of the parts of an expression, which stand in a row before it.
    fn start(&self, mut id: ExpressionId) -> ExpressionId {
        while let Some(expression) = self.checked.expressions.get(id.0) {
            id = match &expression.kind {
                ExpressionKind::Unary(_, first)
                | ExpressionKind::Binary(_, first, _)
                | ExpressionKind::Logical(_, first, _)
                | ExpressionKind::Conditional(first, ..)
                | ExpressionKind::Assign(_, first)
                | ExpressionKind::Change(_, _, first) => *first,
                ExpressionKind::Call(_, arguments) => match arguments.first() {
                    Some(first) => *first,
                    None => break,
                },
                _ => break,
            };
        }
        id
    }
}

const fn unary(operator: UnaryOperator, value: i32) -> i32 {
    match operator {
        UnaryOperator::LogicalNot => (value == 0) as i32,
        UnaryOperator::Negate => value.wrapping_neg(),
        UnaryOperator::BitNot => !value,
        UnaryOperator::Plus => value,
    }
}

/// Division by 0 has no result.
const fn binary(operator: BinaryOperator, left: i32, right: i32) -> Option<i32> {
    Some(match operator {
        BinaryOperator::Add => left.wrapping_add(right),
        BinaryOperator::Subtract => left.wrapping_sub(right),
        BinaryOperator::Multiply => left.wrapping_mul(right),
        BinaryOperator::Divide => return integer::divide(left, right),
        BinaryOperator::Remainder => return integer::remainder(left, right),
        BinaryOperator::Power => integer::power(left, right),
        BinaryOperator::ShiftLeft => integer::shift_left(left, right),
        BinaryOperator::ShiftRight => integer::shift_right(left, right),
        BinaryOperator::ShiftRightUnsigned => integer::shift_right_unsigned(left, right),
        BinaryOperator::BitAnd => left & right,
        BinaryOperator::BitOr => left | right,
        BinaryOperator::BitXor => left ^ right,
        BinaryOperator::Order => integer::order(left, right),
        BinaryOperator::Equal | BinaryOperator::Like => (left == right) as i32,
        BinaryOperator::NotEqual => (left != right) as i32,
        BinaryOperator::Less => (left < right) as i32,
        BinaryOperator::LessEqual => (left <= right) as i32,
        BinaryOperator::Greater => (left > right) as i32,
        BinaryOperator::GreaterEqual => (left >= right) as i32,
    })
}
