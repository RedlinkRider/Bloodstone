//! Arrays: reading their elements and calling their functions.

use super::{Compiled, Compiler};
use crate::array::ArrayFunction;
use crate::bytecode::{Instruction, Register};
use crate::check::tree::{ExpressionId, ExpressionKind};
use crate::source::Span;
use crate::types::Type;

impl Compiler<'_> {
    /// The array and index if an expression is the place of an element.
    pub(super) fn element(&self, id: ExpressionId) -> Option<(ExpressionId, ExpressionId)> {
        match self.body.expressions.get(id.0)?.kind {
            ExpressionKind::Element(array, index) => Some((array, index)),
            _ => None,
        }
    }

    /// Reads an element without making a place of it.
    pub(super) fn load_element(
        &mut self,
        element: ExpressionId,
        result: Option<Type>,
        span: Span,
    ) -> Compiled<Register> {
        let Some((array, index)) = self.element(element) else {
            return Ok(Register(0));
        };
        let (array, index) = self.operands(array, index);
        let to = self.take()?;
        let instruction = if result.is_some_and(Type::is_object) {
            Instruction::LoadElementObject { to, array, index }
        } else {
            Instruction::LoadElement { to, array, index }
        };
        self.add(instruction, span);
        Ok(to)
    }

    /// Calls a function of an array.
    pub(super) fn array_function(
        &mut self,
        function: ArrayFunction,
        arguments: &[ExpressionId],
        span: Span,
    ) -> Compiled<Register> {
        let mut places = arguments.iter().map(|it| self.place(*it));
        let array = places.next().unwrap_or(Register(0));
        let from = places.next().unwrap_or(Register(0));
        if arguments.len() > 1 {
            self.release(from);
            self.copy_waiting(from);
        }
        self.release(array);
        let to = self.take()?;
        let instruction = Instruction::Array {
            to,
            array,
            from,
            function,
        };
        self.add(instruction, span);
        Ok(to)
    }
}
