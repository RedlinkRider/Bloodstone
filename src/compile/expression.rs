//! Expressions, whose code depends on what their value is used for.

use super::field::load_place;
use super::label::Label;
use super::maths::Compared;
use super::{Compiled, Compiler, TooManyRegisters, row_width};
use crate::bytecode::{Instruction, MAX_REGISTERS, Register};
use crate::check::tree::{Expression, ExpressionId, ExpressionKind, Place, Root, relation};
use crate::parse::tree::{BinaryOperator, LogicalOperator, Step, UnaryOperator};
use crate::source::Span;
use crate::text::Joined;
use crate::types::{FunctionId, Type};

/// What the surroundings of an expression do with its value.
#[derive(Clone, Copy, Debug)]
pub(super) enum Use {
    Value,
    /// An argument, which has to stand in line with the others.
    Argument,
    /// A vector within another one, whose parts stand in line already.
    Nested,
    Nothing,
    /// The old value of a field, behind whose object it has to stand.
    Old,
    /// The element of an array that is only read. The field that does it has the code.
    Read,
    /// A constant that becomes a part of the instruction, not a value.
    Constant(i32),
    /// One of the numbers of `min`, `max` or `clamp`, but not the first.
    Compared(Compared),
    /// It is only asked whether it is true. If that is `when`, the code goes on
    /// at the label, otherwise behind the expression.
    Jump {
        when: bool,
        to: Label,
    },
    /// The value of a `?:` whose condition holds. The other value starts at
    /// the first label and ends at the second.
    Chosen {
        otherwise: Label,
        end: Label,
    },
}

