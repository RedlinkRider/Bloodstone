//! The third stage: whether the types fit.

mod arguments;
mod array;
mod constant;
mod format;
mod maths;
mod name;
mod named;
mod object;
mod text;
pub(crate) mod tree;
mod vector;

use std::collections::BTreeMap;
use std::ops::RangeInclusive;
use std::sync::Arc;

use crate::array::ArrayFunction;
use crate::error::{Errors, quoted};
use crate::names::Names;
use crate::parse::tree as parsed;
use crate::quaternion::QuatFunction;
use crate::resolve::{self, ConstantId, Meaning, Resolved};
use crate::source::Span;
use crate::text::TextFunction;
use crate::types::{ClassId, Field, FunctionId, Parameter, Signature, Type};
use array::NO_WHOLE_ARRAY;
use constant::Constant;
use name::NO_NAME;
use named::{DefaultValue, constants, defaults};
use parsed::{Argument, BinaryOperator, Step, UnaryOperator};
use text::{NO_TEXT, Pool};
use tree::{
    Block, Body, Expression, ExpressionId, ExpressionKind, Loop, Place, Root, Statement, Switch,
    Target, VectorMethod,
};

/// What the check stage gives. It may be used only if no error was reported.
pub(crate) struct Checked {
    /// One for each function, which is missing if the host implements it.
    pub(crate) bodies: Vec<Option<Body>>,
    /// The constant texts, each at the place that its [`TextId`] names.
    ///
    /// [`TextId`]: crate::types::TextId
    pub(crate) texts: Arc<Vec<Arc<[u8]>>>,
    /// The names that the program knows.
    pub(crate) names: Arc<Names>,
}

/// Checks all functions.
pub(crate) fn check(program: &Resolved<'_>, errors: &mut Errors) -> Checked {
    let mut shared = Shared::default();
    // First, so that they are spelled as they were declared.
    for class in program.index.classes() {
        shared.names.add(&*program.index.class_name(class));
    }
    let constants = constants(program, &mut shared, errors);
    let defaults = defaults(program, &constants, &mut shared, errors);
    let functions = program.functions.iter();
    let bodies = functions.map(|function| {
        let body = function.body.as_ref()?;
        let checker = Checker {
            defaults: &defaults,
            class: Some(function.class),
            is_method: function.is_method,
            ..Checker::new(program, &constants, body, &mut shared, errors)
        };
        Some(checker.body(&function.signature))
    });
    Checked {
        bodies: bodies.collect(),
        texts: shared.texts.into_texts(),
        names: Arc::new(shared.names),
    }
}

/// What all functions of a program have in common while they are checked.
#[derive(Default)]
struct Shared {
    texts: Pool,
    names: Names,
    /// How many numbers the default values have that the calls of all scripts have
    /// added.
    added: usize,
}

/// What became of an expression of the syntax tree.
#[derive(Clone, Copy)]
enum Found {
    Value(ExpressionId),
    /// A call of a `void` function.
    Nothing(ExpressionId),
    Function(Called),
    /// A method of vectors that a call names, and what stands before it.
    VectorMethod(VectorMethod, ExpressionId),
    /// A function of a text that a call names, and the text, if it needs one.
    TextFunction(TextFunction, Option<ExpressionId>),
    /// A function of an array that a call names, and the array.
    ArrayFunction(ArrayFunction, ExpressionId),
    /// A function of the type `Quat` that a call names.
    QuatFunction(QuatFunction),
    /// A name that is only part of a call, or something reported already.
    Neither,
}

/// The function that a call names.
#[derive(Clone, Copy)]
struct Called {
    function: FunctionId,
    /// The object that it belongs to.
    object: Option<ExpressionId>,
    /// Whether the class of the object decides which function runs.
    is_virtual: bool,
}

/// What a `break` can leave.
#[derive(Clone, Copy)]
struct Open {
    is_loop: bool,
    /// Whether a `break` or `continue` means it.
    has_jump: bool,
}

struct Checker<'all, 'text> {
    program: &'all Resolved<'text>,
    /// The values of the constants. One is missing after an error.
    constants: &'all [Option<Constant>],
    /// The default values of each function. One is missing after an error, and
    /// all are while they are worked out.
    defaults: &'all [Vec<Option<DefaultValue>>],
    /// The types that `return` needs.
    results: &'all [Type],
    body: &'all resolve::Body<'text>,
    /// The types of the variables so far. One is missing after an error.
    locals: Vec<Option<Type>>,
    /// The first of them.
    parameters: &'all [Parameter],
    /// The class that the script is in. It is missing outside of all.
    class: Option<ClassId>,
    /// Whether the first of them is `self`.
    is_method: bool,
    /// What became of the parts of the expression that is checked now.
    found: Vec<Found>,
    /// The first of those parts.
    first: parsed::ExpressionId,
    /// The default values added so far for calls that are not checked yet.
    left_out: Vec<Option<ExpressionId>>,
    /// The open loops and `switch` statements, the innermost last.
    open: Vec<Open>,
    checked: Body,
    shared: &'all mut Shared,
    errors: &'all mut Errors,
}

impl<'all, 'text> Checker<'all, 'text> {
    fn new(
        program: &'all Resolved<'text>,
        constants: &'all [Option<Constant>],
        body: &'all resolve::Body<'text>,
        shared: &'all mut Shared,
        errors: &'all mut Errors,
    ) -> Self {
        Self {
            program,
            constants,
            defaults: &[],
            results: &[],
            body,
            locals: Vec::new(),
            parameters: &[],
            class: None,
            is_method: false,
            found: Vec::new(),
            first: parsed::ExpressionId(0),
            left_out: Vec::new(),
            open: Vec::new(),
            checked: Body::default(),
            shared,
            errors,
        }
    }

