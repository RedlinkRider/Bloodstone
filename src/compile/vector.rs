//! Vectors, whose numbers stand in registers in a row.

use super::expression::Use;
use super::{Compiled, Compiler};
use crate::bytecode::Register;
use crate::check::tree::{ExpressionId, ExpressionKind};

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
}
