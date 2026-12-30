//! The third stage: whether the types fit.

pub(crate) mod tree;

use crate::error::{Errors, quoted};
use crate::parse::tree as parsed;
use crate::resolve::{self, Meaning, Resolved};
use crate::source::Span;
use crate::types::{FunctionId, Signature, Type};
use parsed::{Block, TypeName};
use tree::{Body, Expression, ExpressionId, ExpressionKind, Root, Statement};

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
                locals: function
                    .signature
                    .parameters
                    .iter()
                    .copied()
                    .map(Some)
                    .collect(),
                found: vec![Found::Neither; body.tree.expressions.len()],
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
    /// The types of the variables so far. One is missing after an error.
    locals: Vec<Option<Type>>,
    /// One entry for each expression of the syntax tree.
    found: Vec<Found>,
    checked: Body,
    errors: &'all mut Errors,
}

impl Checker<'_, '_> {
    fn body(mut self) -> Body {
        let body = self.body;
        let block = &body.tree.block;
        self.checked.statements = self.block(block);
        if self.signature.result.is_some() && !block.statements.last().is_some_and(returns) {
            self.no_return(block);
        }
        self.checked.end = block.end;
        self.checked
    }

    /// Reports that a function which gives a value does not end with `return`.
    fn no_return(&mut self, block: &Block<'_>) {
        if let Some(parsed::Statement::Block(last)) = block.statements.last()
            && last.statements.iter().any(returns)
        {
            return self.no_return(last);
        }
        let last_return = block.statements.iter().rposition(returns);
        let next = last_return.and_then(|index| block.statements.get(index + 1));
        let (span, message) = match next {
            Some(next) => {
                let message = "this never runs; `return` has to be the last statement here";
                (self.start_of(next), message)
            }
            None => (
                block.end,
                "the function has to end with `return` and a value",
            ),
        };
        self.errors.report(span, message);
    }

    /// The place of a statement, or of its first part.
    fn start_of(&self, statement: &parsed::Statement<'_>) -> Span {
        match statement {
            parsed::Statement::Block(block) => block.start,
            parsed::Statement::Locals(locals) => {
                locals.first().map(|it| it.name.span).unwrap_or_default()
            }
            parsed::Statement::If { arms, .. } => {
                let condition = arms.first().map(|arm| self.span(arm.condition.id));
                condition.unwrap_or_default()
            }
            parsed::Statement::Return(span, _) => *span,
            parsed::Statement::Evaluate(value) => self.span(value.id),
        }
    }

    fn block(&mut self, block: &Block<'_>) -> Vec<Statement> {
        let mut checked = Vec::new();
        for statement in &block.statements {
            if let parsed::Statement::Locals(locals) = statement {
                checked.extend(locals.iter().filter_map(|it| self.local(it)));
            } else {
                checked.extend(self.statement(statement));
            }
        }
        checked
    }

    /// Checks a new variable. What is missing has been reported.
    fn local(&mut self, local: &parsed::Local<'_>) -> Option<Statement> {
        let span = local.name.span;
        let value = local.value.map(|root| {
            let first = self.expressions(root);
            let id = self.value(root.id)?;
            Some(Root { id, first })
        });
        let declared = match (local.type_name, value) {
            (Some(TypeName::Int), _) => Some(Type::Int),
            (Some(TypeName::Void), _) => {
                self.errors.report(span, "a variable cannot be `void`");
                None
            }
            (None, Some(value)) => value.and_then(|it| self.type_of(it.id)),
            (None, None) => {
                let message = "`let` needs a value, which tells the type of the variable";
                self.errors.report(span, message);
                None
            }
        };
        self.locals.push(declared);
        declared?;
        match value {
            None => Some(Statement::Local(span, None)),
            Some(value) => Some(Statement::Local(span, Some(value?))),
        }
    }

