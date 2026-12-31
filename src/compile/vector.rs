//! Vectors, whose numbers stand in registers in a row.

use super::expression::Use;
use super::{Compiled, Compiler};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::{ExpressionId, ExpressionKind};
use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::types::Type;

impl Compiler<'_> {
    /// Lets the parts of a vector come to stand in line.
    // QUIRK(variables-are-read-late): once all parts are evaluated, also those of
    // a vector within this one. Seen in UZDoom 5.0.4.
    pub(super) fn line_up(&mut self, parts: &[ExpressionId]) {
        for part in parts {
            let kind = self.body.expressions.get(part.0).map(|it| &it.kind);
            let is_vector = matches!(kind, Some(ExpressionKind::Vector(_)));
            self.set_use(
                *part,
                if is_vector {
                    Use::Nested
                } else {
                    Use::Argument
                },
            );
        }
    }

    /// Compiles a vector whose parts are evaluated.
    pub(super) fn vector(
        &mut self,
        id: ExpressionId,
        parts: &[ExpressionId],
    ) -> Compiled<Register> {
        let first = parts.first().map_or(Register(0), |it| self.place(*it));
        if matches!(self.use_of(id), Use::Nested) {
            return Ok(first);
        }
        self.release(first);
        let first = self.take_row(self.width(id))?;
        self.copy_waiting(first);
        Ok(first)
    }

    /// Calculates with one or two vectors.
    pub(super) fn vectors(
        &mut self,
        id: ExpressionId,
        operator: BinaryOperator,
        (left, right): (ExpressionId, ExpressionId),
        span: Span,
    ) -> Compiled<Register> {
        let types = [left, right].map(|it| self.type_of(it));
        let (left, right) = self.operands(left, right);
        let to = self.take_row(self.width(id))?;
        self.add_vectors(operator, to, (left, right), types, span);
        Ok(to)
    }

    pub(super) fn add_vectors(
        &mut self,
        operator: BinaryOperator,
        to: Register,
        (left, right): (Register, Register),
        types: [Option<Type>; 2],
        span: Span,
    ) {
        let [first, second] = types.map(|it| it.filter(|it| it.is_vector()).map(Type::width));
        // A number is multiplied with a vector as the vector with the number.
        let (from, by) = if first.is_some() {
            (left, right)
        } else {
            (right, left)
        };
        // The smaller one, if they differ.
        let least = first.into_iter().chain(second).min().unwrap_or(0);
        let width = u8::try_from(least).unwrap_or(u8::MAX);
        if first.is_some_and(|it| it > least) && to != left {
            self.move_z(to, left, span);
        }
        let instruction = match operator {
            BinaryOperator::Add => Instruction::AddVector {
                to,
                left,
                right,
                width,
            },
            BinaryOperator::Subtract => Instruction::SubVector {
                to,
                left,
                right,
                width,
            },
            BinaryOperator::Multiply => Instruction::ScaleVector {
                to,
                from,
                by,
                width,
            },
            BinaryOperator::Divide => Instruction::DivideVector {
                to,
                from,
                by,
                width,
            },
            BinaryOperator::Dot => Instruction::Dot {
                to,
                left,
                right,
                width,
            },
            BinaryOperator::Cross => Instruction::Cross { to, left, right },
            BinaryOperator::Like => Instruction::LikeVector {
                to,
                left,
                right,
                width,
            },
            // The check stage has refused all others.
            _ => Instruction::EqualVector {
                to,
                left,
                right,
                width,
            },
        };
        self.add(instruction, span);
        if operator == BinaryOperator::NotEqual {
            self.add(Instruction::IsZero { to, from: to }, span);
        }
    }

    /// Copies the last number of a `Vector3`, before something is added to the
    /// others.
    fn move_z(&mut self, to: Register, from: Register, span: Span) {
        let last = |it: Register| Register(it.0.saturating_add(2));
        let (to, from) = (last(to), last(from));
        self.add(Instruction::Move { to, from }, span);
    }

    pub(super) fn is_vector(&self, id: ExpressionId) -> bool {
        self.type_of(id).is_some_and(Type::is_vector)
    }
}
