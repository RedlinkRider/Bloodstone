//! Where objects of a class fit.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, NO_NUMBER};
use crate::error::quoted;
use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::types::Type;

impl Checker<'_, '_> {
    /// Whether a value of one type can be used as another one without a cast.
    pub(super) fn fits(&self, found: Type, needed: Type) -> bool {
        match (found, needed) {
            // An object is true unless it is `null`.
            (Type::Object(_) | Type::Null, Type::Bool)
            | (Type::Null, Type::Object(_) | Type::Null) => true,
            (Type::Object(found), Type::Object(needed)) => {
                self.program.index.is_kind_of(found, needed)
            }
            _ => !found.is_object() && !needed.is_object(),
        }
    }

    /// Reports a value that does not fit, and tells whether it does.
    pub(super) fn expect(&mut self, id: ExpressionId, needed: Type) -> bool {
        let Some(expression) = self.checked.expressions.get(id.0) else {
            return false;
        };
        let (found, span) = (expression.result, expression.span);
        match found.filter(|it| !self.fits(*it, needed)) {
            Some(found) => {
                self.mismatch(span, found, needed);
                false
            }
            None => true,
        }
    }

    pub(super) fn mismatch(&mut self, span: Span, found: Type, needed: Type) {
        let (needed, found) = (self.described(needed), self.described(found));
        let message = format!("expected {needed}, found {found}");
        self.errors.report(span, message);
    }

    fn described(&self, it: Type) -> String {
        match it {
            Type::Object(class) => {
                let name = self.program.index.class_name(class);
                format!("an object of the class {}", quoted(&name))
            }
            Type::Null => "`null`".to_owned(),
            Type::Int => "an `int`".to_owned(),
            _ => format!("a `{}`", it.word().unwrap_or_default()),
        }
    }

    /// Checks whether two values of which at least one is an object can be
    /// compared.
    pub(super) fn compared(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        if !matches!(operator, BinaryOperator::Equal | BinaryOperator::NotEqual) {
            self.errors.report(span, NO_NUMBER);
            return None;
        }
        let are_objects = first.is_object() && second.is_object();
        if !are_objects || !self.fits(first, second) && !self.fits(second, first) {
            let (first, second) = (self.described(first), self.described(second));
            let message = format!("{first} cannot be compared with {second}");
            self.errors.report(span, message);
            return None;
        }
        Some((ExpressionKind::Binary(operator, left, right), Type::Bool))
    }

    /// The type of a `?:` if at least one of its values is an object.
    // QUIRK(both-values-need-the-same-class): seen in UZDoom 5.0.4.
    pub(super) fn common(
        &mut self,
        then: ExpressionId,
        otherwise: ExpressionId,
        span: Span,
    ) -> Option<Type> {
        let (first, second) = (self.type_of(then)?, self.type_of(otherwise)?);
        match (first, second) {
            (_, Type::Null) if first.is_object() => Some(first),
            (Type::Null, Type::Object(_)) => Some(second),
            _ if first == second => Some(first),
            _ => {
                let (first, second) = (self.described(first), self.described(second));
                let message = format!("`?:` cannot give either {first} or {second}");
                self.errors.report(span, message);
                None
            }
        }
    }
}
