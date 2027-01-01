//! Calls that take a format and its values, such as `String.Format("%d lives", 3)`.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found};
use crate::error::quoted;
use crate::parse::tree::Argument;
use crate::source::Span;
use crate::text::TextFunction;
use crate::types::Type;

impl Checker<'_, '_> {
    /// A call such as `String.Format("%d", 5)`, or `text.AppendFormat("%d", 5)` with a
    /// text.
    // Whether the values fit the format is known only while running, as the format can
    // be a variable.
    pub(super) fn format(
        &mut self,
        function: TextFunction,
        text: Option<ExpressionId>,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let values = arguments.iter().map(|it| self.value(it.value.id));
        let values: Vec<_> = values.collect();
        if let Err((span, message)) = check_names(function, arguments, span) {
            self.errors.report(span, message);
            return Found::Neither;
        }
        let Some(mut values) = values.into_iter().collect::<Option<Vec<_>>>() else {
            return Found::Neither;
        };
        if let Some(format) = values.first() {
            self.convert(*format, Type::String);
        }
        if let Some(text) = text {
            if !self.can_be_changed(text, function, span) {
                return Found::Neither;
            }
            values.insert(0, text);
        }
        let kind = ExpressionKind::TextFunction(function, values);
        self.add(kind, function.results().first().copied(), span)
    }
}

/// Checks that there is a format, and that the values behind it have no names.
fn check_names(
    function: TextFunction,
    arguments: &[Argument<'_>],
    span: Span,
) -> Result<(), (Span, String)> {
    let name = quoted(function.name());
    let Some((first, rest)) = arguments.split_first() else {
        return Err((span, format!("{name} needs a format")));
    };
    if let Some(given) = first.name
        && !function
            .parameters()
            .iter()
            .any(|it| it.0.eq_ignore_ascii_case(given.text))
    {
        let message = format!("{name} has no parameter {}", quoted(given.text));
        return Err((given.span, message));
    }
    match rest.iter().find_map(|it| it.name) {
        Some(given) => Err((
            given.span,
            "the values of a format have no names".to_owned(),
        )),
        None => Ok(()),
    }
}