    fn body(mut self, signature: &'all Signature) -> Body {
        let body = self.body;
        self.results = &signature.results;
        self.parameters = &signature.parameters;
        self.locals = signature
            .parameters
            .iter()
            .map(|it| Some(it.needed))
            .collect();
        self.checked.block = self.block(&body.tree.block);
        if !self.results.is_empty() && !self.checked.block.returns() {
            let (span, message) = self.no_return(&self.checked.block);
            self.errors.report(span, message);
        }
        self.checked
    }

    /// Why a function that gives a value does not end with `return`.
    fn no_return(&self, block: &Block) -> (Span, &'static str) {
        if let Some(Statement::Block(last)) = block.statements.last()
            && last.statements.iter().any(Statement::returns)
        {
            return self.no_return(last);
        }
        let last_return = block.statements.iter().rposition(Statement::returns);
        match last_return.and_then(|index| block.statements.get(index + 1)) {
            Some(next) => {
                let message = "this never runs; `return` has to be the last statement here";
                (self.start_of(next), message)
            }
            None => (
                block.end,
                "the function has to end with `return` and a value",
            ),
        }
    }

    /// The place of a statement, or of its first part.
    fn start_of(&self, statement: &Statement) -> Span {
        let start = |root: &Root| self.checked.expressions.get(root.id.0).map(|it| it.span);
        match statement {
            Statement::Block(block) => block.start,
            Statement::Loop(it) => it.start,
            Statement::Switch(it) => it.start,
            Statement::Local(span, ..)
            | Statement::SetAll { span, .. }
            | Statement::Break(span)
            | Statement::Continue(span)
            | Statement::Return(span, _) => *span,
            Statement::Evaluate(value) => start(value).unwrap_or_default(),
            Statement::If { arms, .. } => {
                let condition = arms.first().and_then(|(condition, _)| start(condition));
                condition.unwrap_or_default()
            }
        }
    }

    fn block(&mut self, block: &parsed::Block<'_>) -> Block {
        let mut statements = Vec::new();
        for statement in &block.statements {
            self.add_statement(statement, &mut statements);
        }
        Block {
            statements,
            start: block.start,
            end: block.end,
        }
    }

    fn add_statement(
        &mut self,
        statement: &parsed::Statement<'_>,
        statements: &mut Vec<Statement>,
    ) {
        if let parsed::Statement::Locals(locals) = statement {
            statements.extend(locals.iter().filter_map(|it| self.local(it)));
        } else {
            statements.extend(self.statement(statement));
        }
    }

    /// Checks a new variable. What is missing has been reported.
    fn local(&mut self, local: &parsed::Local<'_>) -> Option<Statement> {
        let span = local.name.span;
        let value = local.value.map(|root| self.root(root));
        let index = self.locals.len();
        let declared = index.checked_sub(self.parameters.len());
        let declared = declared.and_then(|it| *self.body.types.get(it)?);
        let has_type = declared.is_some();
        let declared = match (declared, value) {
            (Some(declared), _) => Some(declared),
            // QUIRK(let-makes-an-int-of-a-bool): seen in UZDoom 5.0.4.
            (None, Some(value)) => match value.and_then(|it| self.type_of(it.id)) {
                Some(Type::Bool) => Some(Type::Int),
                Some(Type::Null) => {
                    let message = "`null` does not tell the type of the variable";
                    self.errors.report(span, message);
                    None
                }
                other => other,
            },
            (None, None) => {
                let message = "`let` needs a value, which tells the type of the variable";
                self.errors.report(span, message);
                None
            }
        };
        self.locals.push(declared);
        let declared = declared?;
        if has_type && let Type::Struct(id) = declared {
            if local.value.is_some() {
                let message = "a struct cannot be set as a whole, only its fields";
                self.errors.report(span, message);
            }
            // All of them are there from the start of the function.
            let size = self.program.index.field_count(id);
            self.checked.structs.push((index, size));
            self.add_arrays(index, self.program.index.arrays_within(id));
            return Some(nothing(span));
        }
        if let Type::Array(layout) = declared {
            if local.value.is_some() {
                self.errors.report(span, NO_WHOLE_ARRAY);
            }
            self.checked.structs.push((index, 1));
            self.add_arrays(index, [(0, layout)]);
            return Some(self.emptied(index, span));
        }
        let value = match value {
            None => None,
            Some(value) => Some(self.converted(value?, declared)),
        };
        Some(Statement::Local(span, index, declared, value))
    }

    /// What the declaration of an array does, which is there from the start of the
    /// function: in a loop, it has to be empty again.
    fn emptied(&mut self, local: usize, span: Span) -> Statement {
        let first = ExpressionId(self.checked.expressions.len());
        if self.open.iter().any(|it| it.is_loop)
            && let result = self.locals.get(local).copied().flatten()
            && let Found::Value(array) = self.add(ExpressionKind::Local(local, 0), result, span)
            && let clear = ExpressionKind::ArrayFunction(ArrayFunction::Clear, vec![array])
            && let Found::Nothing(id) = self.add(clear, None, span)
        {
            return Statement::Evaluate(Root { id, first });
        }
        nothing(span)
    }

