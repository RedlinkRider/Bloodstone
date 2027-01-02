//! Which argument of a call is meant for which parameter.

use std::collections::BTreeMap;
use std::iter::repeat_n;
use std::ops::{Range, RangeInclusive};

use super::constant::Constant;
use super::named::DefaultValue;
use super::tree::{ExpressionId, ExpressionKind};
use super::{Called, Checker, Found, wrong_count};
use crate::error::quoted;
use crate::maths::BuiltIn;
use crate::parse::tree::{self as parsed, Argument};
use crate::quaternion::QuatFunction;
use crate::resolve::{Function, Meaning};
use crate::source::Span;
use crate::text::{TextFunction, TextParameter};
use crate::types::{FunctionId, TextId, Type};

/// How many numbers the default values that the calls of a program add can have.
/// Each takes about 100 bytes while loading, so without a limit a short script could fill the memory.
const MAX_ADDED: usize = 1_000_000;

/// A step in checking an expression.
enum Waiting {
    /// The places of expressions that stand in a row.
    Row(Range<usize>),
    /// A call leaves out this parameter, but not all after it.
    Default(FunctionId, usize, Span),
    /// The same for a function of a text.
    TextDefault(&'static TextParameter, Span),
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
                Waiting::TextDefault(parameter, span) => {
                    let value = self.text_default(parameter, span);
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
        // A mistake is reported when the call itself is checked.
        let function = match called {
            Found::Function(Called { function, .. }) => function,
            Found::QuatFunction(function) => {
                let assigned = assign_quat(function, arguments, call.span).ok()?;
                return Some(assigned.into_iter().flatten().map(row).rev().collect());
            }
            Found::TextFunction(function, _) => {
                let mut assigned = assign_text(function, arguments, call.span).ok()?;
                assigned.truncate(given(&assigned));
                let parts = assigned.into_iter().zip(function.parameters());
                let parts = parts.map(|(argument, parameter)| match argument {
                    Some(it) => row(it),
                    None => Waiting::TextDefault(parameter, call.span),
                });
                return Some(parts.rev().collect());
            }
            _ => {
                let is_reversed = self.starts_with_the_last(*name);
                return is_reversed.then(|| arguments.iter().map(row).collect());
            }
        };
        let assigned = self.program.functions.get(function.index())?;
        let mut assigned = assign_to(assigned, arguments, call.span).ok()?;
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
        let assigned = assign_to(function, arguments, span);
        let mut assigned = self.without_mistake(assigned, arguments)?;
        let further = assigned.split_off(function.parameters.len());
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
        if function.signature.has_format {
            let further = further.into_iter().flatten();
            let further: Vec<_> = further.map(|it| self.value(it.value.id)).collect();
            let mut parts = vec![values.pop()?];
            parts.extend(further.into_iter().collect::<Option<Vec<_>>>()?);
            let format = ExpressionKind::TextFunction(TextFunction::Format, parts);
            values.push(self.added(format, Type::String, span)?);
        }
        Some(values)
    }

    /// A call such as `Quat.SLerp(from, to, 0.5)`.
    pub(super) fn quat_function(
        &mut self,
        function: QuatFunction,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let assigned = assign_quat(function, arguments, span);
        let Some(assigned) = self.without_mistake(assigned, arguments) else {
            return Found::Neither;
        };
        let values = assigned.into_iter().flatten();
        let values: Vec<_> = values.map(|it| self.value(it.value.id)).collect();
        let Some(values) = values.into_iter().collect::<Option<Vec<_>>>() else {
            return Found::Neither;
        };
        for (value, (_, needed)) in values.iter().zip(function.parameters()) {
            self.convert(*value, *needed);
        }
        let kind = ExpressionKind::QuatFunction(function, values);
        self.add(kind, Some(Type::Quat), span)
    }

    /// A call such as `text.Left(3)`, or `String.CharUpper(97)` without a text.
    pub(super) fn text_function(
        &mut self,
        function: TextFunction,
        text: Option<ExpressionId>,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        if function.has_format() {
            return self.format(function, text, arguments, span);
        }
        let assigned = assign_text(function, arguments, span);
        let Some(assigned) = self.without_mistake(assigned, arguments) else {
            return Found::Neither;
        };
        let parameters = function.parameters();
        let count = given(&assigned);
        let left_out = assigned.iter().take(count).filter(|it| it.is_none());
        let start = self.left_out.len().saturating_sub(left_out.count());
        let mut left_out = self.left_out.split_off(start).into_iter();
        let mut values: Vec<_> = text.map(Some).into_iter().collect();
        for (index, (argument, parameter)) in assigned.iter().zip(parameters).enumerate() {
            values.push(match argument {
                Some(it) => self.value(it.value.id),
                None if index < count => left_out.next().flatten(),
                None => self.text_default(parameter, span),
            });
        }
        let Some(values) = values.into_iter().collect::<Option<Vec<_>>>() else {
            return Found::Neither;
        };
        for (value, (_, needed, _)) in values
            .iter()
            .skip(usize::from(text.is_some()))
            .zip(parameters)
        {
            self.convert(*value, *needed);
        }
        if let Some(text) = text {
            if !function.changes() {
                self.read_late(text);
            } else if !self.can_be_changed(text, function, span) {
                return Found::Neither;
            }
        }
        let kind = ExpressionKind::TextFunction(function, values);
        self.add(kind, function.results().first().copied(), span)
    }

    /// Makes a text the place where a function can change it, or reports that it has
    /// none.
    pub(super) fn can_be_changed(
        &mut self,
        text: ExpressionId,
        function: TextFunction,
        span: Span,
    ) -> bool {
        let is_place = self.becomes_place(text);
        if !is_place {
            let name = quoted(function.name());
            let message = format!("{name} changes a text, so it needs a variable or field");
            self.errors.report(span, message);
        }
        is_place
    }

    /// Adds the default value of a parameter of such a function.
    fn text_default(
        &mut self,
        (_, needed, value): &TextParameter,
        span: Span,
    ) -> Option<ExpressionId> {
        let value = match needed {
            Type::String => ExpressionKind::Text(TextId::EMPTY),
            _ => Constant::Int(value.unwrap_or(0)).converted(*needed),
        };
        self.added(value, *needed, span)
    }

    /// Reports a mistake in the arguments of a call.
    fn without_mistake<T>(
        &mut self,
        assigned: Result<T, (Span, String)>,
        arguments: &[Argument<'_>],
    ) -> Option<T> {
        assigned
            .map_err(|(span, message)| {
                self.errors.report(span, message);
                // Their own mistakes are reported too.
                for argument in arguments {
                    self.value(argument.value.id);
                }
            })
            .ok()
    }

    /// Counts the numbers of default values, and tells whether a call may add them.
    fn may_add(&mut self, count: usize, span: Span) -> bool {
        let before = self.shared.added;
        self.shared.added += count;
        if before <= MAX_ADDED && self.shared.added > MAX_ADDED {
            let message = format!(
                "calls add default values with more than {MAX_ADDED} numbers in all scripts together"
            );
            self.errors.report(span, message);
        }
        count == 0 || self.shared.added <= MAX_ADDED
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

/// The argument for each parameter, or a mistake. One is missing if the parameter
/// has a default value.
type Assigned<'call, 'text> = Result<Vec<Option<&'call Argument<'text>>>, (Span, String)>;

fn assign_to<'call, 'text>(
    function: &Function<'_>,
    arguments: &'call [Argument<'text>],
    span: Span,
) -> Assigned<'call, 'text> {
    let name = function.name.text;
    let least = function.required();
    let most = if function.signature.has_format {
        usize::MAX
    } else {
        function.parameters.len()
    };
    let parameters = &function.parameters;
    assign(
        name,
        (parameters, |it| it.text),
        least..=most,
        arguments,
        span,
    )
}

fn assign_quat<'call, 'text>(
    function: QuatFunction,
    arguments: &'call [Argument<'text>],
    span: Span,
) -> Assigned<'call, 'text> {
    let (name, parameters) = (function.name(), function.parameters());
    let least = parameters.len();
    let count = least..=parameters.len();
    assign(name, (parameters, |it| it.0), count, arguments, span)
}

fn assign_text<'call, 'text>(
    function: TextFunction,
    arguments: &'call [Argument<'text>],
    span: Span,
) -> Assigned<'call, 'text> {
    let (name, parameters) = (function.name(), function.parameters());
    let least = parameters.iter().filter(|it| it.2.is_none()).count();
    let count = least..=parameters.len();
    assign(name, (parameters, |it| it.0), count, arguments, span)
}

/// Finds the argument for each parameter, of which the first ones need one. If there
/// can be more arguments than parameters, they stand behind those. The function tells
/// the name of a parameter.
fn assign<'call, 'text, 'name, T>(
    name: &str,
    (parameters, name_of): (&'name [T], fn(&'name T) -> &'name str),
    expected: RangeInclusive<usize>,
    arguments: &'call [Argument<'text>],
    span: Span,
) -> Assigned<'call, 'text> {
    let (count, least) = (arguments.len(), *expected.start());
    let has_names = arguments.iter().any(|it| it.name.is_some());
    // With names, what is missing can be told more exactly.
    let fewest = if has_names { 0 } else { least };
    if !(fewest..=*expected.end()).contains(&count) {
        return Err((span, wrong_count(name, expected, count)));
    }
    let can_be_more = *expected.end() > parameters.len();
    let mut assigned: Vec<_> = repeat_n(None, parameters.len()).collect();
    let mut next = 0;
    for argument in arguments {
        if can_be_more && next >= parameters.len() {
            if let Some(named) = argument.name {
                let message = "the values of a format have no names".to_owned();
                return Err((named.span, message));
            }
            assigned.push(Some(argument));
            continue;
        }
        if let Some(named) = argument.name {
            let is_meant = |it: &'name T| name_of(it).eq_ignore_ascii_case(named.text);
            // Two parameters may have the same name.
            if !parameters.get(next).is_some_and(is_meant) {
                next = parameters.iter().position(is_meant).ok_or_else(|| {
                    let (function, parameter) = (quoted(name), quoted(named.text));
                    let message = format!("{function} has no parameter {parameter}");
                    (named.span, message)
                })?;
            }
        }
        // QUIRK(the-last-value-for-a-parameter-counts): seen in UZDoom 5.0.4.
        let Some(place) = assigned.get_mut(next) else {
            let last = parameters.last().map_or("", name_of);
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
            let (function, parameter) = (quoted(name), quoted(name_of(parameter)));
            let message = format!("{function} needs a value for {parameter}");
            Err((span, message))
        }
        None => Ok(assigned),
    }
}
