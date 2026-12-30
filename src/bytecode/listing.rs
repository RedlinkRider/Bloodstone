//! Bytecode as text, for people. Nothing reads it back.

use std::fmt::{self, Write};

use super::{Bytecode, Function, Instruction, type_name};
use crate::error::escaped;
use crate::source::{Sources, Span};
use crate::types::FunctionId;

impl Bytecode {
    /// Writes one function with its instructions, or `native` if it has none.
    /// The same script always gives the same text.
    pub(crate) fn list(
        &self,
        function: &Function,
        sources: &Sources,
        out: &mut impl Write,
    ) -> fmt::Result {
        let native = if function.code.is_none() {
            "native "
        } else {
            ""
        };
        let result = type_name(function.signature.result);
        write!(
            out,
            "{native}{result} {}.{}(",
            function.class, function.name
        )?;
        for (index, parameter) in function.signature.parameters.iter().enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(out, "{separator}{} r{index}", type_name(Some(*parameter)))?;
        }
        writeln!(out, ")")?;
        let Some(code) = &function.code else {
            return Ok(());
        };
        let places: Vec<_> = code.spans.iter().map(|it| place(sources, *it)).collect();
        let width = places.iter().map(|it| it.chars().count()).max();
        let width = width.unwrap_or_default();
        let lines = code.instructions.iter().zip(&places);
        for (index, (instruction, place)) in lines.enumerate() {
            write!(out, "{index:>4}  {place:<width$}  ")?;
            self.instruction(*instruction, out)?;
        }
        Ok(())
    }

    fn instruction(&self, instruction: Instruction, out: &mut impl Write) -> fmt::Result {
        match instruction {
            Instruction::LoadInt { to, value } => writeln!(out, "load.int  r{} = {value}", to.0),
            Instruction::Move { to, from } => writeln!(out, "move      r{} = r{}", to.0, from.0),
            Instruction::AddInt { to, left, right } => {
                writeln!(out, "add.int   r{} = r{} + r{}", to.0, left.0, right.0)
            }
            Instruction::SubInt { to, left, right } => {
                writeln!(out, "sub.int   r{} = r{} - r{}", to.0, left.0, right.0)
            }
            Instruction::Call { function, first } => {
                write!(out, "call      ")?;
                self.call(function, first.0, out)
            }
            Instruction::CallNative { function, first } => {
                write!(out, "native    ")?;
                self.call(function, first.0, out)
            }
            Instruction::Return => writeln!(out, "return"),
            Instruction::ReturnValue { from } => writeln!(out, "return    r{}", from.0),
        }
    }

    fn call(&self, function: FunctionId, first: u8, out: &mut impl Write) -> fmt::Result {
        let Some(function) = self.function(function) else {
            return writeln!(out, "a missing function");
        };
        if function.signature.result.is_some() {
            write!(out, "r{first} = ")?;
        }
        write!(out, "{}.{}(", function.class, function.name)?;
        for index in 0..function.signature.parameters.len() {
            let separator = if index == 0 { "" } else { ", " };
            write!(out, "{separator}r{}", usize::from(first) + index)?;
        }
        writeln!(out, ")")
    }
}

/// The file and line, without anything that could control a terminal.
fn place(sources: &Sources, span: Span) -> String {
    let (file, line) = sources.locate(span);
    format!("{}:{line}", escaped(file.chars()))
}
