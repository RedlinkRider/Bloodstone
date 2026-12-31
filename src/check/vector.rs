//! Vectors: rows of numbers, and their parts.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found};
use crate::parse::tree::{self as parsed, Name};
use crate::source::Span;
use crate::types::{Field, Type};

/// The parts of a vector, with the first number that each has and its type.
const PARTS: &[(&str, u8, Type)] = &[
    ("x", 0, Type::Double),
    ("y", 1, Type::Double),
    ("z", 2, Type::Double),
    ("xy", 0, Type::Vector2),
];

impl Checker<'_, '_> {
    /// Checks a vector such as `(1, 2)`. Smaller ones can be parts of it.
    pub(super) fn vector(&mut self, parts: &[parsed::ExpressionId], span: Span) -> Found {
        let values: Vec<_> = parts.iter().map(|it| self.value(*it)).collect();
        let Some(values) = values.into_iter().collect::<Option<Vec<_>>>() else {
            return Found::Neither;
        };
        let mut are_numbers = true;
        for value in &values {
            if !self.is_vector(*value) {
                are_numbers &= self.expect(*value, Type::Double);
                self.convert(*value, Type::Double);
            }
        }
        if !are_numbers {
            return Found::Neither;
        }
        let widths = values.iter().filter_map(|it| self.type_of(*it));
        let width = widths.map(Type::width).sum();
        let Some(result) = Type::vector(width) else {
            let message = if width == 4 {
                "a vector of 4 numbers is not supported yet".to_owned()
            } else {
                format!("a vector has at most 4 numbers, found {width}")
            };
            self.errors.report(span, message);
            return Found::Neither;
        };
        self.add(ExpressionKind::Vector(values), Some(result), span)
    }

    /// A part of a vector that lies in a variable or field.
    pub(super) fn vector_part(
        &mut self,
        vector: ExpressionId,
        whole: Type,
        name: Name<'_>,
        span: Span,
    ) -> Found {
        let mut parts = PARTS.iter();
        let part = parts.find(|(text, first, result)| {
            let end = usize::from(*first) + result.width();
            text.eq_ignore_ascii_case(name.text) && end <= whole.width() && *result != whole
        });
        let Some(&(_, first, result)) = part else {
            return self.no_member(whole, name);
        };
        let further = |field: Field| Field {
            index: field.index.saturating_add(first.into()),
            result: Some(result),
            is_float: false,
        };
        let expression = self.checked.expressions.get_mut(vector.0);
        let Some(expression) = expression else {
            return Found::Neither;
        };
        match &mut expression.kind {
            ExpressionKind::Local(_, offset) => *offset = offset.saturating_add(first),
            ExpressionKind::Field(_, field) | ExpressionKind::Part(_, field) => {
                *field = further(*field);
            }
            _ => {
                let message = "only a vector in a variable or field has parts with names";
                self.errors.report(name.span, message);
                return Found::Neither;
            }
        }
        (expression.result, expression.span) = (Some(result), span);
        Found::Value(vector)
    }

    pub(super) fn is_vector(&self, id: ExpressionId) -> bool {
        self.type_of(id).is_some_and(Type::is_vector)
    }
}
