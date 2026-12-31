//! Calls of the functions that are part of the language.

use std::ops::RangeInclusive;

use super::constant::extreme;
use super::tree::{ExpressionId, ExpressionKind, VectorMethod};
use super::{Checker, Found, wrong_count};
use crate::maths::{BuiltIn, Extreme, Maths};
use crate::parse::tree::Argument;
use crate::source::Span;
use crate::types::Type;

impl Checker<'_, '_> {
    pub(super) fn built_in(
        &mut self,
        function: BuiltIn,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let count = match function {
            BuiltIn::Extreme(_) => 2..=usize::MAX,
            BuiltIn::Clamp => 3..=3,
            BuiltIn::ATan2 | BuiltIn::VectorAngle => 1..=2,
            BuiltIn::Abs | BuiltIn::Maths(_) => 1..=1,
        };
        let values = self.plain_arguments(function.name(), count, arguments, span);
        let Some(values) = values else {
            return Found::Neither;
        };
        if let (BuiltIn::ATan2 | BuiltIn::VectorAngle, &[vector]) = (function, &values[..]) {
            if !self.is_vector(vector) || self.type_of(vector) == Some(Type::Quat) {
                let found = self.type_of(vector).map(|it| self.described(it));
                let message = format!("expected a vector, found {}", found.unwrap_or_default());
                let value = arguments.first().map(|it| self.span(it.value.id));
                self.errors.report(value.unwrap_or(span), message);
                return Found::Neither;
            }
            let kind = ExpressionKind::VectorMethod(VectorMethod::Angle, vector, None);
            return self.add(kind, Some(Type::Double), span);
        }
        // Every number fits a `double`, and nothing else does.
        let are_numbers = values.iter().map(|it| self.expect(*it, Type::Double));
        if are_numbers.filter(|it| !it).count() > 0 {
            return Found::Neither;
        }
        let (kind, result) = match (function, &values[..]) {
            (BuiltIn::Extreme(which), _) => {
                let result = self.extreme_type(&values);
                (ExpressionKind::Extreme(which, values), result)
            }
            (BuiltIn::Clamp, &[value, low, high]) => self.clamp(value, low, high),
            (BuiltIn::Abs, &[value]) => match self.type_of(value) {
                // It has no sign.
                Some(Type::Bool) => return Found::Value(value),
                Some(Type::Double) => (ExpressionKind::Maths(Maths::Abs, value), Type::Double),
                other => (ExpressionKind::Abs(value), other.unwrap_or(Type::Int)),
            },
            (_, &[y, x]) => {
                self.convert(y, Type::Double);
                self.convert(x, Type::Double);
                let (y, x) = if function == BuiltIn::ATan2 {
                    (y, x)
                } else {
                    (x, y)
                };
                (ExpressionKind::Direction { y, x }, Type::Double)
            }
            (BuiltIn::Maths(function), &[value]) => {
                self.convert(value, Type::Double);
                (ExpressionKind::Maths(function, value), Type::Double)
            }
            // The count was checked.
            _ => return Found::Neither,
        };
        self.add(kind, Some(result), span)
    }

    /// The type of the smallest or largest of these numbers. If it is a `double`, all
    /// of them become one.
    fn extreme_type(&mut self, values: &[ExpressionId]) -> Type {
        let is_double = values.iter().any(|it| self.is_double(*it));
        if is_double {
            values.iter().for_each(|it| self.convert(*it, Type::Double));
            return Type::Double;
        }
        let first = values.first().and_then(|it| self.type_of(*it));
        let are_known = values.iter().all(|it| self.constant(*it).is_some());
        match first {
            Some(first) if are_known => first,
            _ if values.iter().all(|it| self.is_never_below_0(*it)) => Type::Uint,
            _ => Type::Int,
        }
    }

    fn clamp(
        &mut self,
        value: ExpressionId,
        low: ExpressionId,
        high: ExpressionId,
    ) -> (ExpressionKind, Type) {
        let inner = self.extreme_type(&[value, low]);
        let lowest = self.constant(value).zip(self.constant(low));
        let lowest = lowest.map(|(value, low)| extreme(Extreme::Max, value, low));
        let result = if inner == Type::Double || self.is_double(high) {
            self.convert(high, Type::Double);
            Type::Double
        } else if lowest.is_some() && self.constant(high).is_some() {
            inner
        } else if (inner == Type::Uint || lowest.is_some_and(|it| it.int() > 0))
            && self.is_never_below_0(high)
        {
            Type::Uint
        } else {
            Type::Int
        };
        let kind = ExpressionKind::Clamp {
            value,
            low,
            high,
            inner,
        };
        (kind, result)
    }

    /// Whether a whole number counts as one without a sign.
    // QUIRK(min-and-max-can-make-a-uint): seen in UZDoom 5.0.4.
    fn is_never_below_0(&self, id: ExpressionId) -> bool {
        matches!(self.type_of(id), Some(Type::Uint | Type::Bool))
            || self.constant(id).is_some_and(|it| it.int() > 0)
    }

    /// The arguments of something that no script declares. They cannot have names.
    pub(super) fn plain_arguments(
        &mut self,
        name: &str,
        expected: RangeInclusive<usize>,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Option<Vec<ExpressionId>> {
        let is_count_right = expected.contains(&arguments.len());
        if !is_count_right {
            let message = wrong_count(name, expected, arguments.len());
            self.errors.report(span, message);
        }
        for name in arguments.iter().filter_map(|it| it.name) {
            let message = "only an argument of a function can have a name";
            self.errors.report(name.span, message);
        }
        let values: Vec<_> = arguments.iter().map(|it| self.value(it.value.id)).collect();
        let values = values.into_iter().collect::<Option<_>>();
        values.filter(|_| is_count_right)
    }
}
