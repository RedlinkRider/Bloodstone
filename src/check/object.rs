//! Objects: where they fit, and their members.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found, NO_NUMBER};
use crate::error::quoted;
use crate::parse::tree::{self as parsed, BinaryOperator, Name};
use crate::resolve::Member;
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

    /// A name behind an object.
    pub(super) fn member(
        &mut self,
        object: parsed::ExpressionId,
        name: Name<'_>,
        span: Span,
    ) -> Found {
        let Some(object) = self.value(object) else {
            return Found::Neither;
        };
        let Some(found) = self.type_of(object) else {
            return Found::Neither;
        };
        let text = quoted(name.text);
        let Type::Object(class) = found else {
            let message = format!("{} has no member {text}", self.described(found));
            self.errors.report(name.span, message);
            return Found::Neither;
        };
        let message = match self.program.index.member_named(class, name.text) {
            Some(Member::Field(field)) => {
                let kind = field
                    .result
                    .map(|it| (ExpressionKind::Field(object, field), it));
                return self.add_found(kind, span);
            }
            Some(Member::Constant(constant)) => {
                // QUIRK(an-object-before-a-constant-is-ignored): not even a call
                // that gives it runs. Seen in UZDoom 5.0.4.
                let first = self.start(object);
                self.checked.expressions.truncate(first.0);
                return self.named_constant(constant, span);
            }
            Some(Member::Function(_)) => format!("{text} is a function, not a value"),
            Some(Member::Enumeration) | None => {
                format!("{} has no member {text}", self.described(found))
            }
        };
        self.errors.report(name.span, message);
        Found::Neither
    }
}
