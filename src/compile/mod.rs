//! The fourth stage: from checked functions to bytecode.

use crate::bytecode::{Bytecode, Code, Function, Instruction, MAX_REGISTERS, Register};
use crate::check::tree::{Body, Expression, ExpressionId, ExpressionKind, Root, Statement};
use crate::error::Errors;
use crate::parse::tree::BinaryOperator;
use crate::resolve::Resolved;
use crate::source::Span;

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

/// Compiles one function.
///
/// Expressions come in the order in which they are evaluated, parts before the
/// whole. Values in between therefore pile up behind the variables: a new one
/// goes on top, and an expression replaces its parts, which are the topmost.
///
/// A variable is not copied when an expression names it, but read when the
/// expression around it is evaluated, so `x + (x = 5)` is 10. UZDoom 5.0.4 does
/// the same, also for the arguments of a call.
struct Compiler<'all> {
    /// Tells which functions the host implements.
    bodies: &'all [Option<Body>],
    body: &'all Body,
    /// Where each variable so far is.
    locals: Vec<Register>,
    /// How many registers the variables of the open blocks take.
    fixed: usize,
    /// Which expressions are arguments, and so need a register in line.
    is_argument: Vec<bool>,
    /// Where the value of each expression is, once it is compiled.
    places: Vec<Register>,
    /// The first register that is free.
    free: usize,
    /// Variables that are arguments of a call, and the registers in line that
    /// they are copied to before it.
    waiting: Vec<(Register, Register, Span)>,
    /// The expression whose value nothing uses.
    unused: Option<ExpressionId>,
    code: Code,
}

impl<'all> Compiler<'all> {
    fn new(bodies: &'all [Option<Body>], body: &'all Body, parameters: usize) -> Self {
        let mut is_argument = vec![false; body.expressions.len()];
        for expression in &body.expressions {
            if let ExpressionKind::Call(_, arguments) = &expression.kind {
                for argument in arguments {
                    if let Some(place) = is_argument.get_mut(argument.0) {
                        *place = true;
                    }
                }
            }
        }
        let code = Code {
            registers: parameters,
            ..Code::default()
        };
        Self {
            bodies,
            body,
            locals: (0..=u8::MAX).map(Register).take(parameters).collect(),
            fixed: parameters,
            is_argument,
            places: vec![Register(0); body.expressions.len()],
            free: parameters,
            waiting: Vec::new(),
            unused: None,
            code,
        }
    }

