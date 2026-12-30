//! Which argument of a call is meant for which parameter.

use std::iter::repeat_n;

use super::constant::Constant;
use super::tree::ExpressionId;
use super::{Checker, Found, wrong_count};
use crate::error::quoted;
use crate::parse::tree::{self as parsed, Argument};
use crate::resolve::{Body, Function, Meaning, Resolved};
use crate::source::Span;
use crate::types::FunctionId;

/// How many default values the calls of a program can add. Each takes about 100
/// bytes while loading, so without a limit a short script could fill the memory.
pub(super) const MAX_ADDED: usize = 1_000_000;

/// Finds the call that adds one default value too many, before any is added.
pub(super) fn too_many_added(program: &Resolved<'_>) -> Option<Span> {
    let bodies = program.functions.iter().filter_map(|it| it.body.as_ref());
    let mut added = 0;
    for body in program.values.iter().chain(bodies) {
        for expression in &body.tree.expressions {
            added += left_out(program, body, &expression.kind);
            if added > MAX_ADDED {
                return Some(expression.span);
            }
        }
    }
    None
}

/// How many arguments a call has less than its function has parameters.
fn left_out(program: &Resolved<'_>, body: &Body<'_>, kind: &parsed::ExpressionKind<'_>) -> usize {
    let parsed::ExpressionKind::Call(called, arguments) = kind else {
        return 0;
    };
    let Some(&Meaning::Function(function)) = body.meanings.get(called.0) else {
        return 0;
    };
    let function = program.functions.get(function.index());
    function.map_or(0, |it| it.parameters.len().saturating_sub(arguments.len()))
}

/// A step in checking an expression.
pub(super) enum Part {
    Expression(parsed::ExpressionId),
    /// A call leaves out this parameter, but not all after it.
    Default(FunctionId, usize, Span),
}

enum Waiting {
    Part(Part),
    /// The places of expressions that stand in a row.
    Row(std::ops::Range<usize>),
}

impl<'all> Checker<'all, '_> {
    /// An expression and its parts in the order in which they are evaluated.
    /// It is that of the text, apart from arguments with a name.
    // QUIRK(arguments-run-in-the-order-of-the-parameters): seen in UZDoom 5.0.4.
    pub(super) fn order(&self, root: parsed::Root) -> Vec<Part> {
        // Found from the end, where each call comes before its arguments. A
        // list and not the stack of the host holds what is left.
        let mut parts = Vec::new();
        let mut waiting = vec![Waiting::Row(root.first.0..root.id.0 + 1)];
        while let Some(next) = waiting.pop() {
            let row = match next {
                Waiting::Row(row) => row,
                Waiting::Part(part) => {
                    parts.push(part);
                    continue;
                }
            };
            for id in row.clone().rev().map(parsed::ExpressionId) {
                parts.push(Part::Expression(id));
                if let Some((first, arguments)) = self.arranged(id) {
                    waiting.push(Waiting::Row(row.start..first.0));
                    waiting.extend(arguments);
                    break;
                }
            }
        }
        parts.reverse();
        parts
    }

    /// The arguments of a call in the order of the parameters, and where they
    /// start in the text. Only for a call that names some.
    fn arranged(
        &self,
        id: parsed::ExpressionId,
    ) -> Option<(parsed::ExpressionId, impl Iterator<Item = Waiting>)> {
        let call = self.body.tree.expressions.get(id.0)?;
        let parsed::ExpressionKind::Call(called, arguments) = &call.kind else {
            return None;
        };
        if arguments.iter().all(|it| it.name.is_none()) {
            return None;
        }
        let Some(&Meaning::Function(function)) = self.body.meanings.get(called.0) else {
            return None;
        };
        let assigned = self.program.functions.get(function.index())?;
        // A mistake is reported when the call itself is checked.
        let mut assigned = assign(assigned, arguments, call.span).ok()?;
        assigned.truncate(given(&assigned));
        let parts = assigned.into_iter().enumerate();
        let parts = parts.map(move |(index, argument)| match argument {
            Some(it) => Waiting::Row(it.value.first.0..it.value.id.0 + 1),
            None => Waiting::Part(Part::Default(function, index, call.span)),
        });
        Some((arguments.first()?.value.first, parts))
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
            .map(|argument| match argument {
                Some(it) => self.value(it.value.id),
                None => left_out.next().flatten(),
            })
            .collect();
        let mut values = values.into_iter().collect::<Option<Vec<_>>>()?;
        for (value, needed) in values.iter().zip(&function.signature.parameters) {
            self.convert(*value, *needed);
        }
        for index in (before.len()..).take(after.len()) {
            values.push(self.default(id, index, span)?);
        }
        Some(values)
    }

    /// Adds the default value of a parameter.
    pub(super) fn default(
        &mut self,
        id: FunctionId,
        index: usize,
        span: Span,
    ) -> Option<ExpressionId> {
        let function = self.program.functions.get(id.index())?;
        let needed = *function.signature.parameters.get(index)?;
        let value = index.checked_sub(function.required()).and_then(|index| {
            let defaults = self.defaults.get(id.index())?;
            *defaults.get(index)?
        });
        // Without a value there is an error in any case.
        let value = value.unwrap_or(Constant::Int(0));
        match self.add(value.converted(needed), Some(needed), span) {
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
