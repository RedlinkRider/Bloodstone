//! The fourth stage: from checked functions to bytecode.

mod expression;
mod label;

use crate::bytecode::{Bytecode, Code, Function, Instruction, MAX_REGISTERS, Register};
use crate::check::tree::{Block, Body, Loop, Root, Statement};
use crate::error::Errors;
use crate::resolve::Resolved;
use crate::source::Span;
use expression::Use;
use label::{Label, Labels};

/// Compiles all functions. `bodies` has one entry for each, as the check stage
/// gives them. The result may be used only if no error was reported.
pub(crate) fn compile(
    program: &Resolved<'_>,
    bodies: &[Option<Body>],
    errors: &mut Errors,
) -> Bytecode {
    let functions = program.functions.iter().zip(bodies);
    let functions = functions.map(|(function, body)| {
        let parameters = function.signature.parameters.len();
        let code = body.as_ref().map(|body| {
            let code = Compiler::new(bodies, body, parameters).body();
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
            code,
        }
    });
    Bytecode {
        functions: functions.collect(),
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
    /// Tells which functions the host implements.
    bodies: &'all [Option<Body>],
    body: &'all Body,
    /// Where each variable is. Those in code that never runs have no place.
    locals: Vec<Register>,
    /// How many registers the variables of the open blocks take.
    fixed: usize,
    /// What to do with each expression.
    uses: Vec<Use>,
    /// Where the value of each expression is, once it is compiled.
    places: Vec<Register>,
    /// The first register that is free.
    free: usize,
    /// Variables that are arguments of a call, and the registers in line that
    /// they are copied to before it.
    waiting: Vec<(Register, Register, Span)>,
    labels: Labels,
    /// Where `continue` and `break` lead in each open loop, the innermost last.
    loops: Vec<(Label, Label)>,
    code: Code,
}

impl<'all> Compiler<'all> {
    fn new(bodies: &'all [Option<Body>], body: &'all Body, parameters: usize) -> Self {
        let code = Code {
            registers: parameters,
            ..Code::default()
        };
        Self {
            bodies,
            body,
            locals: (0..=u8::MAX).map(Register).take(parameters).collect(),
            fixed: parameters,
            uses: vec![Use::Value; body.expressions.len()],
            places: vec![Register(0); body.expressions.len()],
            free: parameters,
            waiting: Vec::new(),
            labels: Labels::default(),
            loops: Vec::new(),
            code,
        }
    }

    fn body(mut self) -> Compiled<Code> {
        if self.fixed > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        let block = &self.body.block;
        self.block(block)?;
        if !block.returns() {
            self.add(Instruction::Return, block.end);
        }
        self.labels.fill_in(&mut self.code.instructions);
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
            Statement::Local(span, index, value) => self.local(span, index, value)?,
            Statement::If {
                ref arms,
                ref otherwise,
            } => self.arms(arms, otherwise.as_ref())?,
            Statement::Loop(ref it) => self.repeated(it)?,
            Statement::Break(span) => {
                if let Some(&(_, end)) = self.loops.last() {
                    self.jump(end, span);
                }
            }
            Statement::Continue(span) => {
                if let Some(&(next, _)) = self.loops.last() {
                    self.jump(next, span);
                }
            }
            Statement::Evaluate(value) => {
                self.root(value, Use::Nothing)?;
            }
            Statement::Return(span, None) => self.add(Instruction::Return, span),
            Statement::Return(span, Some(value)) => {
                let from = self.root(value, Use::Value)?;
                self.add(Instruction::ReturnValue { from }, span);
            }
        }
        Ok(())
    }

    /// Compiles a new variable. Its value is usually made in its register.
    fn local(&mut self, span: Span, index: usize, value: Option<Root>) -> Compiled<()> {
        let to = register(self.fixed)?;
        let from = value
            .map(|value| self.root(value, Use::Value))
            .transpose()?;
        self.free = self.fixed;
        self.take()?;
        match from {
            None => self.add(Instruction::LoadInt { to, value: 0 }, span),
            Some(from) if from != to => self.add(Instruction::Move { to, from }, span),
            Some(_) => {}
        }
        if self.locals.len() <= index {
            self.locals.resize(index + 1, Register(0));
        }
        if let Some(place) = self.locals.get_mut(index) {
            *place = to;
        }
        self.fixed += 1;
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
        self.loops.push((next, end));
        self.block(&it.body)?;
        self.loops.pop();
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
        self.locals.get(index).copied().unwrap_or(Register(0))
    }

    /// Takes the first free register.
    fn take(&mut self) -> Compiled<Register> {
        let taken = register(self.free)?;
        self.free += 1;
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

fn register(index: usize) -> Compiled<Register> {
    u8::try_from(index)
        .map(Register)
        .map_err(|_| TooManyRegisters)
}

#[cfg(test)]
mod tests;