    /// Checks a statement. What is missing has been reported.
    fn statement(&mut self, statement: &parsed::Statement<'_>) -> Option<Statement> {
        match *statement {
            parsed::Statement::Block(ref block) => Some(Statement::Block(self.block(block))),
            parsed::Statement::Locals(_) => None,
            parsed::Statement::SetAll {
                span,
                ref targets,
                value,
            } => self.set_all(span, targets, value),
            parsed::Statement::LetAll {
                span,
                ref names,
                value,
            } => self.let_all(span, names.len(), value),
            parsed::Statement::If {
                ref arms,
                ref otherwise,
            } => {
                let arms = arms.iter().filter_map(|arm| {
                    let condition = self.condition(arm.condition);
                    let then = self.block(&arm.then);
                    Some((condition?, then))
                });
                let arms = arms.collect();
                let otherwise = otherwise.as_ref().map(|it| self.block(it));
                Some(self.simplified(arms, otherwise))
            }
            parsed::Statement::Loop(ref it) => self.repeated(it),
            parsed::Statement::Switch {
                start,
                value,
                ref body,
            } => self.switch(start, value, body),
            parsed::Statement::Case(span, _) => {
                let message = "this has to stand directly between the brackets of a `switch`";
                self.errors.report(span, message);
                None
            }
            parsed::Statement::Break(span) => {
                match self.open.last_mut() {
                    Some(it) => it.has_jump = true,
                    None => {
                        let message = "`break` has to stand in a loop or `switch`";
                        self.errors.report(span, message);
                    }
                }
                Some(Statement::Break(span))
            }
            parsed::Statement::Continue(span) => {
                match self.open.iter_mut().rev().find(|it| it.is_loop) {
                    Some(it) => it.has_jump = true,
                    None => {
                        let message = "`continue` has to stand in a loop";
                        self.errors.report(span, message);
                    }
                }
                Some(Statement::Continue(span))
            }
            parsed::Statement::Evaluate(root) => self.evaluated(root).map(Statement::Evaluate),
            // Even a faulty value makes it a `return`.
            parsed::Statement::Return(span, ref values) => {
                Some(Statement::Return(span, self.returned(span, values)))
            }
        }
    }

    /// Checks the values of a `return`. What is missing has been reported.
    fn returned(&mut self, span: Span, values: &[parsed::Root]) -> Vec<Root> {
        let needed = self.results;
        if values.len() == needed.len() {
            let values = values.iter().zip(needed);
            let values = values.filter_map(|(value, needed)| {
                let value = self.root(*value)?;
                Some(self.converted(value, *needed))
            });
            return values.collect();
        }
        for value in values {
            self.expressions(*value);
        }
        match (needed.len(), values) {
            (0, [value, ..]) => {
                let message = "a `void` function cannot return a value";
                self.errors.report(self.span(value.id), message);
            }
            (1, []) => self.errors.report(span, "`return` needs a value here"),
            (count, _) => {
                let plural = if count == 1 { "" } else { "s" };
                let found = values.len();
                let message = format!("`return` needs {count} value{plural} here, found {found}");
                self.errors.report(span, message);
            }
        }
        Vec::new()
    }

    /// Checks `[a, b] = F();`.
    fn set_all(
        &mut self,
        span: Span,
        targets: &[parsed::Root],
        value: parsed::Root,
    ) -> Option<Statement> {
        let call = self.several(span, targets.len(), value);
        let targets = targets.iter().map(|root| {
            // Only what variable or field it is matters, as the result replaces
            // what `++a` leaves there.
            let first = self.expressions(*root);
            let (place, to) = self.new_target(root.id)?;
            let id = self.only_owner(place).unwrap_or(first);
            Some((place, Root { id, first }, to))
        });
        let targets: Vec<_> = targets.collect();
        let (call, results) = call?;
        let targets = targets.into_iter().zip(results).map(|(target, from)| {
            let (place, root, to) = target?;
            if !self.fits(*from, to) {
                self.mismatch(span, *from, to);
            }
            Some(Target {
                place,
                root,
                from: *from,
                to,
            })
        });
        Some(Statement::SetAll {
            span,
            call,
            targets: targets.collect::<Option<_>>()?,
            is_new: false,
        })
    }

    /// Checks `let [a, b] = F();` with that many names.
    // QUIRK(let-makes-an-int-of-a-bool): but not here. Seen in UZDoom 5.0.4.
    fn let_all(&mut self, span: Span, count: usize, value: parsed::Root) -> Option<Statement> {
        let call = self.several(span, count, value);
        let first = self.locals.len();
        let types = call.map_or(&[][..], |(_, results)| results);
        let types = types.iter().copied().map(Some);
        let types = types.chain(std::iter::repeat(None)).take(count);
        self.locals.extend(types);
        let (call, results) = call?;
        let targets = (first..).zip(results).take(count);
        let targets = targets.map(|(local, &from)| Target {
            place: Place::Local(local, 0),
            root: call,
            from,
            to: from,
        });
        Some(Statement::SetAll {
            span,
            call,
            targets: targets.collect(),
            is_new: true,
        })
    }

    /// Checks a call that sets as many variables. Gives also the types of its
    /// results, of which there are enough.
    fn several(
        &mut self,
        span: Span,
        count: usize,
        value: parsed::Root,
    ) -> Option<(Root, &'all [Type])> {
        let call = self.evaluated(value)?;
        let kind = self.checked.expressions.get(call.id.0).map(|it| &it.kind);
        let (name, results) = match kind {
            Some(ExpressionKind::Call(function, _) | ExpressionKind::CallVirtual(function, _)) => {
                let function = self.program.functions.get(function.index())?;
                (function.name.text, &function.signature.results[..])
            }
            Some(ExpressionKind::TextFunction(function, _)) => {
                (function.name(), function.results())
            }
            _ => {
                let message = "only a call of a function can set several variables";
                self.errors.report(self.span(value.id), message);
                return None;
            }
        };
        if results.len() < count {
            let (name, given) = (quoted(name), results.len());
            let plural = if given == 1 { "" } else { "s" };
            let message = format!("{name} gives {given} result{plural}, not {count}");
            self.errors.report(span, message);
            return None;
        }
        Some((call, results))
    }

    /// Checks an expression whose value is not used.
    fn evaluated(&mut self, root: parsed::Root) -> Option<Root> {
        let first = self.expressions(root);
        if let Found::Value(id) = self.found(root.id)
            && let Some(expression) = self.checked.expressions.get_mut(id.0)
            && matches!(expression.result, Some(Type::Struct(_)))
            && let ExpressionKind::Field(object, _) = expression.kind
        {
            // There is nothing to read, but its object may come from a call.
            (expression.kind, expression.result) = (ExpressionKind::Owner(object), None);
        }
        match self.found(root.id) {
            Found::Value(id) | Found::Nothing(id) => Some(Root { id, first }),
            Found::Function(..)
            | Found::VectorMethod(..)
            | Found::QuatFunction(_)
            | Found::TextFunction(..)
            | Found::ArrayFunction(..)
            | Found::Neither => None,
        }
    }

