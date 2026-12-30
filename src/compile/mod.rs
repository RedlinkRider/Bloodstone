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
/// whole. Values in between therefore pile up behind the parameters: a new one
/// goes on top, and an expression replaces its parts, which are the topmost.
struct Compiler<'all> {
    /// Tells which functions the host implements.
    bodies: &'all [Option<Body>],
    body: &'all Body,
    parameters: usize,
    /// Which expressions are arguments, and so need a register in line.
    is_argument: Vec<bool>,
    /// Where the value of each expression is, once it is compiled.
    places: Vec<Register>,
    /// The first register that is free.
    free: usize,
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
            parameters,
            is_argument,
            places: vec![Register(0); body.expressions.len()],
            free: parameters,
            code,
        }
    }

    fn body(mut self) -> Result<Code, TooManyRegisters> {
        if self.parameters > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        self.statements(&self.body.statements)?;
        if !ends_with_return(&self.body.statements) {
            self.add(Instruction::Return, self.body.end);
        }
        Ok(self.code)
    }

    fn statements(&mut self, statements: &[Statement]) -> Result<(), TooManyRegisters> {
        for statement in statements {
            match *statement {
                Statement::Block(ref statements) => self.statements(statements)?,
                Statement::Evaluate(value) => {
                    self.root(value)?;
                }
                Statement::Return(span, None) => self.add(Instruction::Return, span),
                Statement::Return(span, Some(value)) => {
                    let from = self.root(value)?;
                    self.add(Instruction::ReturnValue { from }, span);
                }
            }
            self.free = self.parameters;
        }
        Ok(())
    }

    /// Compiles an expression with all its parts and returns where its value
    /// will be.
    fn root(&mut self, root: Root) -> Result<Register, TooManyRegisters> {
        let body = self.body;
        let parts = (root.first.0..=root.id.0).map(ExpressionId);
        for (id, expression) in parts.zip(body.expressions.iter().skip(root.first.0)) {
            let place = self.expression(id, expression)?;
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
            ExpressionKind::Parameter(index) => {
                let from = register(index)?;
                if self.is_argument.get(id.0) != Some(&true) {
                    return Ok(from);
                }
                let to = self.take()?;
                (to, Instruction::Move { to, from })
            }
            ExpressionKind::Binary(operator, left, right) => {
                let (left, right) = (self.place(left), self.place(right));
                self.release(right);
                self.release(left);
                let to = self.take()?;
                let instruction = match operator {
                    BinaryOperator::Add => Instruction::AddInt { to, left, right },
                    BinaryOperator::Subtract => Instruction::SubInt { to, left, right },
                };
                (to, instruction)
            }
            ExpressionKind::Call(function, ref arguments) => {
                if let Some(first) = arguments.first() {
                    self.release(self.place(*first));
                }
                let first = self.take()?;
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

    /// Takes the first free register.
    fn take(&mut self) -> Result<Register, TooManyRegisters> {
        let taken = register(self.free)?;
        self.free += 1;
        self.code.registers = self.code.registers.max(self.free);
        Ok(taken)
    }

    /// Frees a register and all behind it, unless it holds a parameter.
    fn release(&mut self, register: Register) {
        let index = usize::from(register.0);
        if index >= self.parameters {
            self.free = self.free.min(index);
        }
    }

    fn add(&mut self, instruction: Instruction, span: Span) {
        self.code.instructions.push(instruction);
        self.code.spans.push(span);
    }
}

fn ends_with_return(statements: &[Statement]) -> bool {
    match statements.last() {
        Some(Statement::Block(statements)) => ends_with_return(statements),
        last => matches!(last, Some(Statement::Return(..))),
    }
}

fn register(index: usize) -> Result<Register, TooManyRegisters> {
    u8::try_from(index)
        .map(Register)
        .map_err(|_| TooManyRegisters)
}

#[cfg(test)]
mod tests;
