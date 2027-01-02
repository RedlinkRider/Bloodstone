//! The fourth stage: from checked functions to bytecode.

mod array;
mod expression;
mod field;
mod format;
mod label;
mod maths;
mod vector;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::bytecode::{
    Bytecode, Cases, Class, Code, Function, Instruction, MAX_REGISTERS, Register,
};
use crate::check::Checked;
use crate::check::tree::{
    Block, Body, ExpressionId, ExpressionKind, Loop, Place, Root, Statement, Switch, Target,
};
use crate::error::Errors;
use crate::resolve::{self, Resolved};
use crate::source::Span;
use crate::types::{Parameter, Type};
use expression::Use;
use label::{Label, Labels};

/// Compiles all functions, as the check stage gives them. The result may be used
/// only if no error was reported.
pub(crate) fn compile(program: &Resolved<'_>, checked: &Checked, errors: &mut Errors) -> Bytecode {
    let functions = program.functions.iter().zip(&checked.bodies);
    let functions = functions.map(|(function, body)| {
        let parameters = &function.signature.parameters;
        let code = body.as_ref().map(|body| {
            let code = Compiler::new(&program.functions, body, parameters).body();
            code.unwrap_or_else(|TooManyRegisters| {
                let message =
                    format!("the function needs more than {MAX_REGISTERS} values at the same time");
                errors.report(function.name.span, message);
                Code::default()
            })
        });
        Function {
            class: program.index.class_name(function.class),
            name: function.name.text.to_owned(),
            span: function.name.span,
            signature: function.signature.clone(),
            is_method: function.is_method,
            slot: function.slot,
            is_abstract: function.is_abstract(),
            code,
        }
    });
    let index = &program.index;
    let classes = index.classes().map(|id| Class {
        name: index.class_name(id),
        value: checked.names.find_value(index.class_name(id).as_bytes()),
        parent: index.parent(id),
        fields: index.field_count(id),
        references: index.references(id),
        virtuals: index.virtuals(id),
    });
    Bytecode {
        classes: classes.collect(),
        functions: functions.collect(),
        texts: checked.texts.clone(),
        names: checked.names.clone(),
        layouts: Arc::new(index.arrays.layouts()),
    }
}

struct TooManyRegisters;

type Compiled<T> = Result<T, TooManyRegisters>;

/// Compiles one function.
///
/// Expressions come in the order in which they are evaluated, parts before the
/// whole. Values in between therefore pile up behind the variables: a new one
/// goes on top, and an expression replaces its parts, which are the topmost.
///
/// A variable is not copied when an expression names it, but read when the
/// expression around it is evaluated.
// QUIRK(variables-are-read-late): so `x + (x = 5)` is 10, also for the arguments
// of a call. Seen in UZDoom 5.0.4.
struct Compiler<'all> {
    /// All functions of the program.
    functions: &'all [resolve::Function<'all>],
    body: &'all Body,
    /// Where each variable is. Those in code that never runs have no place, and
    /// neither have those that are not declared yet.
    locals: Vec<Option<Register>>,
    parameters: &'all [Parameter],
    /// The first register behind the parameters, where the structs start.
    first_struct: usize,
    /// The variables that are structs and passed to a function that gives a struct.
    /// It can be the same one, so there may be another name for it.
    renamed: BTreeSet<usize>,
    /// How many registers the variables of the open blocks take.
    fixed: usize,
    /// What to do with each expression.
    uses: Vec<Use>,
    /// Where the value of each expression is, once it is compiled.
    places: Vec<Register>,
    /// The first register that is free.
    free: usize,
    /// The registers of the variables that the expression compiled now sets. For
    /// those that are fields of structs, it has the last start of an expression
    /// that does it.
    changed: BTreeMap<u8, ExpressionId>,
    /// Variables that are arguments of a call, and the registers in line that
    /// they are copied to before it. Also how many each takes.
    waiting: Vec<(Register, Register, usize, Span)>,
    labels: Labels,
    /// Where `continue` and `break` lead in each open loop and `switch`, the
    /// innermost last.
    open: Vec<(Label, Label)>,
    /// The labels of the cases of each `switch`, and the one for other values.
    switches: Vec<(Vec<(i32, Label)>, Label)>,
    code: Code,
}