    /// Checks a `switch`. What is missing has been reported.
    fn switch(
        &mut self,
        start: Span,
        value: parsed::Root,
        body: &parsed::Block<'_>,
    ) -> Option<Statement> {
        // QUIRK(a-switch-compares-whole-numbers): seen in UZDoom 5.0.4.
        let value = self.root(value);
        let has_names = value.as_ref().is_some_and(|it| self.is_name(it.id));
        let value = value.map(|it| {
            if has_names {
                it
            } else {
                self.converted(it, Type::Int)
            }
        });
        let (mut cases, mut otherwise) = (BTreeMap::new(), None);
        let mut statements = Vec::new();
        self.open.push(Open {
            is_loop: false,
            has_jump: false,
        });
        for statement in &body.statements {
            // QUIRK(the-last-of-two-equal-cases-counts): also for `default`.
            // Seen in UZDoom 5.0.4.
            match statement {
                parsed::Statement::Case(_, Some(root)) => {
                    if let Some(value) = self.case(*root, has_names) {
                        cases.insert(value, statements.len());
                    }
                }
                parsed::Statement::Case(_, None) => otherwise = Some(statements.len()),
                _ => self.add_statement(statement, &mut statements),
            }
        }
        let has_break = self.open.pop().is_some_and(|it| it.has_jump);
        Some(Statement::Switch(Switch {
            start,
            value: value?,
            cases,
            otherwise,
            has_break,
            body: Block {
                statements,
                start: body.start,
                end: body.end,
            },
        }))
    }

    /// Checks a loop. What is missing has been reported.
    fn repeated(&mut self, it: &parsed::Loop<'_>) -> Option<Statement> {
        let condition = it.condition.map(|root| self.condition(root));
        let steps = it.steps.iter().filter_map(|step| self.evaluated(*step));
        let steps = steps.collect();
        self.open.push(Open {
            is_loop: true,
            has_jump: false,
        });
        let body = self.block(&it.body);
        let has_jump = self.open.pop().is_some_and(|it| it.has_jump);
        let condition = match condition {
            Some(condition) => Some((condition?, it.goes_on_if)),
            None => None,
        };
        let goes_on = match condition {
            Some((root, when)) => self.constant(root.id).map(|value| value.is_true() == when),
            None => Some(true),
        };
        if goes_on == Some(false) {
            if it.checks_first {
                return Some(Statement::Block(Block::default()));
            }
            // QUIRK(a-loop-with-one-round-is-no-loop): so
            // `do { return 1; } while (false)` counts as one that always
            // returns, but not with a `break`. Seen in UZDoom 5.0.4.
            if !has_jump {
                return Some(Statement::Block(body));
            }
        }
        Some(Statement::Loop(Loop {
            start: it.start,
            condition: condition.filter(|_| goes_on != Some(true)),
            checks_first: it.checks_first,
            steps,
            body,
        }))
    }

    /// Leaves out what a constant condition rules out.
    // QUIRK(constant-conditions-decide-while-loading): so `if (true) return 1;`
    // counts as a statement that always returns. Seen in UZDoom 5.0.4.
    fn simplified(&self, arms: Vec<(Root, Block)>, mut otherwise: Option<Block>) -> Statement {
        let mut left = Vec::new();
        for (condition, then) in arms {
            match self.constant(condition.id).map(Constant::is_true) {
                Some(false) => {}
                Some(true) => {
                    otherwise = Some(then);
                    break;
                }
                None => left.push((condition, then)),
            }
        }
        if left.is_empty() {
            Statement::Block(otherwise.unwrap_or_default())
        } else {
            Statement::If {
                arms: left,
                otherwise,
            }
        }
    }

    /// Checks an expression whose value is needed, with all its parts.
    fn root(&mut self, root: parsed::Root) -> Option<Root> {
        let first = self.expressions(root);
        let id = self.value(root.id)?;
        Some(Root { id, first })
    }

    /// Lets an expression give a value of the type that is needed.
    fn converted(&mut self, root: Root, needed: Type) -> Root {
        self.convert(root.id, needed);
        root
    }

    fn convert(&mut self, id: ExpressionId, needed: Type) {
        if !self.expect(id, needed) {
            return;
        }
        let constant = self.constant(id).map(|it| self.renamed(it, needed));
        let Some(expression) = self.checked.expressions.get_mut(id.0) else {
            return;
        };
        if let Some(constant) = constant {
            expression.kind = constant.converted(needed);
            expression.result = Some(needed);
            return;
        }
        let result = expression.result;
        if result == Some(needed) {
            return;
        }
        // These have the same bits, and a `bool` is 0 or 1.
        if needed.is_whole() && result != Some(Type::Double) {
            // QUIRK(a-division-follows-the-type-around-it): seen in UZDoom 5.0.4.
            if result != Some(Type::Bool)
                && matches!(
                    expression.kind,
                    ExpressionKind::Binary(..)
                        | ExpressionKind::Convert(_)
                        | ExpressionKind::Extreme(..)
                        | ExpressionKind::Clamp { .. }
                )
            {
                expression.result = Some(needed);
            }
        } else {
            expression.converted = Some(needed);
        }
    }

    /// Lets an expression be asked whether it is true. An `int` can be as it is.
    fn ask(&mut self, id: ExpressionId) {
        if self.is_double(id) || self.is_vector(id) {
            self.convert(id, Type::Bool);
        }
    }

    /// Checks an expression that is asked whether it is true.
    fn condition(&mut self, root: parsed::Root) -> Option<Root> {
        let root = self.root(root)?;
        self.ask(root.id);
        Some(root)
    }

