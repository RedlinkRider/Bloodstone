//! Setting the fields of objects.
//!
//! The object is found before the new value, so its register lies below that of
//! the value until the field is set.

use super::expression::Use;
use super::{Compiled, Compiler};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::ExpressionId;
use crate::source::Span;
use crate::types::Field;

impl Compiler<'_> {
    /// Finds the object of a field that will be set. A variable is copied if
    /// the same expression changes it, as in `o.x = F(o = other);`.
    pub(super) fn owner(&mut self, object: ExpressionId, span: Span) -> Compiled<Register> {
        let from = self.place(object);
        if !self.is_local(from) || !self.changed.contains(&from.0) {
            return Ok(from);
        }
        let to = self.take()?;
        self.add(Instruction::Move { to, from }, span);
        if let Some(place) = self.places.get_mut(object.0) {
            *place = to;
        }
        Ok(to)
    }

    /// Sets a field to a value, which is also the value of expression `id`.
    // QUIRK(float-is-double): the value keeps all of its bits, also if the field
    // has only 32. Seen in UZDoom 5.0.4.
    pub(super) fn set_field(
        &mut self,
        id: ExpressionId,
        object: ExpressionId,
        field: Field,
        from: Register,
        span: Span,
    ) -> Compiled<Register> {
        self.store(self.place(object), field, from, span)?;
        self.over(id, object, from, span)
    }

    /// Sets a field, for which it needs a register if it is a `float`.
    pub(super) fn store(
        &mut self,
        object: Register,
        field: Field,
        mut from: Register,
        span: Span,
    ) -> Compiled<()> {
        if field.is_float {
            let to = self.take()?;
            self.add(Instruction::DoubleToFloat { to, from }, span);
            self.release(to);
            from = to;
        }
        let field = field.index;
        self.add(
            Instruction::StoreField {
                object,
                field,
                from,
            },
            span,
        );
        Ok(())
    }

    /// Lets the value of expression `id` take the place of the object before it.
    pub(super) fn over(
        &mut self,
        id: ExpressionId,
        object: ExpressionId,
        value: Register,
        span: Span,
    ) -> Compiled<Register> {
        let purpose = self.use_of(id);
        if matches!(purpose, Use::Old) {
            // The object is needed once more.
            return Ok(value);
        }
        self.release(self.place(object));
        if matches!(purpose, Use::Nothing) || self.is_local(value) {
            return Ok(value);
        }
        self.on_top(value, span)
    }
}