impl<'all> Compiler<'all> {
    fn new(
        functions: &'all [resolve::Function<'all>],
        body: &'all Body,
        parameters: &'all [Parameter],
    ) -> Self {
        // The structs come right behind the parameters.
        let mut fixed = 0;
        let mut locals = Vec::new();
        for parameter in parameters {
            locals.push(register(fixed).ok());
            fixed += parameter.width();
        }
        let first_struct = fixed;
        for &(local, size) in &body.structs {
            locals.resize(local + 1, None);
            if let Some(place) = locals.last_mut() {
                *place = register(fixed).ok();
            }
            fixed = fixed.saturating_add(size);
        }
        let code = Code {
            registers: fixed,
            ..Code::default()
        };
        Self {
            functions,
            body,
            locals,
            parameters,
            first_struct,
            renamed: renamed(functions, body),
            fixed,
            uses: vec![Use::Value; body.expressions.len()],
            places: vec![Register(0); body.expressions.len()],
            free: fixed,
            changed: BTreeMap::new(),
            waiting: Vec::new(),
            labels: Labels::default(),
            open: Vec::new(),
            switches: Vec::new(),
            code,
        }
    }

    fn body(mut self) -> Compiled<Code> {
        if self.fixed > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        let block = &self.body.block;
        // QUIRK(a-struct-in-a-loop-keeps-its-values): so this is the only time
        // that it starts from 0. Seen in UZDoom 5.0.4.
        for index in self.first_struct..self.fixed {
            let to = register(index)?;
            self.add(Instruction::LoadInt { to, value: 0 }, block.start);
        }
        for &(local, field, layout) in &self.body.arrays {
            let index = usize::from(self.variable(local).0) + usize::from(field);
            let to = register(index)?;
            self.add(Instruction::OpenArray { to, layout }, block.start);
        }
        self.block(block)?;
        if !block.returns() {
            self.add(Instruction::Return, block.end);
        }
        self.labels.fill_in(&mut self.code.instructions);
        for (cases, otherwise) in &self.switches {
            let cases = cases.iter();
            self.code.switches.push(Cases {
                targets: cases
                    .map(|(value, label)| (*value, self.labels.target(*label)))
                    .collect(),
                otherwise: self.labels.target(*otherwise),
            });
        }
        Ok(self.code)
    }

    fn block(&mut self, block: &Block) -> Compiled<()> {
        let fixed = self.fixed;
        for statement in &block.statements {
            self.statement(statement)?;
            self.free = self.fixed;
        }
        (self.fixed, self.free) = (fixed, fixed);
        Ok(())
    }

    fn statement(&mut self, statement: &Statement) -> Compiled<()> {
        match *statement {
            Statement::Block(ref block) => self.block(block)?,
            Statement::Local(span, index, result, value) => {
                self.local(span, index, result.width(), value)?;
            }
            Statement::If {
                ref arms,
                ref otherwise,
            } => self.arms(arms, otherwise.as_ref())?,
            Statement::Loop(ref it) => self.repeated(it)?,
            Statement::Switch(ref it) => self.switch(it)?,
            Statement::Break(span) => {
                if let Some(&(_, end)) = self.open.last() {
                    self.jump(end, span);
                }
            }
            Statement::Continue(span) => {
                if let Some(&(next, _)) = self.open.last() {
                    self.jump(next, span);
                }
            }
            Statement::Evaluate(value) => {
                self.root(value, Use::Nothing)?;
            }
            Statement::SetAll {
                span,
                call,
                ref targets,
                is_new,
            } => self.set_all(span, call, targets, is_new)?,
            Statement::Return(span, ref values) => self.returned(span, values)?,
        }
        Ok(())
    }

    fn returned(&mut self, span: Span, values: &[Root]) -> Compiled<()> {
        let instruction = match *values {
            [] => Instruction::Return,
            [value] => {
                let from = self.result(value, span)?;
                match row_width(self.width(value.id)) {
                    Some(count) => Instruction::ReturnValues { first: from, count },
                    None => Instruction::ReturnValue { from },
                }
            }
            _ => {
                let first = register(self.free)?;
                for value in values {
                    // Also a variable, as a later value can change it.
                    let from = self.result(*value, span)?;
                    self.on_top(from, self.width(value.id), span)?;
                }
                let count = values.iter().map(|it| self.width(it.id)).sum::<usize>();
                let count = u8::try_from(count).map_err(|_| TooManyRegisters)?;
                Instruction::ReturnValues { first, count }
            }
        };
        self.add(instruction, span);
        Ok(())
    }

    /// Compiles a value that the function gives. A struct must not be one of its own
    /// variables, whose registers others use from then on.
    fn result(&mut self, value: Root, span: Span) -> Compiled<Register> {
        let place = self.root(value, Use::Value)?;
        if self.is_struct(value.id) && !self.body.structs.is_empty() {
            self.add(Instruction::CheckPlace { place }, span);
        }
        Ok(place)
    }

    /// Compiles a call whose results go to variables, from the first one on.
    fn set_all(
        &mut self,
        span: Span,
        call: Root,
        targets: &[Target],
        is_new: bool,
    ) -> Compiled<()> {
        let first = self.root(call, Use::Value)?;
        let width = |target: &Target| target.from.width();
        let mut next = usize::from(first.0);
        let end = next + targets.iter().map(width).sum::<usize>();
        for target in targets {
            let (from, width) = (register(next)?, width(target));
            next += width;
            // New variables come to stand where the results are already, unless
            // a `switch` has given them another place.
            if let Place::Local(local, _) = target.place
                && is_new
                && self.place_of(local).is_none()
            {
                let to = self.place_local(local, width)?;
                if from != to {
                    self.move_row(to, from, width, span);
                }
                continue;
            }
            let from = self.convert(from, target.from, target.to, span)?;
            match target.place {
                Place::Local(local, offset) => {
                    let to = self.part_of(local, offset);
                    if !self.redirect(from, to, width) {
                        self.move_row(to, from, width, span);
                    }
                }
                Place::Part { local, field, .. } => {
                    // The other results are still needed.
                    self.free = self.free.max(end);
                    self.store_part(local, field, from, span)?;
                }
                Place::Field { object, field, .. } => {
                    // The other results are still needed.
                    self.free = self.free.max(end);
                    self.root(target.root, Use::Value)?;
                    self.store(object, field, from, span)?;
                }
            }
        }
        Ok(())
    }

    /// Compiles a new variable. Its value is usually made in its registers.
    fn local(
        &mut self,
        span: Span,
        index: usize,
        width: usize,
        value: Option<Root>,
    ) -> Compiled<()> {
        let placed = self.place_of(index);
        let to = placed.map_or_else(|| register(self.fixed), Ok)?;
        let from = value
            .map(|value| self.root(value, Use::Value))
            .transpose()?;
        if placed.is_none() {
            self.place_local(index, width)?;
        }
        match from {
            None => self.set_to_0(to, width, span)?,
            Some(from) if from == to || placed.is_some() && self.redirect(from, to, width) => {}
            Some(from) => self.move_row(to, from, width, span),
        }
        Ok(())
    }

    fn set_to_0(&mut self, first: Register, width: usize, span: Span) -> Compiled<()> {
        for index in usize::from(first.0)..usize::from(first.0) + width {
            let to = register(index)?;
            self.add(Instruction::LoadInt { to, value: 0 }, span);
        }
        Ok(())
    }

    /// Gives a variable the first registers behind those of the others.
    fn place_local(&mut self, index: usize, width: usize) -> Compiled<Register> {
        self.free = self.fixed;
        let to = self.take_row(width)?;
        self.fixed = self.free;
        if self.locals.len() <= index {
            self.locals.resize(index + 1, None);
        }
        if let Some(place) = self.locals.get_mut(index) {
            *place = Some(to);
        }
        Ok(to)
    }

    fn switch(&mut self, it: &Switch) -> Compiled<()> {
        // A case may jump over the declaration of a variable and use it, so all
        // of them start as 0 before.
        for statement in &it.body.statements {
            let (span, declared) = match *statement {
                Statement::Local(span, index, result, _) => (span, vec![(index, result.width())]),
                Statement::SetAll {
                    span,
                    ref targets,
                    is_new: true,
                    ..
                } => {
                    let locals = targets.iter().filter_map(|it| match it.place {
                        Place::Local(local, _) => Some((local, it.to.width())),
                        Place::Field { .. } | Place::Part { .. } => None,
                    });
                    (span, locals.collect())
                }
                _ => continue,
            };
            for (index, width) in declared {
                let to = self.place_local(index, width)?;
                self.set_to_0(to, width, span)?;
            }
        }
        let value = self.root(it.value, Use::Value)?;
        self.free = self.fixed;
        let end = self.labels.create();
        let count = it.body.statements.len();
        let starts: Vec<_> = (0..=count).map(|_| self.labels.create()).collect();
        let label = |index: &usize| starts.get(*index).copied().unwrap_or(end);
        let cases = it.cases.iter().map(|(value, index)| (*value, label(index)));
        let cases = cases.collect();
        let otherwise = it.otherwise.as_ref().map_or(end, label);
        let index = u32::try_from(self.switches.len()).unwrap_or(u32::MAX);
        self.switches.push((cases, otherwise));
        self.add(Instruction::Switch { value, index }, it.start);
        // Outside of a loop there is no `continue`.
        let next = self.open.last().map_or(end, |(next, _)| *next);
        self.open.push((next, end));
        for (statement, start) in it.body.statements.iter().zip(&starts) {
            self.bind(*start);
            self.statement(statement)?;
            self.free = self.fixed;
        }
        self.open.pop();
        if let Some(last) = starts.last() {
            self.bind(*last);
        }
        self.bind(end);
        Ok(())
    }

    fn arms(&mut self, arms: &[(Root, Block)], otherwise: Option<&Block>) -> Compiled<()> {
        let end = self.labels.create();
        for (index, (condition, then)) in arms.iter().enumerate() {
            let next = self.labels.create();
            let otherwise_next = Use::Jump {
                when: false,
                to: next,
            };
            self.root(*condition, otherwise_next)?;
            self.block(then)?;
            let is_last = index + 1 == arms.len() && otherwise.is_none();
            if !is_last && !then.returns() {
                self.jump(end, then.end);
            }
            self.bind(next);
        }
        if let Some(otherwise) = otherwise {
            self.block(otherwise)?;
        }
        self.bind(end);
        Ok(())
    }

    /// Compiles a loop with its condition behind the rest, so that each round
    /// has only one jump.
    fn repeated(&mut self, it: &Loop) -> Compiled<()> {
        let [start, next, check, end] = [(); 4].map(|()| self.labels.create());
        if it.checks_first && it.condition.is_some() {
            self.jump(check, it.start);
        }
        self.bind(start);
        self.open.push((next, end));
        self.block(&it.body)?;
        self.open.pop();
        self.bind(next);
        for step in &it.steps {
            self.root(*step, Use::Nothing)?;
            self.free = self.fixed;
        }
        self.bind(check);
        match it.condition {
            Some((condition, when)) => {
                self.root(condition, Use::Jump { when, to: start })?;
            }
            None => self.jump(start, it.body.end),
        }
        self.bind(end);
        Ok(())
    }

    fn variable(&self, index: usize) -> Register {
        self.place_of(index).unwrap_or(Register(0))
    }

    /// A part of the vector in a variable, or the variable itself.
    fn part_of(&self, local: usize, offset: u8) -> Register {
        Register(self.variable(local).0.saturating_add(offset))
    }

    fn place_of(&self, local: usize) -> Option<Register> {
        self.locals.get(local).copied().flatten()
    }

    /// Takes the first free register.
    fn take(&mut self) -> Compiled<Register> {
        self.take_row(1)
    }

    /// Takes the first free registers for a value and gives the first of them.
    fn take_row(&mut self, width: usize) -> Compiled<Register> {
        let taken = register(self.free)?;
        self.free += width;
        if self.free > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        self.code.registers = self.code.registers.max(self.free);
        Ok(taken)
    }

    /// Frees a register and all behind it, unless it holds a variable.
    fn release(&mut self, register: Register) {
        if !self.is_local(register) {
            self.free = self.free.min(register.0.into());
        }
    }

    fn is_local(&self, register: Register) -> bool {
        usize::from(register.0) < self.fixed
    }

    /// Copies a value of one or more registers.
    fn move_row(&mut self, to: Register, from: Register, width: usize, span: Span) {
        let instruction = match row_width(width) {
            Some(width) => Instruction::MoveRow { to, from, width },
            None => Instruction::Move { to, from },
        };
        self.add(instruction, span);
    }

    /// Copies the variables that wait for a place in line from `first` on.
    fn copy_waiting(&mut self, first: Register) {
        while let Some((to, from, width, span)) = self.waiting.pop_if(|it| it.0.0 >= first.0) {
            self.move_row(to, from, width, span);
        }
    }

    fn add(&mut self, instruction: Instruction, span: Span) {
        self.code.instructions.push(instruction);
        self.code.spans.push(span);
    }

    /// Adds a jump, whose target is filled in at the end.
    fn jump(&mut self, to: Label, span: Span) {
        self.add_jump(Instruction::Jump { target: 0 }, to, span);
    }

    fn add_jump(&mut self, instruction: Instruction, to: Label, span: Span) {
        self.labels.jump_from(self.code.instructions.len(), to);
        self.add(instruction, span);
    }

    /// Lets a label stand for the next instruction.
    fn bind(&mut self, label: Label) {
        self.labels.bind(label, self.code.instructions.len());
    }
}

fn renamed(functions: &[resolve::Function<'_>], body: &Body) -> BTreeSet<usize> {
    let mut renamed = BTreeSet::new();
    for expression in &body.expressions {
        let (ExpressionKind::Call(function, arguments)
        | ExpressionKind::CallVirtual(function, arguments)) = &expression.kind
        else {
            continue;
        };
        let results = functions.get(function.index());
        let mut results = results.iter().flat_map(|it| &it.signature.results);
        if results.any(|it| matches!(it, Type::Struct(_))) {
            let arguments = arguments.iter();
            let arguments = arguments.filter_map(|it| body.expressions.get(it.0));
            renamed.extend(arguments.filter_map(|it| match it.kind {
                ExpressionKind::PlaceOf(local, _) => Some(local),
                _ => None,
            }));
        }
    }
    renamed
}

/// The width of a value for an instruction. Those of one register have others.
fn row_width(width: usize) -> Option<u8> {
    u8::try_from(width).ok().filter(|it| *it > 1)
}

fn register(index: usize) -> Compiled<Register> {
    u8::try_from(index)
        .map(Register)
        .map_err(|_| TooManyRegisters)
}

#[cfg(test)]
mod tests;
