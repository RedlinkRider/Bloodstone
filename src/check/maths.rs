//! Calls of the functions that are part of the language.

use std::ops::RangeInclusive;

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found, wrong_count};
use crate::maths::Maths;
use crate::parse::tree::Argument;
use crate::source::Span;
use crate::types::Type;

impl Checker<'_, '_> {
    pub(super) fn maths(
        &mut self,
        function: Maths,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let values = self.plain_arguments(function.name(), 1..=1, arguments, span);
        let Some(&[value]) = values.as_deref() else {
            return Found::Neither;
        };
        if !self.expect(value, Type::Double) {
            return Found::Neither;
        }
        self.convert(value, Type::Double);
        let kind = ExpressionKind::Maths(function, value);
        self.add(kind, Some(Type::Double), span)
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
