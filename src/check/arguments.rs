//! Which argument of a call is meant for which parameter.

use std::collections::BTreeMap;
use std::iter::repeat_n;
use std::ops::Range;

use super::constant::Constant;
use super::named::DefaultValue;
use super::tree::{ExpressionId, ExpressionKind};
use super::{Called, Checker, Found, wrong_count};
use crate::error::quoted;
use crate::maths::BuiltIn;
use crate::parse::tree::{self as parsed, Argument};
use crate::resolve::{Function, Meaning};
use crate::source::Span;
use crate::types::{FunctionId, Type};

/// How many numbers the default values that the calls of a program add can have.
/// Each takes about 100 bytes while loading, so without a limit a short script could fill the memory.
const MAX_ADDED: usize = 1_000_000;

/// A step in checking an expression.
enum Waiting {
    /// The places of expressions that stand in a row.
    Row(Range<usize>),
    /// A call leaves out this parameter, but not all after it.
    Default(FunctionId, usize, Span),
}

impl<'all> Checker<'all, '_> {
    /// Checks an expression with all its parts, in the order in which they are
    /// evaluated. It is that of the text, apart from the calls of `rearranged`.
    /// Gives the place that the first of them has among the checked ones.
    // QUIRK(arguments-run-in-the-order-of-the-parameters): seen in UZDoom 5.0.4.
    pub(super) fn expressions(&mut self, root: parsed::Root) -> ExpressionId {
        let first = ExpressionId(self.checked.expressions.len());
        let body = self.body;
        self.found.clear();
        self.found.resize(root.parts().count(), Found::Neither);
        self.first = root.first;
        let calls = self.rearranged(root);
        // A list and not the stack of the host holds what is left.
        let mut waiting = vec![Waiting::Row(root.first.0..root.id.0 + 1)];
        while let Some(next) = waiting.pop() {
            let row = match next {
                Waiting::Row(row) if !row.is_empty() => row,
                Waiting::Row(_) => continue,
                Waiting::Default(function, index, span) => {
                    let value = self.default(function, index, span);
                    self.left_out.push(value);
                    continue;
                }
            };
            let id = parsed::ExpressionId(row.start);
            let expression = body.tree.expressions.get(id.0);
            let found = match expression.zip(body.meanings.get(id.0)) {
                Some((expression, meaning)) => self.expression(expression, *meaning),
                None => Found::Neither,
            };
            if let Some(place) = self.found.get_mut(id.0 - root.first.0) {
                *place = found;
            }
            let arranged = calls.get(&id.0).and_then(|it| self.arranged(*it, found));
            if let (Some(arguments), Some(call)) = (arranged, calls.get(&id.0)) {
                waiting.push(Waiting::Row(call.0..row.end));
                waiting.extend(arguments);
            } else {
                waiting.push(Waiting::Row(id.0 + 1..row.end));
            }
        }
        first
    }

    /// The calls that name some of their arguments and those of `VectorAngle`, each
    /// at the place of what it calls, which comes right before its arguments.
    fn rearranged(&self, root: parsed::Root) -> BTreeMap<usize, parsed::ExpressionId> {
        let calls = root.parts().filter_map(|id| {
            let call = self.body.tree.expressions.get(id.0)?;
            let parsed::ExpressionKind::Call(called, arguments) = &call.kind else {
                return None;
            };
            let has_names = arguments.iter().any(|it| it.name.is_some());
            (has_names || self.starts_with_the_last(*called)).then_some((called.0, id))
        });
        calls.collect()
    }

    // QUIRK(vectorangle-starts-with-its-second-argument): seen in UZDoom 5.0.4.
    fn starts_with_the_last(&self, called: parsed::ExpressionId) -> bool {
        let meaning = self.body.meanings.get(called.0);
        matches!(meaning, Some(Meaning::BuiltIn(BuiltIn::VectorAngle)))
    }

    /// The arguments of a call in the order of the parameters, the last first.
    fn arranged(&self, id: parsed::ExpressionId, called: Found) -> Option<Vec<Waiting>> {
        let call = self.body.tree.expressions.get(id.0)?;
        let parsed::ExpressionKind::Call(name, arguments) = &call.kind else {
            return None;
        };
        let row = |it: &Argument<'_>| Waiting::Row(it.value.first.0..it.value.id.0 + 1);
        let Found::Function(Called { function, .. }) = called else {
            let is_reversed = self.starts_with_the_last(*name);
            return is_reversed.then(|| arguments.iter().map(row).collect());
        };
        let assigned = self.program.functions.get(function.index())?;
        // A mistake is reported when the call itself is checked.
        let mut assigned = assign(assigned, arguments, call.span).ok()?;
        assigned.truncate(given(&assigned));
        let parts = assigned.into_iter().enumerate();
        let parts = parts.map(|(index, argument)| match argument {
            Some(it) => row(it),
            None => Waiting::Default(function, index, call.span),
        });
        Some(parts.rev().collect())
    }

    /// Finds the values for the parameters of a function. Without them there
    /// has been an error.
    pub(super) fn arguments(
        &mut self,
        id: FunctionId,
        function: &'all Function<'_>,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Option<Vec<ExpressionId>> {
        let assigned = match assign(function, arguments, span) {
            Ok(assigned) => assigned,
            Err((span, message)) => {
                self.errors.report(span, message);
                // Their own mistakes are reported too.
                for argument in arguments {
                    self.value(argument.value.id);
                }
                return None;
            }
        };
        let (before, after) = assigned.split_at(given(&assigned));
        let left_out = before.iter().filter(|it| it.is_none()).count();
        let start = self.left_out.len().saturating_sub(left_out);
        let mut left_out = self.left_out.split_off(start).into_iter();
        let values: Vec<_> = before
            .iter()
            .zip(function.parameter_types())
            .map(|(argument, parameter)| match argument {
                Some(it) if parameter.is_place() => self.reference(it.value.id, parameter.needed),
                Some(it) => self.value(it.value.id),
                None => left_out.next().flatten(),
            })
            .collect();
        let mut values = values.into_iter().collect::<Option<Vec<_>>>()?;
        let missing = assigned.iter().zip(function.parameter_types());
        let missing = missing.filter(|it| it.0.is_none());
        let missing = missing.map(|it| it.1.needed.width()).sum();
        if !self.may_add(missing, span) {
            return None;
        }
        let by_value = values.iter().zip(function.parameter_types());
        for (value, parameter) in by_value.filter(|it| !it.1.is_place()) {
            self.convert(*value, parameter.needed);
        }
        for index in (before.len()..).take(after.len()) {
            values.push(self.default(id, index, span)?);
        }
        Some(values)
    }

    /// Counts the numbers of default values, and tells whether a call may add them.
    fn may_add(&mut self, count: usize, span: Span) -> bool {
        let before = *self.added;
        *self.added += count;
        if before <= MAX_ADDED && *self.added > MAX_ADDED {
            let message = format!(
                "calls add default values with more than {MAX_ADDED} numbers in all scripts together"
            );
            self.errors.report(span, message);
        }
        count == 0 || *self.added <= MAX_ADDED
    }

    /// Adds the default value of a parameter.
    pub(super) fn default(
        &mut self,
        id: FunctionId,
        index: usize,
        span: Span,
    ) -> Option<ExpressionId> {
        let function = self.program.functions.get(id.index())?;
        let needed = function.parameter_types().get(index)?.needed;
        let value = index.checked_sub(function.required()).and_then(|index| {
            let defaults = self.defaults.get(id.index())?;
            *defaults.get(index)?
        });
        // Without a value there is an error in any case.
        let kind = match value.unwrap_or(DefaultValue::Single(Constant::Int(0))) {
            DefaultValue::Single(value) => value.converted(needed),
            DefaultValue::Vector(vector, numbers) => {
                let numbers = numbers.into_iter().take(vector.width());
                let numbers =
                    numbers.map(|it| self.added(ExpressionKind::Double(it), Type::Double, span));
                ExpressionKind::Vector(numbers.collect::<Option<_>>()?)
            }
        };
        self.added(kind, needed, span)
    }

    fn added(&mut self, kind: ExpressionKind, result: Type, span: Span) -> Option<ExpressionId> {
        match self.add(kind, Some(result), span) {
            Found::Value(value) => Some(value),
            _ => None,
        }
    }
}

