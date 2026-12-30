//! The third stage: whether the types fit.

pub(crate) mod tree;

use crate::error::{Errors, quoted};
use crate::parse::tree as parsed;
use crate::resolve::{self, Meaning, Resolved};
use crate::source::Span;
use crate::types::{FunctionId, Signature, Type};
use tree::{Body, Expression, ExpressionId, ExpressionKind, Statement};

/// Checks all functions. The result has one entry for each, which is missing
/// if the host implements the function. It may be used only if no error was
/// reported.
pub(crate) fn check(program: &Resolved<'_>, errors: &mut Errors) -> Vec<Option<Body>> {
    let functions = program.functions.iter();
    functions
        .map(|function| {
            let body = function.body.as_ref()?;
            let checker = Checker {
                program,
                signature: &function.signature,
                body,
                found: Vec::with_capacity(body.tree.expressions.len()),
                checked: Body::default(),
                errors,
            };
            Some(checker.body())
        })
        .collect()
}

/// What became of an expression of the syntax tree.
#[derive(Clone, Copy)]
enum Found {
    Value(ExpressionId),
    /// A call of a `void` function.
    Nothing(ExpressionId),
    /// A name that is only part of a call, or something reported already.
    Neither,
}

struct Checker<'all, 'text> {
    program: &'all Resolved<'text>,
    signature: &'all Signature,
    body: &'all resolve::Body<'text>,
    /// One entry for each expression of the syntax tree looked at so far.
    found: Vec<Found>,
    checked: Body,
    errors: &'all mut Errors,
}

impl Checker<'_, '_> {
    fn body(mut self) -> Body {
        let body = self.body;
        for (expression, meaning) in body.tree.expressions.iter().zip(&body.meanings) {
            let found = self.expression(expression, *meaning);
            self.found.push(found);
        }
        for statement in &body.tree.statements {
            self.statement(statement);
        }
        if self.signature.result.is_some() {
            self.ending(&body.tree);
        }
        self.checked.end = body.tree.end;
        self.checked
    }

    /// Whether a function that gives a value ends with `return`.
    fn ending(&mut self, tree: &parsed::Body<'_>) {
        let is_return = |it: &parsed::Statement| matches!(it, parsed::Statement::Return(..));
        let after = tree.statements.iter().rev().take_while(|it| !is_return(it));
        // QUIRK: only the last statement counts, so `return 1; F();` is an
        // error although its end is never reached. Seen in UZDoom 5.0.4.
        let (span, message) = match after.last() {
            Some(&parsed::Statement::Evaluate(first)) if tree.statements.iter().any(is_return) => {
                let first = tree.expressions.get(first.0).map(|it| it.span);
                let message = "this never runs; `return` has to be the last statement here";
                (first.unwrap_or(tree.end), message)
            }
            None if !tree.statements.is_empty() => return,
            _ => (
                tree.end,
                "the function has to end with `return` and a value",
            ),
        };
        self.errors.report(span, message);
    }

    fn statement(&mut self, statement: &parsed::Statement) {
        let checked = match *statement {
            parsed::Statement::Return(span, value) => {
                let value = match (value, self.signature.result) {
                    (Some(value), Some(_)) => self.value(value),
                    (None, None) => None,
                    (Some(value), None) => {
                        let message = "a `void` function cannot return a value";
                        self.errors.report(self.span(value), message);
                        None
                    }
                    (None, Some(_)) => {
                        self.errors.report(span, "`return` needs a value here");
                        None
                    }
                };
                Statement::Return(span, value)
            }
            parsed::Statement::Evaluate(id) => match self.found(id) {
                Found::Value(id) | Found::Nothing(id) => Statement::Evaluate(id),
                Found::Neither => return,
            },
        };
        self.checked.statements.push(checked);
    }

    fn expression(&mut self, expression: &parsed::Expression<'_>, meaning: Meaning) -> Found {
        let span = expression.span;
        match (&expression.kind, meaning) {
            // A number with `u` counts as an `int` too, as long as there is no
            // `uint`. Sums of both have the same bits.
            (parsed::ExpressionKind::Integer { value, .. }, _) => {
                self.add(ExpressionKind::Integer(*value), Some(Type::Int), span)
            }
            (_, Meaning::Parameter(index)) => {
                let result = self.signature.parameters.get(index).copied();
                self.add(ExpressionKind::Parameter(index), result, span)
            }
            (parsed::ExpressionKind::Call(called, arguments), _) => {
                match self.body.meanings.get(called.0) {
                    Some(&Meaning::Function(function)) => self.call(function, arguments, span),
                    _ => Found::Neither,
                }
            }
            (parsed::ExpressionKind::Binary(operator, left, right), _) => {
                match (self.value(*left), self.value(*right)) {
                    (Some(left), Some(right)) => {
                        let kind = ExpressionKind::Binary(*operator, left, right);
                        self.add(kind, Some(Type::Int), span)
                    }
                    _ => Found::Neither,
                }
            }
            (parsed::ExpressionKind::Name(_) | parsed::ExpressionKind::Member(..), _) => {
                Found::Neither
            }
        }
    }

    fn call(&mut self, id: FunctionId, arguments: &[parsed::ExpressionId], span: Span) -> Found {
        let Some(function) = self.program.functions.get(id.index()) else {
            return Found::Neither;
        };
        let expected = function.signature.parameters.len();
        if arguments.len() != expected {
            let name = quoted(function.name.text);
            let plural = if expected == 1 { "" } else { "s" };
            let found = arguments.len();
            let message = format!("{name} takes {expected} argument{plural}, found {found}");
            self.errors.report(span, message);
        }
        // All of them, so that each mistake is reported.
        let values: Vec<_> = arguments.iter().map(|it| self.value(*it)).collect();
        let Some(values) = values.into_iter().collect() else {
            return Found::Neither;
        };
        let result = function.signature.result;
        self.add(ExpressionKind::Call(id, values), result, span)
    }

    fn add(&mut self, kind: ExpressionKind, result: Option<Type>, span: Span) -> Found {
        let id = ExpressionId(self.checked.expressions.len());
        self.checked
            .expressions
            .push(Expression { kind, result, span });
        if result.is_some() {
            Found::Value(id)
        } else {
            Found::Nothing(id)
        }
    }

    /// An expression whose value is needed.
    fn value(&mut self, id: parsed::ExpressionId) -> Option<ExpressionId> {
        match self.found(id) {
            Found::Value(id) => Some(id),
            Found::Nothing(_) => {
                let message = "a call of a `void` function has no value";
                self.errors.report(self.span(id), message);
                None
            }
            Found::Neither => None,
        }
    }

    fn span(&self, id: parsed::ExpressionId) -> Span {
        let expression = self.body.tree.expressions.get(id.0);
        expression.map(|it| it.span).unwrap_or_default()
    }

    fn found(&self, id: parsed::ExpressionId) -> Found {
        self.found.get(id.0).copied().unwrap_or(Found::Neither)
    }
}

#[cfg(test)]
mod tests;
