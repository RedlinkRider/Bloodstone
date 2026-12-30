//! Setting the fields of objects and structs.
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
        if !self.is_local(from) || !self.changed.contains_key(&from.0) {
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

    /// Reads a field of a struct in a variable. That needs a copy only if the same
    /// expression sets the field before the value is used, as in
    /// `s.x + (s.x = 5)`.
    pub(super) fn part(
        &mut self,
        id: ExpressionId,
        from: Register,
        span: Span,
    ) -> Compiled<Register> {
        // An expression that `id` is a part of starts no later than it.
        if self.changed.get(&from.0).is_none_or(|last| last.0 <= id.0) {
            return Ok(from);
        }
        let to = self.take()?;
        self.add(Instruction::Move { to, from }, span);
        Ok(to)
    }

    /// Sets the register of such a field, which is also the value of expression
    /// `id`.
    // QUIRK(float-is-double): here too, the value keeps all of its bits.
    pub(super) fn set_part(
        &mut self,
        id: ExpressionId,
        to: Register,
        field: Field,
        from: Register,
        span: Span,
    ) -> Compiled<Register> {
        if !field.is_float {
            return self.set(id, to, from, span);
        }
        self.add(Instruction::DoubleToFloat { to, from }, span);
        Ok(from)
    }

    /// The register of a field of a struct in a variable.
    pub(super) fn part_place(&self, local: usize, field: Field) -> Register {
        // Those that do not fit have been refused.
        let index = u8::try_from(field.index).unwrap_or(u8::MAX);
        Register(self.variable(local).0.saturating_add(index))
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