impl Compiler<'_> {
    /// Compiles an expression with all its parts and returns where its value
    /// will be.
    pub(super) fn root(&mut self, root: Root, purpose: Use) -> Compiled<Register> {
        let body = self.body;
        let parts = root.first.0..=root.id.0;
        let expressions = body.expressions.get(parts.clone()).unwrap_or_default();
        self.set_use(root.id, purpose);
        // From the end, where each expression comes before its parts.
        let mut owned = Vec::new();
        self.changed.clear();
        for id in parts.clone().rev() {
            if let Some(expression) = body.expressions.get(id) {
                owned.extend(self.give_uses(ExpressionId(id), &expression.kind));
            }
        }
        for (id, expression) in parts.zip(expressions) {
            let id = ExpressionId(id);
            let labels = owned.pop_if(|(owner, ..)| *owner == id);
            let labels = labels.map(|(_, first, end)| (first, end));
            let place = self.expression(id, expression, labels)?;
            if let Some(entry) = self.places.get_mut(id.0) {
                *entry = place;
            }
        }
        Ok(self.place(root.id))
    }

    /// Tells the parts of an expression what it uses them for. Gives the labels
    /// that the expression itself has to bind, if it has any.
    fn give_uses(
        &mut self,
        id: ExpressionId,
        kind: &ExpressionKind,
    ) -> Option<(ExpressionId, Label, Label)> {
        let purpose = self.use_of(id);
        match *kind {
            ExpressionKind::Assign(place, _)
            | ExpressionKind::Change(place, ..)
            | ExpressionKind::Step(place, _) => match place {
                Place::Local(index, _) => {
                    self.changed.insert(self.variable(index).0, ExpressionId(0));
                }
                Place::Part { local, field, .. } => {
                    let start = self.body.start(id);
                    self.mark_changed(self.part_place(local, field), self.width(id), start);
                }
                Place::Field { named, .. } => self.set_use(named, Use::Old),
            },
            // The call that this is an argument of can set it.
            ExpressionKind::PlaceOf(local, field) if !self.is_place(local) => {
                self.can_change(id, local, field);
            }
            _ => {}
        }
        match *kind {
            ExpressionKind::Call(_, ref arguments)
            | ExpressionKind::CallVirtual(_, ref arguments)
            | ExpressionKind::QuatFunction(_, ref arguments)
            | ExpressionKind::TextFunction(_, ref arguments) => {
                for argument in arguments {
                    self.set_use(*argument, Use::Argument);
                }
                None
            }
            // A single argument can stay in its variable.
            ExpressionKind::ArrayFunction(_, ref arguments) if arguments.len() > 2 => {
                for argument in arguments.iter().skip(1) {
                    self.set_use(*argument, Use::Argument);
                }
                None
            }
            ExpressionKind::Field(holder, _)
                if !matches!(purpose, Use::Old) && self.element(holder).is_some() =>
            {
                self.set_use(holder, Use::Read);
                None
            }
            ExpressionKind::Vector(ref parts) => {
                self.line_up(parts);
                None
            }
            ExpressionKind::Extreme(..) | ExpressionKind::Clamp { .. } => {
                self.compare_parts(id, kind);
                None
            }
            ExpressionKind::Unary(UnaryOperator::LogicalNot, value) => {
                if let Use::Jump { when, to } = purpose {
                    self.set_use(value, Use::Jump { when: !when, to });
                }
                None
            }
            ExpressionKind::Logical(operator, left, right) => {
                let (settled, end) = (self.labels.create(), self.labels.create());
                // What the first part has to be so that the second is skipped.
                let settles = operator == LogicalOperator::Or;
                let skip = Use::Jump {
                    when: settles,
                    to: settled,
                };
                let (left_use, right_use) = match purpose {
                    Use::Jump { when, .. } if when == settles => (purpose, purpose),
                    Use::Jump { .. } => (skip, purpose),
                    _ => (skip, skip),
                };
                self.set_use(left, left_use);
                self.set_use(right, right_use);
                Some((id, settled, end))
            }
            ExpressionKind::Conditional(condition, then, _) => {
                let (otherwise, end) = (self.labels.create(), self.labels.create());
                let skip = Use::Jump {
                    when: false,
                    to: otherwise,
                };
                self.set_use(condition, skip);
                self.set_use(then, Use::Chosen { otherwise, end });
                Some((id, otherwise, end))
            }
            ExpressionKind::Binary(operator, _, right)
            | ExpressionKind::Change(_, operator, right) => {
                let constant = match self.body.expressions.get(right.0).map(|it| &it.kind) {
                    Some(&ExpressionKind::Integer(value)) => Some(value),
                    Some(&ExpressionKind::Unsigned(value)) => Some(value.cast_signed()),
                    Some(&ExpressionKind::Truth(value)) => Some(value.into()),
                    _ => None,
                };
                let added = match operator {
                    BinaryOperator::Add => constant,
                    BinaryOperator::Subtract => constant.map(i32::wrapping_neg),
                    _ => None,
                };
                if let Some(value) = added {
                    self.set_use(right, Use::Constant(value));
                }
                None
            }
            _ => None,
        }
    }

    /// Compiles the next expression and returns where its value will be.
    fn expression(
        &mut self,
        id: ExpressionId,
        expression: &Expression,
        labels: Option<(Label, Label)>,
    ) -> Compiled<Register> {
        let (span, purpose) = (expression.span, self.use_of(id));
        let place = match (&expression.kind, purpose, labels) {
            // It has no place.
            (_, Use::Constant(_) | Use::Read, _) => return Ok(Register(0)),
            // Its parts have done the jumps already.
            (ExpressionKind::Unary(UnaryOperator::LogicalNot, value), Use::Jump { .. }, _) => {
                return Ok(self.place(*value));
            }
            (ExpressionKind::Logical(_, _, right), Use::Jump { .. }, Some((settled, _))) => {
                self.bind(settled);
                return Ok(self.place(*right));
            }
            (ExpressionKind::Logical(operator, ..), _, Some((settled, end))) => {
                let to = self.take()?;
                let settles = i32::from(*operator == LogicalOperator::Or);
                let value = 1 - settles;
                self.add(Instruction::LoadInt { to, value }, span);
                self.jump(end, span);
                self.bind(settled);
                let value = settles;
                self.add(Instruction::LoadInt { to, value }, span);
                self.bind(end);
                to
            }
            (ExpressionKind::Conditional(_, _, otherwise), _, Some((_, end))) => {
                let to = self.on_top(self.place(*otherwise), self.width(*otherwise), span)?;
                self.bind(end);
                to
            }
            (&ExpressionKind::Binary(operator, left, right), Use::Jump { when, to }, _)
                if let Some(relation) = Relation::of(operator)
                    && !self.is_double(left)
                    && !self.is_vector(left)
                    && !self.is_text(left)
                    && !self.is_struct(left)
                    && !self.is_struct(right) =>
            {
                let is_unsigned = self.compare_unsigned(left, right);
                let (left, right) = self.operands(left, right);
                let relation = if when { relation } else { relation.opposite() };
                let jump = relation.jump(left, right);
                let jump = if is_unsigned { unsigned(jump) } else { jump };
                self.add_jump(jump, to, span);
                return Ok(left);
            }
            _ => self.value(id, expression)?,
        };
        let mut place = match (expression.result, expression.converted) {
            (Some(from), Some(needed)) => self.convert(place, from, needed, span)?,
            _ => place,
        };
        if let Use::Jump { when, to } = purpose {
            self.release(place);
            let when = when != self.drop_opposite(place);
            let (value, target) = (place, 0);
            let instruction = if when {
                Instruction::JumpIfNotZero { value, target }
            } else {
                Instruction::JumpIfZero { value, target }
            };
            self.add_jump(instruction, to, span);
            return Ok(place);
        }
        match purpose {
            // An argument has to be in line, but a variable is read only when
            // all arguments are evaluated.
            Use::Argument if self.is_local(place) => {
                let from = place;
                let width = self.width(id);
                place = self.take_row(width)?;
                self.waiting.push((place, from, width, span));
            }
            Use::Compared(it) => place = self.compared(id, place, it, span)?,
            Use::Chosen { otherwise, end } => {
                place = self.on_top(place, self.width(id), span)?;
                self.jump(end, span);
                self.bind(otherwise);
                // The other value goes to the same register.
                self.release(place);
            }
            _ => {}
        }
        Ok(place)
    }

    /// Compiles an expression that jumps nowhere.
    fn value(&mut self, id: ExpressionId, expression: &Expression) -> Compiled<Register> {
        let span = expression.span;
        let (to, instruction) = match expression.kind {
            ExpressionKind::Truth(value) => {
                let (to, value) = (self.take()?, value.into());
                (to, Instruction::LoadInt { to, value })
            }
            ExpressionKind::Integer(value) => {
                let to = self.take()?;
                (to, Instruction::LoadInt { to, value })
            }
            ExpressionKind::Unsigned(value) => {
                let (to, value) = (self.take()?, value.cast_signed());
                (to, Instruction::LoadInt { to, value })
            }
            ExpressionKind::Double(value) => {
                let to = self.take()?;
                (to, self.load_double(to, value))
            }
            ExpressionKind::Text(text) => {
                let to = self.take()?;
                (to, Instruction::LoadText { to, text })
            }
            ExpressionKind::Name(name) => {
                let to = self.take()?;
                (to, Instruction::LoadName { to, name })
            }
            ExpressionKind::Null => {
                let to = self.take()?;
                (to, Instruction::LoadInt { to, value: 0 })
            }
            ExpressionKind::New(class) => {
                let to = self.take()?;
                (to, Instruction::New { to, class })
            }
            ExpressionKind::Is(object, class) => {
                let object = self.place(object);
                self.release(object);
                let to = self.take()?;
                let instruction = match class {
                    Some(class) => Instruction::IsClass { to, object, class },
                    None => Instruction::LoadInt { to, value: 0 },
                };
                (to, instruction)
            }
            ExpressionKind::ClassName(object) => {
                let object = self.place(object);
                self.release(object);
                let to = self.take()?;
                (to, Instruction::ClassName { to, object })
            }
            ExpressionKind::Cast(object, class) => {
                let object = self.place(object);
                self.release(object);
                let to = self.take()?;
                (to, Instruction::Cast { to, object, class })
            }
            ExpressionKind::Local(index, offset) => return Ok(self.part_of(index, offset)),
            ExpressionKind::Vector(ref parts) => return self.vector(id, parts),
            ExpressionKind::QuatFunction(function, ref arguments) => {
                let from = arguments.first().map_or(Register(0), |it| self.place(*it));
                self.release(from);
                // The arguments come to stand here.
                let to = self.take_row(self.width(id))?;
                self.copy_waiting(to);
                let from = to;
                (to, Instruction::Quat { to, from, function })
            }
            ExpressionKind::TextFunction(function, ref arguments) if function.has_format() => {
                return self.format(function, arguments, span);
            }
            ExpressionKind::TextFunction(function, ref arguments) => {
                let from = arguments.first().map_or(Register(0), |it| self.place(*it));
                self.release(from);
                let to = self.take()?;
                self.copy_waiting(to);
                let (place, field, from) = (to, 0, to);
                if function.changes() {
                    // The place is needed again, behind the arguments.
                    self.take_row(function.width() - 1)?;
                    let place = self.take()?;
                    self.add(Instruction::Move { to: place, from }, span);
                    self.add(Instruction::LoadPlace { to, place, field }, span);
                    self.add(Instruction::Text { to, from, function }, span);
                    self.add(Instruction::StorePlace { place, field, from }, span);
                    self.release(to);
                    return Ok(to);
                }
                let first = arguments.first();
                let first = first.and_then(|it| self.body.expressions.get(it.0));
                if first.is_some_and(Expression::is_place) {
                    self.add(Instruction::LoadPlace { to, place, field }, span);
                }
                (to, Instruction::Text { to, from, function })
            }
            ExpressionKind::ArrayFunction(function, ref arguments) => {
                return self.array_function(function, arguments, span);
            }
            ExpressionKind::Element(array, index) => {
                let (array, index) = self.operands(array, index);
                let to = self.take()?;
                (to, Instruction::PlaceOfElement { to, array, index })
            }
            ExpressionKind::Rounded(value) => {
                let from = self.place(value);
                self.release(from);
                let to = self.take()?;
                (to, Instruction::DoubleToFloat { to, from })
            }
            ExpressionKind::VectorMethod(method, vector, argument) => {
                return self.vector_method(method, vector, argument, span);
            }
            ExpressionKind::Part(local, field) => {
                return self.part(id, local, field, span);
            }
            ExpressionKind::PlaceOf(local, field) => {
                return self.place_of_part(local, field, span);
            }
            ExpressionKind::PlaceOfField(holder, field) => {
                let object = self.place(holder);
                self.release(object);
                let (to, field, place) = (self.take()?, field.index, object);
                if self.is_struct(holder) {
                    (to, Instruction::MovePlace { to, place, field })
                } else {
                    (to, Instruction::PlaceOfField { to, object, field })
                }
            }
            ExpressionKind::Maths(function, value) => {
                let from = self.place(value);
                self.release(from);
                let to = self.take()?;
                (to, Instruction::Maths { to, from, function })
            }
            // Its last part has the result already.
            ExpressionKind::Extreme(_, ref values) => {
                return Ok(values.last().map_or(Register(0), |it| self.place(*it)));
            }
            ExpressionKind::Clamp { high, .. } => return Ok(self.place(high)),
            ExpressionKind::Abs(value) => {
                let from = self.place(value);
                self.release(from);
                let to = self.take()?;
                (to, Instruction::AbsInt { to, from })
            }
            ExpressionKind::Direction { y, x } => {
                let (y, x) = self.operands(y, x);
                let to = self.take()?;
                (to, Instruction::Direction { to, y, x })
            }
            ExpressionKind::Convert(value) => {
                let from = self.body.expressions.get(value.0).and_then(|it| it.result);
                return match (from, expression.result) {
                    (Some(from), Some(needed)) => {
                        self.convert(self.place(value), from, needed, span)
                    }
                    _ => Ok(self.place(value)),
                };
            }
            ExpressionKind::Owner(object) => return self.owner(object, span),
            ExpressionKind::Field(holder, field)
                if let Some(Type::Array(layout)) = field.result =>
            {
                return self.load_array(holder, field.index, layout, span);
            }
            ExpressionKind::Field(holder, _) if matches!(self.use_of(holder), Use::Read) => {
                return self.load_element(holder, expression.result, span);
            }
            ExpressionKind::Field(holder, field) => {
                let from = if matches!(self.use_of(id), Use::Old) {
                    self.owner(holder, span)?
                } else {
                    let from = self.place(holder);
                    self.release(from);
                    from
                };
                let width = self.width(id);
                let to = self.take_row(width)?;
                let (object, place, field) = (from, from, field.index);
                let has_object = expression.result.is_some_and(Type::is_object);
                let instruction = match (self.is_struct(holder), row_width(width)) {
                    (true, _) => load_place(to, place, field, has_object, width),
                    (false, Some(width)) => Instruction::LoadFields {
                        to,
                        object,
                        field,
                        width,
                    },
                    (false, None) if has_object => Instruction::LoadObject { to, object, field },
                    (false, None) => Instruction::LoadField { to, object, field },
                };
                (to, instruction)
            }
            ExpressionKind::Assign(Place::Field { object, field, .. }, value) => {
                return self.set_field(id, object, field, self.place(value), span);
            }
            ExpressionKind::Change(
                Place::Field {
                    object,
                    field,
                    named,
                },
                operator,
                value,
            ) => {
                let result = self.changed(expression, self.place(named), operator, value)?;
                return self.set_field(id, object, field, result, span);
            }
            ExpressionKind::Step(
                Place::Field {
                    object,
                    field,
                    named,
                },
                step,
            ) => {
                let old = self.place(named);
                let is_old_needed = !step.is_before && !matches!(self.use_of(id), Use::Nothing);
                let to = if is_old_needed { self.take()? } else { old };
                self.add_step(to, old, step, expression.result, span)?;
                self.store(object, field, to, span)?;
                return self.over(id, object, old, span);
            }
            ExpressionKind::Assign(Place::Local(index, offset), value) => {
                return self.set(id, self.part_of(index, offset), self.place(value), span);
            }
            ExpressionKind::Assign(Place::Part { local, field, .. }, value) => {
                let value = self.place(value);
                return self.set_part(id, local, field, value, span);
            }
            ExpressionKind::Change(
                Place::Part {
                    local,
                    field,
                    named,
                },
                operator,
                value,
            ) => {
                let result = self.changed(expression, self.place(named), operator, value)?;
                return self.set_part(id, local, field, result, span);
            }
            ExpressionKind::Step(
                Place::Part {
                    local,
                    field,
                    named,
                },
                step,
            ) => {
                let old = self.place(named);
                let is_old_needed = !step.is_before && !matches!(self.use_of(id), Use::Nothing);
                let kept = if is_old_needed {
                    self.on_top(old, 1, span)?
                } else {
                    self.release(old);
                    old
                };
                let result = self.take()?;
                self.add_step(result, old, step, expression.result, span)?;
                let value = self.set_part(id, local, field, result, span)?;
                return Ok(if is_old_needed { kept } else { value });
            }
            ExpressionKind::Unary(UnaryOperator::Plus, value) => return Ok(self.place(value)),
            ExpressionKind::Unary(UnaryOperator::Negate, value) if self.is_vector(value) => {
                let (from, width) = (self.place(value), self.width(id));
                self.release(from);
                let to = self.take_row(width)?;
                let width = row_width(width).unwrap_or_default();
                (to, Instruction::NegVector { to, from, width })
            }
            ExpressionKind::Unary(operator, value) => {
                let from = self.place(value);
                self.release(from);
                let to = self.take()?;
                let instruction = match operator {
                    UnaryOperator::Negate if self.is_double(value) => {
                        Instruction::NegDouble { to, from }
                    }
                    UnaryOperator::Negate => Instruction::NegInt { to, from },
                    UnaryOperator::BitNot => Instruction::NotInt { to, from },
                    UnaryOperator::LogicalNot | UnaryOperator::Plus => {
                        Instruction::IsZero { to, from }
                    }
                };
                (to, instruction)
            }
            ExpressionKind::Binary(BinaryOperator::Join, left, right) => {
                let [left_kind, right_kind] = [left, right].map(|it| self.joined(it));
                let (left, right) = self.operands(left, right);
                let to = self.take()?;
                let instruction = Instruction::JoinText {
                    to,
                    left,
                    left_kind,
                    right,
                    right_kind,
                };
                (to, instruction)
            }
            ExpressionKind::Binary(operator, left, right)
                if self.is_vector(left) || self.is_vector(right) =>
            {
                return self.vectors(id, operator, (left, right), span);
            }
            ExpressionKind::Binary(operator, left, right)
                if self.is_text(left)
                    && let Some(relation) = relation(operator) =>
            {
                let (left, right) = self.operands(left, right);
                let to = self.take()?;
                let instruction = Instruction::CompareText {
                    to,
                    left,
                    right,
                    relation,
                };
                (to, instruction)
            }
            ExpressionKind::Binary(operator, left, right) if self.is_double(left) => {
                let (left, right) = self.operands(left, right);
                let to = self.take()?;
                self.add_double(operator, to, left, right, span);
                return Ok(to);
            }
            ExpressionKind::Binary(operator, left, right)
                if self.is_struct(left) || self.is_struct(right) =>
            {
                let (left, right) = self.operands(left, right);
                let to = self.take()?;
                self.add(Instruction::EqualPlace { to, left, right }, span);
                if operator == BinaryOperator::Equal {
                    return Ok(to);
                }
                (to, Instruction::IsZero { to, from: to })
            }
            ExpressionKind::Binary(operator, left, right) => {
                let is_unsigned = match operator {
                    BinaryOperator::Divide | BinaryOperator::Remainder => {
                        expression.result == Some(Type::Uint)
                    }
                    BinaryOperator::ShiftRight => self.type_of(left) == Some(Type::Uint),
                    _ => self.compare_unsigned(left, right),
                };
                let from = self.place(left);
                let right = self.right(right);
                self.release(from);
                let to = self.take()?;
                (to, calculate(operator, to, from, right, is_unsigned))
            }
            ExpressionKind::Change(Place::Local(index, offset), operator, value) => {
                let variable = self.part_of(index, offset);
                let has_bits =
                    matches!(expression.result, Some(Type::Bool | Type::Int | Type::Uint));
                if has_bits && matches!(self.use_of(id), Use::Nothing) {
                    let right = self.right(value);
                    let is_unsigned = expression.result == Some(Type::Uint);
                    let sum = calculate(operator, variable, variable, right, is_unsigned);
                    self.add(sum, span);
                    return Ok(variable);
                }
                let result = self.changed(expression, variable, operator, value)?;
                return self.set(id, variable, result, span);
            }
            ExpressionKind::Step(Place::Local(index, offset), step) => {
                let variable = self.part_of(index, offset);
                // Before the variable, it gives the variable itself, which is
                // read later: `++x + x++` is 5 if `x` was 1.
                let place = if step.is_before || matches!(self.use_of(id), Use::Nothing) {
                    variable
                } else {
                    let to = self.take()?;
                    self.add(Instruction::Move { to, from: variable }, span);
                    to
                };
                self.add_step(variable, variable, step, expression.result, span)?;
                return Ok(place);
            }
            ExpressionKind::Call(function, ref arguments) => {
                return self.call(function, arguments, false, span);
            }
            ExpressionKind::CallVirtual(function, ref arguments) => {
                return self.call(function, arguments, true, span);
            }
            // Both always have labels.
            ExpressionKind::Logical(..) | ExpressionKind::Conditional(..) => return self.take(),
        };
        self.add(instruction, span);
        Ok(to)
    }

    /// What a value is that becomes a part of a text.
    fn joined(&self, id: ExpressionId) -> Joined {
        match self.body.expressions.get(id.0) {
            Some(Expression {
                kind: ExpressionKind::Binary(BinaryOperator::Join, ..),
                ..
            }) => Joined::NewText,
            Some(it) => it.result.map_or(Joined::Int, Type::joined),
            None => Joined::Int,
        }
    }

    /// The new value of a variable or field that something is calculated with.
    fn changed(
        &mut self,
        change: &Expression,
        old: Register,
        operator: BinaryOperator,
        value: ExpressionId,
    ) -> Compiled<Register> {
        let (result, span) = (change.result, change.span);
        let right = self.right(value);
        self.release(old);
        let to = self.take_row(result.map_or(1, Type::width))?;
        match (right, result) {
            (Right::Place(right), Some(Type::Double)) => {
                self.add_double(operator, to, old, right, span);
            }
            (Right::Place(right), Some(kind)) if kind.is_vector() => {
                let types = [result, self.type_of(value)];
                self.add_vectors(operator, to, (old, right), types, span);
            }
            _ => {
                let is_unsigned = result == Some(Type::Uint);
                self.add(calculate(operator, to, old, right, is_unsigned), span);
            }
        }
        Ok(to)
    }

    /// Adds the calculation of `++` or `--`.
    fn add_step(
        &mut self,
        to: Register,
        from: Register,
        step: Step,
        result: Option<Type>,
        span: Span,
    ) -> Compiled<()> {
        let value = if step.adds { 1 } else { -1 };
        let instruction = if result == Some(Type::Double) {
            let right = self.take()?;
            let one = self.load_double(right, value.into());
            self.add(one, span);
            self.release(right);
            let left = from;
            Instruction::AddDouble { to, left, right }
        } else {
            Instruction::AddConstantInt { to, from, value }
        };
        self.add(instruction, span);
        Ok(())
    }

    /// Removes the last instruction if it turns the truth of a value around, and
    /// tells whether it did.
    fn drop_opposite(&mut self, value: Register) -> bool {
        let opposite = Instruction::IsZero {
            to: value,
            from: value,
        };
        let is_opposite = self.code.instructions.last() == Some(&opposite)
            && !self.labels.leads_to(self.code.instructions.len());
        if is_opposite {
            self.code.instructions.pop();
            self.code.spans.pop();
        }
        is_opposite
    }

    /// Sets a variable to a value, which is also the value of expression `id`.
    pub(super) fn set(
        &mut self,
        id: ExpressionId,
        to: Register,
        from: Register,
        span: Span,
    ) -> Compiled<Register> {
        let width = self.width(id);
        if !matches!(self.use_of(id), Use::Nothing) || !self.redirect(from, to, width) {
            self.move_row(to, from, width, span);
        }
        Ok(from)
    }

    /// Gives a value another type.
    pub(super) fn convert(
        &mut self,
        from: Register,
        old: Type,
        needed: Type,
        span: Span,
    ) -> Compiled<Register> {
        let instruction: fn(Register, Register) -> Instruction = match (old, needed) {
            (
                Type::Int
                | Type::Uint
                | Type::String
                | Type::Name
                | Type::Object(_)
                | Type::Struct(_)
                | Type::Null,
                Type::Bool,
            ) => |to, from| Instruction::IsNotZero { to, from },
            (Type::String, Type::Name) => |to, from| Instruction::TextToName { to, from },
            (Type::Name, Type::String) => |to, from| Instruction::NameToText { to, from },
            (Type::Double, Type::Bool) => |to, from| Instruction::IsNotZeroDouble { to, from },
            (Type::Double, Type::Int) => |to, from| Instruction::DoubleToInt { to, from },
            (Type::Double, Type::Uint) => |to, from| Instruction::DoubleToUint { to, from },
            (Type::Uint, Type::Double) => |to, from| Instruction::UintToDouble { to, from },
            (Type::Int | Type::Bool, Type::Double) => {
                |to, from| Instruction::IntToDouble { to, from }
            }
            // The same bits
            _ => return Ok(from),
        };
        self.release(from);
        let to = self.take()?;
        self.add(instruction(to, from), span);
        Ok(to)
    }

    fn load_double(&mut self, to: Register, value: f64) -> Instruction {
        let index = u32::try_from(self.code.doubles.len()).unwrap_or(u32::MAX);
        self.code.doubles.push(value);
        Instruction::LoadDouble { to, index }
    }

    fn add_double(
        &mut self,
        operator: BinaryOperator,
        to: Register,
        left: Register,
        right: Register,
        span: Span,
    ) {
        let instruction = match operator {
            BinaryOperator::Add => Instruction::AddDouble { to, left, right },
            BinaryOperator::Subtract => Instruction::SubDouble { to, left, right },
            BinaryOperator::Multiply => Instruction::MulDouble { to, left, right },
            BinaryOperator::Divide => Instruction::DivDouble { to, left, right },
            BinaryOperator::Remainder => Instruction::RemDouble { to, left, right },
            BinaryOperator::Power => Instruction::PowDouble { to, left, right },
            BinaryOperator::Order => Instruction::OrderDouble { to, left, right },
            BinaryOperator::Like => Instruction::LikeDouble { to, left, right },
            BinaryOperator::Less | BinaryOperator::GreaterEqual => {
                Instruction::LessDouble { to, left, right }
            }
            BinaryOperator::LessEqual | BinaryOperator::Greater => {
                Instruction::LessEqualDouble { to, left, right }
            }
            // The check stage has refused those that need bits.
            _ => Instruction::EqualDouble { to, left, right },
        };
        self.add(instruction, span);
        // QUIRK(what-is-not-a-number-is-greater-than-everything): these are the
        // opposites of other comparisons, so all three hold for what is not a
        // number, such as the logarithm of -1. Seen in UZDoom 5.0.4.
        if matches!(
            operator,
            BinaryOperator::NotEqual | BinaryOperator::Greater | BinaryOperator::GreaterEqual
        ) {
            self.add(Instruction::IsZero { to, from: to }, span);
        }
    }

    /// Whether an expression gives a `double` to the one around it.
    fn is_double(&self, id: ExpressionId) -> bool {
        self.given(id) == Some(Type::Double)
    }

    /// Whether an expression gives a text to the one around it.
    fn is_text(&self, id: ExpressionId) -> bool {
        self.given(id) == Some(Type::String)
    }

    /// The type of what an expression gives to the one around it.
    fn given(&self, id: ExpressionId) -> Option<Type> {
        let expression = self.body.expressions.get(id.0)?;
        expression.converted.or(expression.result)
    }

    /// Whether an expression gives the place of a struct or element.
    pub(super) fn is_struct(&self, id: ExpressionId) -> bool {
        matches!(self.type_of(id), Some(Type::Struct(_))) || self.element(id).is_some()
    }

    /// How many registers the value of an expression takes. The type of a place is
    /// that of what lies there.
    pub(super) fn width(&self, id: ExpressionId) -> usize {
        let expression = self.body.expressions.get(id.0);
        expression.map_or(1, |it| match it.kind {
            ExpressionKind::PlaceOf(..) | ExpressionKind::PlaceOfField(..) => 1,
            _ => it.result.map_or(1, Type::width),
        })
    }

    pub(super) fn type_of(&self, id: ExpressionId) -> Option<Type> {
        self.body.expressions.get(id.0)?.result
    }

    /// Whether two whole numbers are compared without a sign.
    fn compare_unsigned(&self, left: ExpressionId, right: ExpressionId) -> bool {
        let types = [left, right].map(|it| self.type_of(it));
        types.contains(&Some(Type::Uint)) && types.iter().flatten().all(|it| it.is_whole())
    }

    fn call(
        &mut self,
        function: FunctionId,
        arguments: &[ExpressionId],
        is_virtual: bool,
        span: Span,
    ) -> Compiled<Register> {
        if let Some(first) = arguments.first() {
            self.release(self.place(*first));
        }
        let called = self.functions.get(function.index());
        let result = called.and_then(|it| it.signature.results.first());
        let first = self.take_row(result.map_or(1, |it| it.width()))?;
        self.copy_waiting(first);
        let results = called.map_or(0, |it| it.signature.results_width());
        let end = usize::from(first.0) + results;
        if end > MAX_REGISTERS {
            return Err(TooManyRegisters);
        }
        self.code.registers = self.code.registers.max(end);
        let slot = called.and_then(|it| it.slot).filter(|_| is_virtual);
        let instruction = match slot {
            Some(slot) => Instruction::CallVirtual {
                function,
                slot,
                first,
            },
            None if called.is_some_and(|it| it.body.is_none()) => {
                Instruction::CallNative { function, first }
            }
            None => Instruction::Call { function, first },
        };
        self.add(instruction, span);
        Ok(first)
    }

    /// The second part of a calculation, whose register is free afterwards.
    fn right(&mut self, id: ExpressionId) -> Right {
        if let Use::Constant(value) = self.use_of(id) {
            return Right::Added(value);
        }
        let place = self.place(id);
        self.release(place);
        Right::Place(place)
    }

    /// The places of two parts, whose registers are free afterwards.
    pub(super) fn operands(
        &mut self,
        left: ExpressionId,
        right: ExpressionId,
    ) -> (Register, Register) {
        let (left, right) = (self.place(left), self.place(right));
        self.release(right);
        self.release(left);
        (left, right)
    }

    /// Brings the last value to the first registers behind those still in use.
    pub(super) fn on_top(
        &mut self,
        from: Register,
        width: usize,
        span: Span,
    ) -> Compiled<Register> {
        self.release(from);
        let to = self.take_row(width)?;
        if from != to {
            self.move_row(to, from, width, span);
        }
        Ok(to)
    }

    /// Lets the last instruction set `to` instead of `from`, if it sets that
    /// and `from` is only a value in between.
    pub(super) fn redirect(&mut self, from: Register, to: Register, width: usize) -> bool {
        // Behind a `?:`, the last instruction sets only one of two values.
        if self.is_local(from) || self.labels.leads_to(self.code.instructions.len()) {
            return false;
        }
        let last = self.code.instructions.last_mut();
        // It can set a part of the value only.
        let last = last.filter(|it| it.result_width() == width);
        match last.and_then(Instruction::result_mut) {
            Some(result) if *result == from => {
                *result = to;
                true
            }
            _ => false,
        }
    }

    pub(super) fn place(&self, id: ExpressionId) -> Register {
        self.places.get(id.0).copied().unwrap_or(Register(0))
    }

    pub(super) fn use_of(&self, id: ExpressionId) -> Use {
        self.uses.get(id.0).copied().unwrap_or(Use::Value)
    }

    pub(super) fn set_use(&mut self, id: ExpressionId, purpose: Use) {
        if let Some(entry) = self.uses.get_mut(id.0) {
            *entry = purpose;
        }
    }
}