    fn expression(&mut self, expression: &parsed::Expression<'_>, meaning: Meaning) -> Found {
        let span = expression.span;
        match (&expression.kind, meaning) {
            (parsed::ExpressionKind::Integer { value, unsigned }, _) => {
                let (kind, result) = if *unsigned {
                    let value = value.cast_unsigned();
                    (ExpressionKind::Unsigned(value), Type::Uint)
                } else {
                    (ExpressionKind::Integer(*value), Type::Int)
                };
                self.add(kind, Some(result), span)
            }
            (_, Meaning::Local(index)) => match self.locals.get(index) {
                Some(&Some(result)) if self.is_out(index) => {
                    let whole = Field::whole(result);
                    self.add(ExpressionKind::Part(index, whole), Some(result), span)
                }
                Some(&Some(result)) => {
                    self.add(ExpressionKind::Local(index, 0), Some(result), span)
                }
                _ => Found::Neither,
            },
            (kind, Meaning::Function(id)) => self.function(id, kind, span),
            (_, Meaning::QuatFunction(function)) => Found::QuatFunction(function),
            (_, Meaning::TextFunction(function)) => Found::TextFunction(function, None),
            (&parsed::ExpressionKind::Member(object, name), Meaning::Method) => {
                self.method(object, name)
            }
            (&parsed::ExpressionKind::Name(name), Meaning::Field(field)) => {
                let class = self.class;
                let refusal =
                    class.and_then(|it| self.program.index.field_refusal(it, name, class));
                if let Some(refusal) = refusal {
                    self.errors.report(span, refusal);
                    return Found::Neither;
                }
                let object = self.own_object(span);
                self.field(object, field, span)
            }
            (_, Meaning::Constant(constant)) => self.named_constant(constant, span),
            (&parsed::ExpressionKind::Member(object, name), Meaning::Member) => {
                self.member(object, name, span)
            }
            (_, Meaning::New(class)) => {
                self.add(ExpressionKind::New(class), Some(Type::Object(class)), span)
            }
            (&parsed::ExpressionKind::Index(array, index), _) => self.element(array, index, span),
            (&parsed::ExpressionKind::Is(object, _), Meaning::Is(class)) => {
                let object = self.value(object);
                let object = object.filter(|it| self.object(*it).is_some());
                let kind = object.map(|it| (ExpressionKind::Is(it, class), Type::Bool));
                self.add_found(kind, span)
            }
            (parsed::ExpressionKind::Vector(parts), _) => self.vector(parts, span),
            (parsed::ExpressionKind::Text(parts), Meaning::Value) => self.text(parts, span),
            (parsed::ExpressionKind::QuotedName(name), Meaning::Value) => self.name(name, span),
            (parsed::ExpressionKind::Null, _) => {
                self.add(ExpressionKind::Null, Some(Type::Null), span)
            }
            (parsed::ExpressionKind::Call(called, arguments), _) => {
                match (self.body.meanings.get(called.0), self.found(*called)) {
                    (_, Found::Function(called)) => self.call(called, arguments, span),
                    (_, Found::QuatFunction(function)) => {
                        self.quat_function(function, arguments, span)
                    }
                    (_, Found::TextFunction(function, text)) => {
                        self.text_function(function, text, arguments, span)
                    }
                    (_, Found::ArrayFunction(function, array)) => {
                        self.array_function(function, array, arguments, span)
                    }
                    (_, Found::VectorMethod(method, vector)) => {
                        self.vector_method(method, vector, arguments, span)
                    }
                    (Some(&Meaning::Cast(Type::Quat)), _) => self.quat(arguments, span),
                    (Some(&Meaning::Cast(needed)), _) => self.cast(needed, arguments, span),
                    (Some(&Meaning::BuiltIn(it)), _) => self.built_in(it, arguments, span),
                    _ => Found::Neither,
                }
            }
            (parsed::ExpressionKind::Double(value), _) => {
                self.add(ExpressionKind::Double(*value), Some(Type::Double), span)
            }
            (parsed::ExpressionKind::Truth(value), _) => {
                self.add(ExpressionKind::Truth(*value), Some(Type::Bool), span)
            }
            (parsed::ExpressionKind::Unary(operator, value), _) => {
                let kind = self.unary(*operator, *value, span);
                self.add_found(kind, span)
            }
            (parsed::ExpressionKind::Binary(operator, left, right), _) => {
                let parts = match operator {
                    BinaryOperator::Equal | BinaryOperator::NotEqual => {
                        self.both_compared(*left, *right)
                    }
                    _ => self.both(*left, *right),
                };
                let kind =
                    parts.and_then(|(left, right)| self.binary(*operator, left, right, span));
                self.add_found(kind, span)
            }
            (parsed::ExpressionKind::Logical(operator, left, right), _) => {
                match self.both(*left, *right) {
                    Some((left, right)) => {
                        self.ask(left);
                        self.ask(right);
                        let kind = ExpressionKind::Logical(*operator, left, right);
                        self.add(kind, Some(Type::Bool), span)
                    }
                    None => Found::Neither,
                }
            }
            (parsed::ExpressionKind::Conditional(condition, then, otherwise), _) => {
                let (condition, values) = (self.value(*condition), self.both(*then, *otherwise));
                let (Some(condition), Some((then, otherwise))) = (condition, values) else {
                    return Found::Neither;
                };
                self.ask(condition);
                let has_type = |it| {
                    self.is_object(it) || self.is_vector(it) || self.is_text(it) || self.is_name(it)
                };
                if has_type(then) || has_type(otherwise) {
                    let kind = ExpressionKind::Conditional(condition, then, otherwise);
                    let result = self.common(then, otherwise, span);
                    return self.add_found(result.map(|it| (kind, it)), span);
                }
                let is_double = self.meet(then, otherwise);
                let is_so = self.constant(condition).map(Constant::is_true);
                let result = match is_so {
                    _ if is_double => Type::Double,
                    // QUIRK(constant-conditions-decide-while-loading): the other
                    // value does not matter. Seen in UZDoom 5.0.4.
                    Some(true) => self.type_of(then).unwrap_or(Type::Int),
                    Some(false) => self.type_of(otherwise).unwrap_or(Type::Int),
                    None if self.are_truths(then, otherwise) => Type::Bool,
                    None if self.is_unsigned(then) && self.is_unsigned(otherwise) => Type::Uint,
                    // QUIRK(only-two-uint-make-a-uint): seen in UZDoom 5.0.4.
                    None => Type::Int,
                };
                let kind = ExpressionKind::Conditional(condition, then, otherwise);
                self.add(kind, Some(result), span)
            }
            (parsed::ExpressionKind::Assign(target, value), _) => {
                let kind = self.assign(*target, *value);
                self.add_found(kind, span)
            }
            (parsed::ExpressionKind::Change(operator, target, value), _) => {
                let kind = self.change(*operator, *target, *value, span);
                self.add_found(kind, span)
            }
            (parsed::ExpressionKind::Step(step, target), _) => {
                let kind = self.step(*step, *target, span);
                self.add_found(kind, span)
            }
            // The rest has been refused.
            (
                parsed::ExpressionKind::Name(_)
                | parsed::ExpressionKind::Member(..)
                | parsed::ExpressionKind::Text(_)
                | parsed::ExpressionKind::QuotedName(_)
                | parsed::ExpressionKind::Super
                | parsed::ExpressionKind::Is(..),
                _,
            ) => Found::Neither,
        }
    }

