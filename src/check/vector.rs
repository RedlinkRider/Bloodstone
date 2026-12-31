//! Vectors: rows of numbers, and their parts.

use super::tree::{ExpressionId, ExpressionKind, Place, VectorMethod};
use super::{Checker, Found};
use crate::parse::tree::{self as parsed, Argument, BinaryOperator, Name};
use crate::source::Span;
use crate::types::{Field, MAX_WIDTH, Type};

/// The parts of a vector or `Quat`, with the first number that each has and its type.
const PARTS: &[(&str, u8, Type)] = &[
    ("x", 0, Type::Double),
    ("y", 1, Type::Double),
    ("z", 2, Type::Double),
    ("w", 3, Type::Double),
    ("xy", 0, Type::Vector2),
    ("xyz", 0, Type::Vector3),
];

const METHODS: [(&str, VectorMethod); 9] = [
    ("Length", VectorMethod::Length),
    ("LengthSquared", VectorMethod::LengthSquared),
    ("Sum", VectorMethod::Sum),
    ("Unit", VectorMethod::Unit),
    ("Angle", VectorMethod::Angle),
    ("Conjugate", VectorMethod::Conjugate),
    ("Inverse", VectorMethod::Inverse),
    ("PlusZ", VectorMethod::PlusZ),
    ("ToVector", VectorMethod::ToVector),
];

/// The method of a vector, or of a number, with that name.
pub(super) fn method_of(whole: Type, name: &str) -> Option<VectorMethod> {
    let found = METHODS.iter().find(|it| it.0.eq_ignore_ascii_case(name));
    found.map(|it| it.1).filter(|method| match method {
        VectorMethod::PlusZ => whole == Type::Vector3,
        VectorMethod::ToVector => is_number(whole),
        VectorMethod::Conjugate | VectorMethod::Inverse => whole == Type::Quat,
        VectorMethod::Sum | VectorMethod::Angle => whole.is_vector() && whole != Type::Quat,
        VectorMethod::Length | VectorMethod::LengthSquared | VectorMethod::Unit => {
            whole.is_vector()
        }
    })
}

impl Checker<'_, '_> {
    /// Checks a vector such as `(1, 2)`. Smaller ones can be parts of it.
    pub(super) fn vector(&mut self, parts: &[parsed::ExpressionId], span: Span) -> Found {
        let values: Vec<_> = parts.iter().map(|it| self.value(*it)).collect();
        let values = values.into_iter().collect::<Option<Vec<_>>>();
        let Some((values, width)) = values.and_then(|it| self.in_a_row(it)) else {
            return Found::Neither;
        };
        let Some(result) = Type::vector(width) else {
            let message = format!("a vector has at most 4 numbers, found {width}");
            self.errors.report(span, message);
            return Found::Neither;
        };
        self.add(ExpressionKind::Vector(values), Some(result), span)
    }