/// The second part of a calculation.
#[derive(Clone, Copy)]
enum Right {
    Place(Register),
    /// A constant to be added.
    Added(i32),
}

fn calculate(
    operator: BinaryOperator,
    to: Register,
    from: Register,
    right: Right,
    is_unsigned: bool,
) -> Instruction {
    match right {
        Right::Place(right) if is_unsigned => unsigned(binary(operator, to, from, right)),
        Right::Place(right) => binary(operator, to, from, right),
        Right::Added(value) => Instruction::AddConstantInt { to, from, value },
    }
}

/// The same instruction for `uint`. Most of them have no sign in any case.
const fn unsigned(instruction: Instruction) -> Instruction {
    match instruction {
        Instruction::DivInt { to, left, right } => Instruction::DivUint { to, left, right },
        Instruction::RemInt { to, left, right } => Instruction::RemUint { to, left, right },
        Instruction::ShrInt { to, left, right } => Instruction::ShrUnsignedInt { to, left, right },
        Instruction::OrderInt { to, left, right } => Instruction::OrderUint { to, left, right },
        Instruction::LessInt { to, left, right } => Instruction::LessUint { to, left, right },
        Instruction::LessEqualInt { to, left, right } => {
            Instruction::LessEqualUint { to, left, right }
        }
        Instruction::JumpIfLessInt {
            left,
            right,
            target,
        } => Instruction::JumpIfLessUint {
            left,
            right,
            target,
        },
        Instruction::JumpIfLessEqualInt {
            left,
            right,
            target,
        } => Instruction::JumpIfLessEqualUint {
            left,
            right,
            target,
        },
        _ => instruction,
    }
}

