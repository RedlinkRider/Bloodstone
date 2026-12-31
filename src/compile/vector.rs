//! Vectors, whose numbers stand in registers in a row.

use super::expression::Use;
use super::{Compiled, Compiler};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::{ExpressionId, ExpressionKind, VectorMethod};
use crate::maths::Maths;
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

    /// Calls a method of vectors.
    pub(super) fn vector_method(
        &mut self,
        method: VectorMethod,
        vector: ExpressionId,
        argument: Option<ExpressionId>,
        span: Span,
    ) -> Compiled<Register> {
        let whole = self.width(vector);
        let width = u8::try_from(whole).unwrap_or(u8::MAX);
        let from = self.place(vector);
        let by = argument.map_or(from, |it| self.place(it));
        self.release(by);
        self.release(from);
        // The result can take the place of the vector, so nothing may be set before
        // it was read.
        let to = match method {
            VectorMethod::Unit
            | VectorMethod::Conjugate
            | VectorMethod::Inverse
            | VectorMethod::PlusZ => self.take_row(whole)?,
            VectorMethod::ToVector => self.take_row(2)?,
            VectorMethod::Length
            | VectorMethod::LengthSquared
            | VectorMethod::Sum
            | VectorMethod::Angle => self.take()?,
        };
        let at = |start: Register, index: u8| Register(start.0.saturating_add(index));
        let maths = |to, from, function| Instruction::Maths { to, from, function };
        let squared = |to| Instruction::Dot {
            to,
            left: from,
            right: from,
            width,
        };
        match method {
            VectorMethod::LengthSquared => self.add(squared(to), span),
            VectorMethod::Length => {
                self.add(squared(to), span);
                self.add(maths(to, to, Maths::Sqrt), span);
            }
            VectorMethod::Unit => {
                let by = self.take()?;
                self.add(squared(by), span);
                self.add(maths(by, by, Maths::Sqrt), span);
                self.release(by);
                let divide = Instruction::DivideVector {
                    to,
                    from,
                    by,
                    width,
                };
                self.add(divide, span);
            }
            VectorMethod::Conjugate => self.conjugate(to, from, span),
            VectorMethod::Inverse => {
                let by = self.take()?;
                self.add(squared(by), span);
                self.conjugate(to, from, span);
                self.release(by);
                let divide = Instruction::DivideVector {
                    to,
                    from: to,
                    by,
                    width,
                };
                self.add(divide, span);
            }
            VectorMethod::Sum => {
                self.add(maths(to, from, Maths::Abs), span);
                let right = self.take()?;
                for index in 1..width {
                    self.add(maths(right, at(from, index), Maths::Abs), span);
                    let left = to;
                    self.add(Instruction::AddDouble { to, left, right }, span);
                }
                self.release(right);
            }
            VectorMethod::Angle => {
                let (y, x) = (at(from, 1), from);
                self.add(Instruction::Direction { to, y, x }, span);
            }
            VectorMethod::PlusZ => {
                let (left, right) = (at(from, 2), by);
                let last = at(to, 2);
                let add = Instruction::AddDouble {
                    to: last,
                    left,
                    right,
                };
                self.add(add, span);
                if to != from {
                    self.move_row(to, from, 2, span);
                }
            }
            VectorMethod::ToVector => {
                self.add(maths(at(to, 1), from, Maths::Sin), span);
                self.add(maths(to, from, Maths::Cos), span);
            }
        }
        Ok(to)
    }

    /// Turns the signs of a `Quat` around, but not that of `w`.
    fn conjugate(&mut self, to: Register, from: Register, span: Span) {
        let width = 3;
        self.add(Instruction::NegVector { to, from, width }, span);
        if to != from {
            let last = |it: Register| Register(it.0.saturating_add(width));
            let (to, from) = (last(to), last(from));
            self.add(Instruction::Move { to, from }, span);
        }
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
        if operator == BinaryOperator::Multiply && types[0] == Some(Type::Quat) {
            let instruction = match types[1] {
                Some(Type::Quat) => Some(Instruction::MulQuat { to, left, right }),
                Some(Type::Vector3) => {
                    let (quat, vector) = (left, right);
                    Some(Instruction::TurnVector { to, quat, vector })
                }
                _ => None,
            };
            if let Some(instruction) = instruction {
                self.add(instruction, span);
                return;
            }
        }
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