    /// Checks a statement. What is missing has been reported.
    fn statement(&mut self, statement: &parsed::Statement<'_>) -> Option<Statement> {
        match *statement {
            parsed::Statement::Block(ref block) => Some(Statement::Block(self.block(block))),
            // `if` has been refused already.
            parsed::Statement::Locals(_) | parsed::Statement::If { .. } => None,
            parsed::Statement::Evaluate(root) => {
                let first = self.expressions(root);
                match self.found(root.id) {
                    Found::Value(id) | Found::Nothing(id) => {
                        Some(Statement::Evaluate(Root { id, first }))
                    }
                    Found::Neither => None,
                }
            }
            parsed::Statement::Return(span, value) => {
                let first = value.map(|root| self.expressions(root));
                let value = match (value, self.signature.result) {
                    (Some(root), Some(_)) => Some(self.value(root.id)?),
                    (None, None) => None,
                    (Some(root), None) => {
                        let message = "a `void` function cannot return a value";
                        self.errors.report(self.span(root.id), message);
                        None
                    }
                    (None, Some(_)) => {
                        self.errors.report(span, "`return` needs a value here");
                        None
                    }
                };
                let root = value.zip(first).map(|(id, first)| Root { id, first });
                Some(Statement::Return(span, root))
            }
        }
    }

    /// Checks an expression with all its parts. Gives the place that the first
    /// of them has among the checked ones.
    fn expressions(&mut self, root: parsed::Root) -> ExpressionId {
        let first = ExpressionId(self.checked.expressions.len());
        let body = self.body;
        for id in root.parts() {
            let expression = body.tree.expressions.get(id.0);
            if let Some((expression, meaning)) = expression.zip(body.meanings.get(id.0)) {
                let found = self.expression(expression, *meaning);
                if let Some(place) = self.found.get_mut(id.0) {
                    *place = found;
                }
            }
        }
        first
    }

    fn expression(&mut self, expression: &parsed::Expression<'_>, meaning: Meaning) -> Found {
        let span = expression.span;
        match (&expression.kind, meaning) {
            // A number with `u` counts as an `int` too, as long as there is no
            // `uint`. Sums of both have the same bits.
            (parsed::ExpressionKind::Integer { value, .. }, _) => {
                self.add(ExpressionKind::Integer(*value), Some(Type::Int), span)
            }
            (_, Meaning::Local(index)) => match self.locals.get(index) {
                Some(&Some(result)) => self.add(ExpressionKind::Local(index), Some(result), span),
                _ => Found::Neither,
            },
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
            (parsed::ExpressionKind::Assign(target, value), _) => {
                self.assign(*target, *value, span)
            }
            // The rest is a part of a call, or has been refused already.
            _ => Found::Neither,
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

    fn assign(
        &mut self,
        target: parsed::ExpressionId,
        value: parsed::ExpressionId,
        span: Span,
    ) -> Found {
        let value = self.value(value);
        let Some(&Meaning::Local(local)) = self.body.meanings.get(target.0) else {
            if !matches!(self.found(target), Found::Neither) {
                let message = "only a variable can be set to a value";
                self.errors.report(self.span(target), message);
            }
            return Found::Neither;
        };
        match (self.locals.get(local), value) {
            (Some(&Some(result)), Some(value)) => {
                self.add(ExpressionKind::Assign(local, value), Some(result), span)
            }
            _ => Found::Neither,
        }
    }

    fn type_of(&self, id: ExpressionId) -> Option<Type> {
        self.checked.expressions.get(id.0)?.result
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

/// Whether a statement counts as one that always returns.
// QUIRK: only the last statement of a block counts, so `return 1; F();` does
// not, although its end is never reached. Seen in UZDoom 5.0.4.
fn returns(statement: &parsed::Statement<'_>) -> bool {
    match statement {
        parsed::Statement::Block(block) => block.statements.last().is_some_and(returns),
        parsed::Statement::If { arms, otherwise } => {
            let returns = |block: &Block<'_>| block.statements.last().is_some_and(returns);
            arms.iter().all(|arm| returns(&arm.then)) && otherwise.as_ref().is_some_and(returns)
        }
        parsed::Statement::Return(..) => true,
        parsed::Statement::Locals(_) | parsed::Statement::Evaluate(_) => false,
    }
}

#[cfg(test)]
mod tests;
