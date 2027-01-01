//! Names in quotes, and what scripts ask about them.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found};
use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::types::Type;

impl Checker<'_, '_> {
    pub(super) fn name(&mut self, text: &str, span: Span) -> Found {
        let name = self.shared.names.value(text.as_bytes());
        self.add(ExpressionKind::Name(name), Some(Type::Name), span)
    }

    /// Checks an operator with at least one name.
    pub(super) fn compared_names(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        let is_beside_text = [first, second].contains(&Type::String);
        // QUIRK(a-text-beside-a-name-can-count-as-a-name): seen in UZDoom 5.0.4.
        let needed = match operator {
            BinaryOperator::Equal | BinaryOperator::NotEqual => Type::Name,
            BinaryOperator::Less
            | BinaryOperator::LessEqual
            | BinaryOperator::Greater
            | BinaryOperator::GreaterEqual
                if is_beside_text =>
            {
                Type::String
            }
            _ => {
                self.errors.report(span, NO_NAME);
                return None;
            }
        };
        if first != second && !is_beside_text {
            let (first, second) = (self.described(first), self.described(second));
            let message = format!("{first} cannot be compared with {second}");
            self.errors.report(span, message);
            return None;
        }
        self.convert(left, needed);
        self.convert(right, needed);
        let are_known = self.constant(left).and(self.constant(right)).is_some();
        // QUIRK(a-constant-cannot-be-a-bool): as with numbers.
        let result = if are_known { Type::Int } else { Type::Bool };
        Some((ExpressionKind::Binary(operator, left, right), result))
    }

    pub(super) fn is_name(&self, id: ExpressionId) -> bool {
        self.type_of(id) == Some(Type::Name)
    }
}

pub(super) const NO_NAME: &str = "this operator needs a number, not a name";