fn binary(operator: BinaryOperator, to: Register, left: Register, right: Register) -> Instruction {
    match operator {
        BinaryOperator::Add => Instruction::AddInt { to, left, right },
        BinaryOperator::Subtract => Instruction::SubInt { to, left, right },
        BinaryOperator::Multiply => Instruction::MulInt { to, left, right },
        BinaryOperator::Divide => Instruction::DivInt { to, left, right },
        BinaryOperator::Remainder => Instruction::RemInt { to, left, right },
        BinaryOperator::ShiftLeft => Instruction::ShlInt { to, left, right },
        BinaryOperator::ShiftRight => Instruction::ShrInt { to, left, right },
        BinaryOperator::ShiftRightUnsigned => Instruction::ShrUnsignedInt { to, left, right },
        BinaryOperator::BitAnd => Instruction::AndInt { to, left, right },
        BinaryOperator::BitOr => Instruction::OrInt { to, left, right },
        BinaryOperator::BitXor => Instruction::XorInt { to, left, right },
        BinaryOperator::Order => Instruction::OrderInt { to, left, right },
        // The check stage makes a `double` of what is left.
        BinaryOperator::Equal
        | BinaryOperator::Like
        | BinaryOperator::Power
        | BinaryOperator::Dot
        | BinaryOperator::Cross
        | BinaryOperator::Join => Instruction::EqualInt { to, left, right },
        BinaryOperator::NotEqual => Instruction::NotEqualInt { to, left, right },
        BinaryOperator::Less => Instruction::LessInt { to, left, right },
        BinaryOperator::LessEqual => Instruction::LessEqualInt { to, left, right },
        BinaryOperator::Greater => binary(BinaryOperator::Less, to, right, left),
        BinaryOperator::GreaterEqual => binary(BinaryOperator::LessEqual, to, right, left),
    }
}

