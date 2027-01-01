//! Text: what scripts calculate with it.

use super::Checker;
use super::tree::{ExpressionId, ExpressionKind, relation};
use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::types::Type;

impl Checker<'_, '_> {
    /// Checks an operator with at least one text.
    pub(super) fn with_text(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        if relation(operator).is_none() {
            self.errors.report(span, NO_TEXT);
            return None;
        }
        if first == second {
            return Some((ExpressionKind::Binary(operator, left, right), Type::Bool));
        }
        let (first, second) = (self.described(first), self.described(second));
        let message = format!("{first} cannot be compared with {second}");
        self.errors.report(span, message);
        None
    }

    pub(super) fn is_text(&self, id: ExpressionId) -> bool {
        self.type_of(id) == Some(Type::String)
    }
}

pub(super) const NO_TEXT: &str = "this operator needs a number, not a text";