    fn named_constant(&mut self, id: ConstantId, span: Span) -> Found {
        match self.constants.get(id.0) {
            Some(Some(value)) => {
                let result = value.natural_type();
                self.add(value.converted(result), Some(result), span)
            }
            _ => Found::Neither,
        }
    }

    fn call(&mut self, called: Called, arguments: &[Argument<'_>], span: Span) -> Found {
        let id = called.function;
        let Some(function) = self.program.functions.get(id.index()) else {
            return Found::Neither;
        };
        // QUIRK(getclassname-cannot-be-replaced): so a function of a script with this
        // name never runs. Seen in UZDoom 5.0.4.
        if let Some(object) = called.object
            && self.type_of(object).is_some_and(Type::is_object)
            && function.name.text.eq_ignore_ascii_case("GetClassName")
        {
            let values = self.plain_arguments(function.name.text, 0..=0, arguments, span);
            let kind = values.map(|_| (ExpressionKind::ClassName(object), Type::Name));
            return self.add_found(kind, span);
        }
        let Some(mut values) = self.arguments(id, function, arguments, span) else {
            return Found::Neither;
        };
        if let Some(object) = called.object {
            values.insert(0, object);
        }
        let kind = if called.is_virtual {
            ExpressionKind::CallVirtual(id, values)
        } else {
            ExpressionKind::Call(id, values)
        };
        // QUIRK(of-several-results-a-value-is-the-first): seen in UZDoom 5.0.4.
        let result = function.signature.results.first().copied();
        self.add(kind, result, span)
    }

    /// Checks a type that is called like a function, such as `int(1.5)`.
    fn cast(&mut self, needed: Type, arguments: &[Argument<'_>], span: Span) -> Found {
        let name = match needed {
            Type::Object(class) => self.program.index.class_name(class),
            _ => needed.word().unwrap_or_default().into(),
        };
        let values = self.plain_arguments(&name, 1..=1, arguments, span);
        let Some([value]) = values.as_deref() else {
            return Found::Neither;
        };
        if let Type::Object(class) = needed {
            return self.cast_object(*value, class, span);
        }
        if !self.expect(*value, needed) {
            return Found::Neither;
        }
        let is_whole = |it: Type| it.is_whole();
        // QUIRK(a-constant-remembers-how-it-was-written): a fraction becomes an
        // `int`. Seen in UZDoom 5.0.4.
        let is_fraction = matches!(self.constant(*value), Some(Constant::Double(_)));
        let needed = if is_fraction && needed == Type::Uint {
            Type::Int
        } else {
            needed
        };
        if self.constant(*value).is_some()
            || needed.is_whole() && self.type_of(*value).is_some_and(is_whole)
        {
            self.convert(*value, needed);
        }
        if self.type_of(*value) == Some(needed) {
            return Found::Value(*value);
        }
        self.add(ExpressionKind::Convert(*value), Some(needed), span)
    }

    fn unary(
        &mut self,
        operator: UnaryOperator,
        value: parsed::ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let value = self.value(value)?;
        let result = match operator {
            UnaryOperator::LogicalNot => {
                self.ask(value);
                Type::Bool
            }
            UnaryOperator::Negate | UnaryOperator::Plus if self.is_vector(value) => {
                self.type_of(value)?
            }
            _ if self.is_vector(value) => {
                self.errors.report(span, NO_VECTOR);
                return None;
            }
            _ if self.is_object(value) => {
                self.errors.report(span, NO_NUMBER);
                return None;
            }
            _ if self.is_name(value) => {
                self.errors.report(span, NO_NAME);
                return None;
            }
            _ if self.is_text(value) => {
                self.errors.report(span, NO_TEXT);
                return None;
            }
            UnaryOperator::BitNot if self.is_double(value) => {
                self.errors.report(span, NO_BITS);
                return None;
            }
            _ if self.is_double(value) => Type::Double,
            // The number was not written with `u`, as in `-uint(5)`.
            UnaryOperator::Negate if matches!(self.constant(value), Some(Constant::Int(_))) => {
                Type::Int
            }
            _ if self.is_unsigned(value) => Type::Uint,
            _ => Type::Int,
        };
        Some((ExpressionKind::Unary(operator, value), result))
    }

    fn binary(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        if operator == BinaryOperator::Join {
            return self.joined(left, right, span);
        }
        let needs_vector = matches!(operator, BinaryOperator::Dot | BinaryOperator::Cross);
        if needs_vector || self.is_vector(left) || self.is_vector(right) {
            return self.calculated_vector(operator, left, right, span);
        }
        if self.is_name(left) || self.is_name(right) {
            return self.compared_names(operator, left, right, span);
        }
        if self.is_text(left) || self.is_text(right) {
            return self.with_text(operator, left, right, span);
        }
        if self.is_object(left) || self.is_object(right) {
            return self.compared(operator, left, right, span);
        }
        let are_truths = self.are_truths(left, right);
        let is_double = self.is_double(left) || self.is_double(right);
        let divides = matches!(operator, BinaryOperator::Divide | BinaryOperator::Remainder);
        let is_0 = |it: Option<Constant>| it.is_some_and(|it| !it.is_true());
        let problem = if is_double && needs_bits(operator) {
            NO_BITS
        } else if operator == BinaryOperator::Like && !is_double {
            "`~==` needs a `double`; whole numbers have `==`"
        } else if divides && self.constant(left).is_some() && is_0(self.constant(right)) {
            "a number is divided by 0"
        } else {
            // QUIRK(powers-are-fractional-numbers): seen in UZDoom 5.0.4.
            if operator == BinaryOperator::Power {
                self.convert(left, Type::Double);
                self.convert(right, Type::Double);
            }
            self.meet(left, right);
            let whole = self.whole(operator, left, right);
            let are_known = [left, right].iter().all(|it| self.constant(*it).is_some());
            let result = match operator {
                BinaryOperator::Power => Type::Double,
                // QUIRK(a-constant-cannot-be-a-bool): so this is an `int`. Seen
                // in UZDoom 5.0.4.
                BinaryOperator::Equal
                | BinaryOperator::NotEqual
                | BinaryOperator::Like
                | BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual
                    if are_known =>
                {
                    Type::Int
                }
                BinaryOperator::Equal
                | BinaryOperator::NotEqual
                | BinaryOperator::Like
                | BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual => Type::Bool,
                BinaryOperator::BitAnd | BinaryOperator::BitOr | BinaryOperator::BitXor
                    if are_truths && !are_known =>
                {
                    Type::Bool
                }
                BinaryOperator::Order if is_double => Type::Int,
                _ if is_double => Type::Double,
                // QUIRK(the-order-of-two-uint-is-a-uint): seen in UZDoom 5.0.4.
                _ => whole,
            };
            return Some((ExpressionKind::Binary(operator, left, right), result));
        };
        self.errors.report(span, problem);
        None
    }

    /// Makes both values a `double` if one of them is, and tells whether.
    fn meet(&mut self, left: ExpressionId, right: ExpressionId) -> bool {
        let is_double = self.is_double(left) || self.is_double(right);
        if is_double {
            self.convert(left, Type::Double);
            self.convert(right, Type::Double);
        }
        is_double
    }

    /// The type of a calculation without any `double`. If it is `uint`, both
    /// values become one.
    // QUIRK(an-int-becomes-a-uint-beside-one): so -1 is greater than any other
    // number there. Seen in UZDoom 5.0.4.
    fn whole(&mut self, operator: BinaryOperator, left: ExpressionId, right: ExpressionId) -> Type {
        let parts = [left, right];
        // QUIRK(constants-calculate-with-a-sign): seen in UZDoom 5.0.4.
        if parts.iter().all(|it| self.constant(*it).is_some()) {
            return Type::Int;
        }
        let is_shift = matches!(
            operator,
            BinaryOperator::ShiftLeft
                | BinaryOperator::ShiftRight
                | BinaryOperator::ShiftRightUnsigned
        );
        if is_shift {
            let is_unsigned = self.is_unsigned(left);
            return if is_unsigned { Type::Uint } else { Type::Int };
        }
        let types = parts.map(|it| self.type_of(it));
        // QUIRK(only-two-uint-make-a-uint): a `bool` makes it an `int`. Seen in
        // UZDoom 5.0.4.
        if !types.contains(&Some(Type::Uint)) || !types.iter().flatten().all(|it| it.is_whole()) {
            return Type::Int;
        }
        self.convert(left, Type::Uint);
        self.convert(right, Type::Uint);
        Type::Uint
    }

    fn is_unsigned(&self, id: ExpressionId) -> bool {
        self.type_of(id) == Some(Type::Uint)
    }

    fn is_double(&self, id: ExpressionId) -> bool {
        self.type_of(id) == Some(Type::Double)
    }

    /// Whether it is an object or struct.
    fn is_object(&self, id: ExpressionId) -> bool {
        let found = self.type_of(id);
        found.is_some_and(|it| it.is_object() || matches!(it, Type::Struct(_)))
    }

    fn are_truths(&self, left: ExpressionId, right: ExpressionId) -> bool {
        [left, right].map(|it| self.type_of(it)) == [Some(Type::Bool); 2]
    }

    fn assign(
        &mut self,
        target: parsed::ExpressionId,
        value: parsed::ExpressionId,
    ) -> Option<(ExpressionKind, Type)> {
        let value = self.value(value);
        let (place, result) = self.new_target(target)?;
        let value = value?;
        self.only_owner(place);
        // QUIRK(a-fraction-becomes-a-uint-in-two-ways): this is the other one.
        // Seen in UZDoom 5.0.4.
        let needed = if result.is_whole() && self.type_of(value) != Some(result) {
            Type::Int
        } else {
            result
        };
        self.convert(value, needed);
        Some((ExpressionKind::Assign(place, value), result))
    }

    fn change(
        &mut self,
        operator: BinaryOperator,
        target: parsed::ExpressionId,
        value: parsed::ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let value = self.value(value);
        let (place, result) = self.target(target)?;
        let value = value?;
        if result.is_vector() || self.is_vector(value) {
            return self.changed_vector(operator, (place, result), value, span);
        }
        if result == Type::String || self.is_text(value) {
            self.errors.report(span, NO_TEXT);
            return None;
        }
        if result == Type::Name || self.is_name(value) {
            self.errors.report(span, NO_NAME);
            return None;
        }
        if result.is_object() || result != Type::Bool && self.is_object(value) {
            self.errors.report(span, NO_NUMBER);
            return None;
        }
        if result.is_whole()
            && self.is_double(value)
            && let Found::Value(old) = self.found(target)
        {
            // The variable or field is read and converted before the value is evaluated,
            // as in `i = i + 1.5`.
            let (sum, _) = self.binary(operator, old, value, span)?;
            let Found::Value(sum) = self.add(sum, Some(Type::Double), span) else {
                return None;
            };
            self.convert(sum, Type::Int);
            return Some((ExpressionKind::Assign(place, sum), result));
        }
        if result == Type::Double {
            if needs_bits(operator) {
                self.errors.report(span, NO_BITS);
                return None;
            }
            self.convert(value, result);
        }
        if result == Type::Uint {
            self.convert(value, result);
        }
        // Only what gives a `bool` again.
        if result == Type::Bool
            && (self.type_of(value) != Some(Type::Bool)
                || !matches!(
                    operator,
                    BinaryOperator::BitAnd | BinaryOperator::BitOr | BinaryOperator::BitXor
                ))
        {
            // QUIRK(a-bool-changes-only-by-a-bool): seen in UZDoom 5.0.4.
            let message = "a `bool` can only be changed by `&=`, `|=` or `^=` with another `bool`";
            self.errors.report(span, message);
            return None;
        }
        Some((ExpressionKind::Change(place, operator, value), result))
    }

    fn step(
        &mut self,
        step: Step,
        target: parsed::ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (place, result) = self.target(target)?;
        if result == Type::Bool {
            let message = "`++` and `--` cannot change a `bool`";
            self.errors.report(span, message);
            return None;
        }
        if result.is_vector() {
            let message = "`++` and `--` cannot change a vector";
            self.errors.report(span, message);
            return None;
        }
        if result.is_object() || matches!(result, Type::String | Type::Name) {
            let message = match result {
                Type::String => NO_TEXT,
                Type::Name => NO_NAME,
                _ => NO_NUMBER,
            };
            self.errors.report(span, message);
            return None;
        }
        Some((ExpressionKind::Step(place, step), result))
    }

    fn type_of(&self, id: ExpressionId) -> Option<Type> {
        self.checked.expressions.get(id.0)?.result
    }

    /// Adds an expression unless something is wrong with it.
    fn add_found(&mut self, kind: Option<(ExpressionKind, Type)>, span: Span) -> Found {
        match kind {
            Some((kind, result)) => self.add(kind, Some(result), span),
            None => Found::Neither,
        }
    }

    fn add(&mut self, mut kind: ExpressionKind, result: Option<Type>, span: Span) -> Found {
        if let Some((value, first)) = self.calculated(&kind) {
            self.checked.expressions.truncate(first.0);
            kind = value.converted(result.unwrap_or(Type::Int));
        }
        let id = ExpressionId(self.checked.expressions.len());
        self.checked.expressions.push(Expression {
            kind,
            result,
            converted: None,
            span,
        });
        if result.is_some() {
            Found::Value(id)
        } else {
            Found::Nothing(id)
        }
    }

    /// Two expressions whose values are needed. Both are checked in any case, so
    /// that each mistake is reported.
    fn both(
        &mut self,
        left: parsed::ExpressionId,
        right: parsed::ExpressionId,
    ) -> Option<(ExpressionId, ExpressionId)> {
        let (left, right) = (self.value(left), self.value(right));
        left.zip(right)
    }

    /// An expression whose value is needed.
    fn value(&mut self, id: parsed::ExpressionId) -> Option<ExpressionId> {
        let value = self.owner(id)?;
        if matches!(self.type_of(value), Some(Type::Struct(_))) && !self.is_reference(value) {
            let message = "a struct is not a value, but its fields are";
            self.errors.report(self.span(id), message);
            return None;
        }
        if matches!(self.type_of(value), Some(Type::Array(_))) {
            let message = "an array is not a value, but its elements are";
            self.errors.report(self.span(id), message);
            return None;
        }
        Some(value)
    }

    /// An expression whose member is needed. It can be a struct or an array.
    fn owner(&mut self, id: parsed::ExpressionId) -> Option<ExpressionId> {
        match self.found(id) {
            Found::Value(id) => Some(id),
            Found::Nothing(_) => {
                let message = "a call of a `void` function has no value";
                self.errors.report(self.span(id), message);
                None
            }
            Found::Function(..)
            | Found::VectorMethod(..)
            | Found::QuatFunction(_)
            | Found::TextFunction(..)
            | Found::ArrayFunction(..)
            | Found::Neither => None,
        }
    }

    fn span(&self, id: parsed::ExpressionId) -> Span {
        let expression = self.body.tree.expressions.get(id.0);
        expression.map(|it| it.span).unwrap_or_default()
    }

    fn found(&self, id: parsed::ExpressionId) -> Found {
        let index = id.0.checked_sub(self.first.0);
        let found = index.and_then(|it| self.found.get(it));
        found.copied().unwrap_or(Found::Neither)
    }
}

/// A statement that does nothing.
fn nothing(span: Span) -> Statement {
    Statement::Block(Block {
        start: span,
        end: span,
        ..Block::default()
    })
}

const NO_VECTOR: &str = "this operator needs an `int`, not a vector";

const NO_NUMBER: &str = "this operator needs a number, not an object or struct";

const NO_BITS: &str = "this operator needs an `int`, not a `double`";

const fn needs_bits(operator: BinaryOperator) -> bool {
    matches!(
        operator,
        BinaryOperator::ShiftLeft
            | BinaryOperator::ShiftRight
            | BinaryOperator::ShiftRightUnsigned
            | BinaryOperator::BitAnd
            | BinaryOperator::BitOr
            | BinaryOperator::BitXor
    )
}

/// Tells how many arguments something takes.
fn wrong_count(name: &str, expected: RangeInclusive<usize>, found: usize) -> String {
    let name = quoted(name);
    let (least, most) = expected.into_inner();
    let last = if most == usize::MAX { least } else { most };
    let plural = if last == 1 { "" } else { "s" };
    let number = match most {
        usize::MAX => format!("at least {least}"),
        _ if least == most => most.to_string(),
        _ => format!("{least} to {most}"),
    };
    format!("{name} takes {number} argument{plural}, found {found}")
}

#[cfg(test)]
mod tests;