    fn body(mut self) -> Result<Code, TooManyRegisters> {
        if self.fixed > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        let block = &self.body.block;
        self.statements(&block.statements)?;
        if !block.returns() {
            self.add(Instruction::Return, block.end);
        }
        Ok(self.code)
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<(), TooManyRegisters> {
        for statement in statements {
            match *statement {
                Statement::Block(ref block) => {
                    let fixed = self.fixed;
                    self.statements(&block.statements)?;
                    self.fixed = fixed;
                }
                // The resolve stage has refused it.
                Statement::If { .. } => {}
                Statement::Local(span, _, value) => self.local(span, value)?,
                Statement::Evaluate(value) => {
                    self.unused = Some(value.id);
                    self.root(value)?;
                }
                Statement::Return(span, None) => self.add(Instruction::Return, span),
                Statement::Return(span, Some(value)) => {
                    let from = self.root(value)?;
                    self.add(Instruction::ReturnValue { from }, span);
                }
            }
            self.free = self.fixed;
        }
        Ok(())
    }

    /// Compiles a new variable. Its value is usually made in its register.
    fn local(&mut self, span: Span, value: Option<Root>) -> Result<(), TooManyRegisters> {
        let to = register(self.fixed)?;
        let from = value.map(|value| self.root(value)).transpose()?;
        self.free = self.fixed;
        self.take()?;
        match from {
            None => self.add(Instruction::LoadInt { to, value: 0 }, span),
            Some(from) if from != to => self.add(Instruction::Move { to, from }, span),
            Some(_) => {}
        }
        self.locals.push(to);
        self.fixed += 1;
        Ok(())
    }

    /// Compiles an expression with all its parts and returns where its value
    /// will be.
    fn root(&mut self, root: Root) -> Result<Register, TooManyRegisters> {
        let body = self.body;
        let parts = (root.first.0..=root.id.0).map(ExpressionId);
        for (id, expression) in parts.zip(body.expressions.iter().skip(root.first.0)) {
            let mut place = self.expression(id, expression)?;
            // An argument has to be in line, but a variable is read only when
            // all arguments are evaluated.
            if self.is_argument.get(id.0) == Some(&true) && self.is_local(place) {
                let from = place;
                place = self.take()?;
                self.waiting.push((place, from, expression.span));
            }
            if let Some(entry) = self.places.get_mut(id.0) {
                *entry = place;
            }
        }
        Ok(self.place(root.id))
    }

    /// Compiles the next expression and returns where its value will be.
    fn expression(
        &mut self,
        id: ExpressionId,
        expression: &Expression,
    ) -> Result<Register, TooManyRegisters> {
        let (to, instruction) = match expression.kind {
            ExpressionKind::Integer(value) => {
                let to = self.take()?;
                (to, Instruction::LoadInt { to, value })
            }
            ExpressionKind::Local(index) => return Ok(self.variable(index)),
            ExpressionKind::Assign(index, value) => {
                let (to, from) = (self.variable(index), self.place(value));
                if self.unused != Some(id) || !self.redirect(from, to) {
                    self.add(Instruction::Move { to, from }, expression.span);
                }
                return Ok(from);
            }
            ExpressionKind::Binary(operator, left, right) => {
                let (left, right) = (self.place(left), self.place(right));
                self.release(right);
                self.release(left);
                let to = self.take()?;
                let instruction = match operator {
                    BinaryOperator::Add => Instruction::AddInt { to, left, right },
                    // Comparisons have been refused already.
                    _ => Instruction::SubInt { to, left, right },
                };
                (to, instruction)
            }
            // The resolve stage has refused them.
            ExpressionKind::Truth(_)
            | ExpressionKind::Unary(..)
            | ExpressionKind::Logical(..)
            | ExpressionKind::Conditional(..) => return Ok(Register(0)),
            ExpressionKind::Call(function, ref arguments) => {
                if let Some(first) = arguments.first() {
                    self.release(self.place(*first));
                }
                let first = self.take()?;
                while let Some((to, from, span)) = self.waiting.pop_if(|it| it.0.0 >= first.0) {
                    self.add(Instruction::Move { to, from }, span);
                }
                let instruction = match self.bodies.get(function.index()) {
                    Some(None) => Instruction::CallNative { function, first },
                    _ => Instruction::Call { function, first },
                };
                (first, instruction)
            }
        };
        self.add(instruction, expression.span);
        Ok(to)
    }

    fn place(&self, id: ExpressionId) -> Register {
        self.places.get(id.0).copied().unwrap_or(Register(0))
    }

    fn variable(&self, index: usize) -> Register {
        self.locals.get(index).copied().unwrap_or(Register(0))
    }

    /// Lets the last instruction set `to` instead of `from`, if it sets that
    /// and `from` is only a value in between.
    fn redirect(&mut self, from: Register, to: Register) -> bool {
        let fixed = self.fixed;
        let last = self.code.instructions.last_mut();
        let target = last.and_then(Instruction::result_mut);
        match target {
            Some(target) if *target == from && usize::from(from.0) >= fixed => {
                *target = to;
                true
            }
            _ => false,
        }
    }

    /// Takes the first free register.
    fn take(&mut self) -> Result<Register, TooManyRegisters> {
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
}

fn register(index: usize) -> Result<Register, TooManyRegisters> {
    u8::try_from(index)
        .map(Register)
        .map_err(|_| TooManyRegisters)
}

#[cfg(test)]
mod tests;
