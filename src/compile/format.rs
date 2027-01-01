//! Calls that take a format and its values.

use super::{Compiled, Compiler};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::ExpressionId;
use crate::source::Span;
use crate::text::{Joined, TextFunction};
use crate::types::Type;

impl Compiler<'_> {
    /// Compiles such a call, whose arguments are evaluated. The place of a text that it
    /// changes is the first of them.
    pub(super) fn format(
        &mut self,
        function: TextFunction,
        arguments: &[ExpressionId],
        span: Span,
    ) -> Compiled<Register> {
        let first = arguments.first().map_or(Register(0), |it| self.place(*it));
        self.release(first);
        // The arguments come to stand here.
        let widths = arguments.iter().map(|it| self.width(*it));
        let width = widths.sum();
        let first = self.take_row(width)?;
        self.copy_waiting(first);
        let before = usize::from(function.changes());
        let kinds = arguments.iter().skip(before + 1);
        let kinds = kinds.map(|it| self.type_of(*it).map_or(Joined::Int, Type::joined));
        let kinds = kinds.collect();
        let index = u32::try_from(self.code.formats.len()).unwrap_or(u32::MAX);
        self.code.formats.push(kinds);
        if !function.changes() {
            self.add(
                Instruction::Format {
                    to: first,
                    from: first,
                    index,
                },
                span,
            );
            self.release(first);
            return self.take();
        }
        let (place, field) = (first, 0);
        let (from, old) = (Register(first.0 + 1), self.take()?);
        self.add(
            Instruction::Format {
                to: from,
                from,
                index,
            },
            span,
        );
        self.add(
            Instruction::LoadPlace {
                to: old,
                place,
                field,
            },
            span,
        );
        self.add(
            Instruction::JoinText {
                to: from,
                left: old,
                left_kind: Joined::Text,
                right: from,
                right_kind: Joined::Text,
            },
            span,
        );
        self.add(Instruction::StorePlace { place, field, from }, span);
        self.release(first);
        Ok(first)
    }
}