/// How two numbers compare.
#[derive(Clone, Copy)]
enum Relation {
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

impl Relation {
    const fn of(operator: BinaryOperator) -> Option<Self> {
        Some(match operator {
            BinaryOperator::Equal => Self::Equal,
            BinaryOperator::NotEqual => Self::NotEqual,
            BinaryOperator::Less => Self::Less,
            BinaryOperator::LessEqual => Self::LessEqual,
            BinaryOperator::Greater => Self::Greater,
            BinaryOperator::GreaterEqual => Self::GreaterEqual,
            _ => return None,
        })
    }

    /// The relation that holds exactly if this one does not.
    const fn opposite(self) -> Self {
        match self {
            Self::Equal => Self::NotEqual,
            Self::NotEqual => Self::Equal,
            Self::Less => Self::GreaterEqual,
            Self::LessEqual => Self::Greater,
            Self::Greater => Self::LessEqual,
            Self::GreaterEqual => Self::Less,
        }
    }

    /// A jump for the case that the relation holds, without its target.
    const fn jump(self, left: Register, right: Register) -> Instruction {
        let target = 0;
        let (left, right) = match self {
            Self::Greater | Self::GreaterEqual => (right, left),
            _ => (left, right),
        };
        match self {
            Self::Equal => Instruction::JumpIfEqualInt {
                left,
                right,
                target,
            },
            Self::NotEqual => Instruction::JumpIfNotEqualInt {
                left,
                right,
                target,
            },
            Self::Less | Self::Greater => Instruction::JumpIfLessInt {
                left,
                right,
                target,
            },
            Self::LessEqual | Self::GreaterEqual => Instruction::JumpIfLessEqualInt {
                left,
                right,
                target,
            },
        }
    }
}
