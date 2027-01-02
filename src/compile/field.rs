//! Setting the fields of objects and structs.
//!
//! The object is found before the new value, so its register lies below that of
//! the value until the field is set.

use super::expression::Use;
use super::{Compiled, Compiler, row_width};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::ExpressionId;
use crate::source::Span;
use crate::types::{Field, Type};

impl Compiler<'_> {
    /// Finds the object of a field that will be set. A variable is copied if
    /// the same expression changes it, as in `o.x = F(o = other);`.
    // QUIRK(a-passed-struct-can-become-another-one): there, the new struct is set.
    // Seen in UZDoom 5.0.4.
    pub(super) fn owner(&mut self, object: ExpressionId, span: Span) -> Compiled<Register> {
        let from = self.place(object);
        if self.is_struct(object) || !self.is_local(from) || !self.changed.contains_key(&from.0) {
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
        self.store(object, field, from, span)?;
        self.over(id, object, from, span)
    }

    /// Sets a field, for which it needs a register if it is a `float`.
    pub(super) fn store(
        &mut self,
        object: ExpressionId,
        field: Field,
        from: Register,
        span: Span,
    ) -> Compiled<()> {
        let from = self.stored(field, from, span)?;
        let width = field.result.map_or(1, Type::width);
        let (place, field) = (self.place(object), field.index);
        let object_place = place;
        let instruction = match (self.is_struct(object), row_width(width)) {
            (true, _) => store_place(place, field, from, width),
            (false, None) => Instruction::StoreField {
                object: object_place,
                field,
                from,
            },
            (false, Some(width)) => Instruction::StoreFields {
                object: object_place,
                field,
                from,
                width,
            },
        };
        self.add(instruction, span);
        Ok(())
    }

    /// The value as a field holds it, for which a `float` needs a register.
    fn stored(&mut self, field: Field, from: Register, span: Span) -> Compiled<Register> {
        if !field.is_float {
            return Ok(from);
        }
        let to = self.take()?;
        self.add(Instruction::DoubleToFloat { to, from }, span);
        self.release(to);
        Ok(to)
    }

    /// Reads a field of a struct in a variable. That needs a copy only if the same
    /// expression sets the field before the value is used, as in
    /// `s.x + (s.x = 5)`.
    pub(super) fn part(
        &mut self,
        id: ExpressionId,
        local: usize,
        field: Field,
        span: Span,
    ) -> Compiled<Register> {
        let width = self.width(id);
        if let (true, Some(Type::Array(layout))) = (self.is_place(local), field.result) {
            let (to, place, field) = (self.take()?, self.variable(local), field.index);
            let load = Instruction::LoadPlaceArray {
                to,
                place,
                field,
                layout,
            };
            self.add(load, span);
            return Ok(to);
        }
        if self.is_place(local) {
            let (to, place) = (self.take_row(width)?, self.variable(local));
            // QUIRK(an-out-parameter-forgets-a-destroyed-object): seen in UZDoom
            // 5.0.4.
            let has_object = field.result.is_some_and(Type::is_object);
            let instruction = load_place(to, place, field.index, has_object, width);
            self.add(instruction, span);
            return Ok(to);
        }
        let from = self.part_place(local, field);
        // An expression that `id` is a part of starts no later than it.
        // What a call has renamed can change without a sign of it.
        if !self.renamed.contains(&local)
            && row(from, width).all(|it| self.changed.get(&it).is_none_or(|last| last.0 <= id.0))
        {
            return Ok(from);
        }
        let to = self.take_row(width)?;
        self.move_row(to, from, width, span);
        Ok(to)
    }

    /// Sets such a field, which is also the value of expression `id`.
    // QUIRK(float-is-double): here too, the value keeps all of its bits.
    pub(super) fn set_part(
        &mut self,
        id: ExpressionId,
        local: usize,
        field: Field,
        from: Register,
        span: Span,
    ) -> Compiled<Register> {
        if self.is_place(local) || field.is_float {
            self.store_part(local, field, from, span)?;
            return Ok(from);
        }
        self.set(id, self.part_place(local, field), from, span)
    }

    /// Sets such a field and nothing else.
    pub(super) fn store_part(
        &mut self,
        local: usize,
        field: Field,
        from: Register,
        span: Span,
    ) -> Compiled<()> {
        let width = field.result.map_or(1, Type::width);
        if !self.is_place(local) {
            let to = self.part_place(local, field);
            if field.is_float {
                self.add(Instruction::DoubleToFloat { to, from }, span);
            } else {
                self.move_row(to, from, width, span);
            }
            return Ok(());
        }
        let (from, place) = (self.stored(field, from, span)?, self.variable(local));
        self.add(store_place(place, field.index, from, width), span);
        Ok(())
    }

    /// Notes that the call which an expression is an argument of can set what lies
    /// at a place: a variable, a field, or every field of a struct.
    pub(super) fn can_change(&mut self, id: ExpressionId, local: usize, field: Field) {
        let first = self.part_place(local, field);
        let mut width = field.result.map_or(1, Type::width);
        if matches!(field.result, Some(Type::Struct(_))) {
            // Those behind an inner struct do no harm.
            let whole = self.body.structs.iter().find(|it| it.0 == local);
            let size = whole.map_or(0, |it| it.1);
            let end = usize::from(self.variable(local).0) + size;
            width = end.saturating_sub(first.0.into());
        }
        self.mark_changed(first, width, id);
    }

    /// Notes that expression `id` can set registers in a row.
    pub(super) fn mark_changed(&mut self, first: Register, width: usize, id: ExpressionId) {
        for register in row(first, width) {
            let last = self.changed.entry(register).or_insert(id);
            last.0 = last.0.max(id.0);
        }
    }

    /// Whether a variable holds the place of its value, which lies elsewhere.
    pub(super) fn is_place(&self, local: usize) -> bool {
        self.parameters.get(local).is_some_and(|it| it.is_place())
    }

    /// Finds the place of a variable or of a field in it. That of a parameter is
    /// there already.
    pub(super) fn place_of_part(
        &mut self,
        local: usize,
        field: Field,
        span: Span,
    ) -> Compiled<Register> {
        let place = self.variable(local);
        if self.is_place(local) {
            let field = field.index;
            if field == 0 {
                return Ok(place);
            }
            let to = self.take()?;
            self.add(Instruction::MovePlace { to, place, field }, span);
            return Ok(to);
        }
        let (to, from) = (self.take()?, self.part_place(local, field));
        self.add(Instruction::PlaceOfRegister { to, from }, span);
        Ok(to)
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
        self.on_top(value, self.width(id), span)
    }
}

/// The numbers of registers in a row.
fn row(first: Register, width: usize) -> impl Iterator<Item = u8> {
    (first.0..=u8::MAX).take(width)
}

/// Reads what lies `field` values behind a place.
pub(super) fn load_place(
    to: Register,
    place: Register,
    field: u16,
    has_object: bool,
    width: usize,
) -> Instruction {
    match row_width(width) {
        Some(width) => Instruction::LoadPlaces {
            to,
            place,
            field,
            width,
        },
        None if has_object => Instruction::LoadPlaceObject { to, place, field },
        None => Instruction::LoadPlace { to, place, field },
    }
}

fn store_place(place: Register, field: u16, from: Register, width: usize) -> Instruction {
    match row_width(width) {
        Some(width) => Instruction::StorePlaces {
            place,
            field,
            from,
            width,
        },
        None => Instruction::StorePlace { place, field, from },
    }
}