    /// Checks what makes a `Quat`, such as `Quat(1, 2, 3, 4)`.
    pub(super) fn quat(&mut self, arguments: &[Argument<'_>], span: Span) -> Found {
        let values = self.plain_arguments("Quat", 1..=MAX_WIDTH, arguments, span);
        let Some((values, width)) = values.and_then(|it| self.in_a_row(it)) else {
            return Found::Neither;
        };
        if width != MAX_WIDTH {
            let message = format!("a `Quat` has {MAX_WIDTH} numbers, found {width}");
            self.errors.report(span, message);
            return Found::Neither;
        }
        self.add(ExpressionKind::Vector(values), Some(Type::Quat), span)
    }

    /// Makes a `double` of all but smaller vectors, and counts the numbers.
    fn in_a_row(&mut self, values: Vec<ExpressionId>) -> Option<(Vec<ExpressionId>, usize)> {
        let mut are_numbers = true;
        for value in &values {
            let result = self.type_of(*value);
            if !result.is_some_and(|it| (2..MAX_WIDTH).contains(&it.width())) {
                are_numbers &= self.expect(*value, Type::Double);
                self.convert(*value, Type::Double);
            }
        }
        let widths = values.iter().filter_map(|it| self.type_of(*it));
        let width = widths.map(Type::width).sum();
        are_numbers.then_some((values, width))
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

    /// A call of a method of vectors.
    pub(super) fn vector_method(
        &mut self,
        method: VectorMethod,
        vector: ExpressionId,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let mut argument = None;
        if method == VectorMethod::ToVector {
            // QUIRK(tovector-ignores-its-arguments): seen in UZDoom 5.0.4.
            self.checked.expressions.truncate(vector.0 + 1);
            self.convert(vector, Type::Double);
        } else {
            let entry = METHODS.iter().find(|it| it.1 == method);
            let count = usize::from(method == VectorMethod::PlusZ);
            let name = entry.map_or("", |it| it.0);
            let values = self.plain_arguments(name, count..=count, arguments, span);
            let Some(values) = values else {
                return Found::Neither;
            };
            argument = values.first().copied();
        }
        if let Some(argument) = argument {
            self.convert(argument, Type::Double);
        }
        let result = match method {
            VectorMethod::ToVector => Some(Type::Vector2),
            VectorMethod::Unit
            | VectorMethod::Conjugate
            | VectorMethod::Inverse
            | VectorMethod::PlusZ => self.type_of(vector),
            VectorMethod::Length
            | VectorMethod::LengthSquared
            | VectorMethod::Sum
            | VectorMethod::Angle => Some(Type::Double),
        };
        let kind = ExpressionKind::VectorMethod(method, vector, argument);
        self.add(kind, result, span)
    }

    /// A calculation that has a vector as one of its values, or an operator that
    /// needs one.
    pub(super) fn calculated_vector(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        let Some(result) = result_of(operator, first, second) else {
            return self.refused_vector(first, second, span);
        };
        self.as_factor(left);
        self.as_factor(right);
        Some((ExpressionKind::Binary(operator, left, right), result))
    }

    /// A calculation with a variable or field that is set to the result, if one of
    /// both is a vector.
    pub(super) fn changed_vector(
        &mut self,
        operator: BinaryOperator,
        (place, old): (Place, Type),
        value: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let by = self.type_of(value)?;
        if result_of(operator, old, by) != Some(old) {
            return self.refused_vector(old, by, span);
        }
        self.as_factor(value);
        Some((ExpressionKind::Change(place, operator, value), old))
    }

    fn refused_vector<T>(&mut self, left: Type, right: Type, span: Span) -> Option<T> {
        let (left, right) = (self.described(left), self.described(right));
        let message = format!("this operator does not work with {left} and {right}");
        self.errors.report(span, message);
        None
    }

    /// Makes a `double` of the number beside a vector.
    fn as_factor(&mut self, id: ExpressionId) {
        if !self.is_vector(id) {
            self.convert(id, Type::Double);
        }
    }

    pub(super) fn is_vector(&self, id: ExpressionId) -> bool {
        self.type_of(id).is_some_and(Type::is_vector)
    }
}

fn is_number(it: Type) -> bool {
    it.is_whole() || matches!(it, Type::Bool | Type::Double)
}

/// What a calculation with vectors gives, if there is one for these types.
fn result_of(operator: BinaryOperator, left: Type, right: Type) -> Option<Type> {
    let is_same = left == right && left.is_vector();
    match operator {
        // QUIRK(a-vector3-and-a-vector2): `z` stays as it is. Seen in UZDoom 5.0.4.
        BinaryOperator::Add | BinaryOperator::Subtract => {
            (is_same || (left, right) == (Type::Vector3, Type::Vector2)).then_some(left)
        }
        BinaryOperator::Multiply
            if left == Type::Quat && matches!(right, Type::Quat | Type::Vector3) =>
        {
            Some(right)
        }
        BinaryOperator::Multiply if is_number(left) && right.is_vector() => Some(right),
        BinaryOperator::Multiply | BinaryOperator::Divide => {
            (left.is_vector() && is_number(right)).then_some(left)
        }
        BinaryOperator::Dot => (is_same && left != Type::Quat).then_some(Type::Double),
        BinaryOperator::Cross => (is_same && left == Type::Vector3).then_some(left),
        BinaryOperator::Equal | BinaryOperator::NotEqual | BinaryOperator::Like => {
            is_same.then_some(Type::Bool)
        }
        _ => None,
    }
}