/// How many parameters there are up to the last one that has an argument.
fn given(assigned: &[Option<&Argument<'_>>]) -> usize {
    let last = assigned.iter().rposition(Option::is_some);
    last.map_or(0, |last| last + 1)
}

/// Finds the argument for each parameter. One is missing if the parameter has a
/// default value.
fn assign<'call, 'text>(
    function: &Function<'_>,
    arguments: &'call [Argument<'text>],
    span: Span,
) -> Result<Vec<Option<&'call Argument<'text>>>, (Span, String)> {
    let parameters = &function.parameters;
    let name = function.name.text;
    let (least, count) = (function.required(), arguments.len());
    let has_names = arguments.iter().any(|it| it.name.is_some());
    // With names, what is missing can be told more exactly.
    let fewest = if has_names { 0 } else { least };
    if !(fewest..=parameters.len()).contains(&count) {
        return Err((span, wrong_count(name, least..=parameters.len(), count)));
    }
    let mut assigned: Vec<_> = repeat_n(None, parameters.len()).collect();
    let mut next = 0;
    for argument in arguments {
        if let Some(name) = argument.name {
            let is_meant = |it: &parsed::Name<'_>| it.text.eq_ignore_ascii_case(name.text);
            // Two parameters may have the same name.
            if !parameters.get(next).is_some_and(is_meant) {
                next = parameters.iter().position(is_meant).ok_or_else(|| {
                    let (function, name) = (quoted(function.name.text), quoted(name.text));
                    let message = format!("{function} has no parameter {name}");
                    (argument.name.map_or(span, |it| it.span), message)
                })?;
            }
        }
        // QUIRK(the-last-value-for-a-parameter-counts): seen in UZDoom 5.0.4.
        let Some(place) = assigned.get_mut(next) else {
            let last = parameters.last().map_or("", |it| it.text);
            let (function, last) = (quoted(name), quoted(last));
            let message = format!("{function} has no parameter after {last} for the next argument");
            return Err((span, message));
        };
        *place = Some(argument);
        next += 1;
    }
    let missing = assigned.iter().take(least).position(Option::is_none);
    match missing.and_then(|index| parameters.get(index)) {
        Some(parameter) => {
            let (function, parameter) = (quoted(name), quoted(parameter.text));
            let message = format!("{function} needs a value for {parameter}");
            Err((span, message))
        }
        None => Ok(assigned),
    }
}
