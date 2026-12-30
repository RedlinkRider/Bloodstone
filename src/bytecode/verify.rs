//! Proves, before anything runs, that the virtual machine can rely on the
//! bytecode. A failure is a fault in Bloodstone, never in a script.

use super::{Bytecode, Code, Function, Instruction, MAX_REGISTERS, Register, call_width};
use crate::types::{FunctionId, Signature};

impl Bytecode {
    /// Checks that every register and function exists, that calls and returns
    /// fit the functions, and that no function runs past its end.
    ///
    /// Fails with the function and what is wrong with it.
    pub(crate) fn verify(&self) -> Result<(), (FunctionId, &'static str)> {
        for (index, function) in self.functions.iter().enumerate() {
            let id = FunctionId::new(index);
            if let Some(code) = &function.code {
                self.verify_code(&function.signature, code)
                    .map_err(|problem| (id, problem))?;
            }
        }
        Ok(())
    }

    fn verify_code(&self, signature: &Signature, code: &Code) -> Result<(), &'static str> {
        if code.registers > MAX_REGISTERS || code.registers < signature.parameters.len() {
            return Err("the number of registers is wrong");
        }
        if code.spans.len() != code.instructions.len() {
            return Err("an instruction has no place in the script");
        }
        let exists = |register: Register| usize::from(register.0) < code.registers;
        for instruction in &code.instructions {
            let is_valid = match *instruction {
                Instruction::LoadInt { to, .. } => exists(to),
                Instruction::Move { to, from } => exists(to) && exists(from),
                Instruction::AddInt { to, left, right }
                | Instruction::SubInt { to, left, right } => {
                    exists(to) && exists(left) && exists(right)
                }
                Instruction::Call { function, first } => {
                    let called = self.function(function).filter(|it| it.code.is_some());
                    fits(called, first, code.registers)
                }
                Instruction::CallNative { function, first } => {
                    let called = self.function(function).filter(|it| it.code.is_none());
                    fits(called, first, code.registers)
                }
                Instruction::Return => signature.result.is_none(),
                Instruction::ReturnValue { from } => signature.result.is_some() && exists(from),
            };
            if !is_valid {
                return Err("an instruction names what does not exist or fit");
            }
        }
        match code.instructions.last() {
            Some(Instruction::Return | Instruction::ReturnValue { .. }) => Ok(()),
            _ => Err("the last instruction is no return"),
        }
    }
}

/// Whether the arguments and the result of a call lie within the registers of
/// the caller. `called` is missing if the function is, or is of another kind.
fn fits(called: Option<&Function>, first: Register, registers: usize) -> bool {
    let first = usize::from(first.0);
    called.is_some_and(|it| first + call_width(&it.signature) <= registers)
}
