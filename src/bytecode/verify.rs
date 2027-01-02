//! Proves, before anything runs, that the virtual machine can rely on the
//! bytecode. A failure is a fault in Bloodstone, never in a script.

use super::{Bytecode, Code, Function, Instruction, MAX_REGISTERS, Register, call_width};
use crate::text::Joined;
use crate::types::{ClassId, FunctionId, MAX_WIDTH, Signature};

impl Bytecode {
    /// Checks that every register, class and function exists, that calls and returns
    /// fit the functions, that jumps stay within them, and that no function runs
    /// past its end.
    ///
    /// Fails with the function and what is wrong with it.
    pub(crate) fn verify(&self) -> Result<(), (FunctionId, &'static str)> {
        if self.texts.first().is_some_and(|it| !it.is_empty()) {
            return Err((FunctionId::new(0), "the first text is not empty"));
        }
        for id in self.classes.iter().flat_map(|it| it.virtuals.iter()) {
            if self.function(*id).is_none() {
                return Err((*id, "a class has a function that does not exist"));
            }
        }
        for class in &self.classes {
            let mut fields = class.references.fields();
            if fields.any(|it| usize::from(it) >= class.fields) {
                return Err((FunctionId::new(0), "a class has a wrong field"));
            }
        }
        for layout in &*self.layouts {
            let mut fields = layout.references.fields();
            if layout.width == 0 || fields.any(|it| usize::from(it) >= layout.width) {
                return Err((FunctionId::new(0), "an array has a wrong layout"));
            }
        }
        let count = self.classes.len();
        for id in (0..count).map(ClassId::new) {
            // With one more than there are, a row that leads back to its start
            // is noticed.
            let row = self.lineage(id).take(count + 1);
            let (length, highest) = row.fold((0, 0), |(length, highest), it| {
                (length + 1, highest.max(it.index()))
            });
            if length > count || highest >= count {
                return Err((FunctionId::new(0), "a class has a wrong parent"));
            }
        }
        for (index, function) in self.functions.iter().enumerate() {
            let id = FunctionId::new(index);
            if let Some(code) = &function.code {
                self.verify_code(&function.signature, code)
                    .map_err(|problem| (id, problem))?;
            }
        }
        Ok(())
    }

    fn verify_code(&self, signature: &Signature, code: &Code) -> Result<(), &'static str> {
        if code.registers > MAX_REGISTERS || code.registers < signature.parameters_width() {
            return Err("the number of registers is wrong");
        }
        if code.spans.len() != code.instructions.len() {
            return Err("an instruction has no place in the script");
        }
        let exists = |register: Register| usize::from(register.0) < code.registers;
        // Whether there are registers for a value of that width.
        let row = |first: Register, width: u8| {
            let (first, width) = (usize::from(first.0), usize::from(width));
            (2..=MAX_WIDTH).contains(&width) && first + width <= code.registers
        };
        let leads = |target: u32| (target as usize) < code.instructions.len();
        for instruction in &code.instructions {
            let is_valid = match *instruction {
                Instruction::LoadInt { to, .. } => exists(to),
                Instruction::LoadDouble { to, index } => {
                    exists(to) && (index as usize) < code.doubles.len()
                }
                Instruction::JoinText {
                    to,
                    left,
                    left_kind,
                    right,
                    right_kind,
                } => {
                    let is_there = |first, kind| match kind {
                        Joined::Vector2 => row(first, 2),
                        Joined::Vector3 => row(first, 3),
                        Joined::Vector4 => row(first, 4),
                        _ => exists(first),
                    };
                    exists(to) && is_there(left, left_kind) && is_there(right, right_kind)
                }
                Instruction::Text { to, from, function } => {
                    let end = usize::from(from.0) + function.width();
                    // A second result goes behind the first one.
                    let results = function.results().len().max(1);
                    let last = usize::from(to.0) + results;
                    !function.has_format() && last <= code.registers && end <= code.registers
                }
                Instruction::Format { to, from, index } => {
                    let kinds = code.formats.get(index as usize);
                    let width = kinds.map(|it| it.iter().map(|it| it.width()).sum::<usize>());
                    let end = width.map(|it| usize::from(from.0) + 1 + it);
                    exists(to) && end.is_some_and(|it| it <= code.registers)
                }
                Instruction::LoadText { to, text } => exists(to) && text.index() < self.texts.len(),
                Instruction::LoadName { to, name } => {
                    let is_there = |it| self.names.text(it).is_some();
                    exists(to) && name.id().is_none_or(is_there)
                }
                Instruction::MoveRow { to, from, width }
                | Instruction::NegVector { to, from, width } => row(to, width) && row(from, width),
                Instruction::AddVector {
                    to,
                    left,
                    right,
                    width,
                }
                | Instruction::SubVector {
                    to,
                    left,
                    right,
                    width,
                } => row(to, width) && row(left, width) && row(right, width),
                Instruction::ScaleVector {
                    to,
                    from,
                    by,
                    width,
                }
                | Instruction::DivideVector {
                    to,
                    from,
                    by,
                    width,
                } => row(to, width) && row(from, width) && exists(by),
                Instruction::Dot {
                    to,
                    left,
                    right,
                    width,
                }
                | Instruction::EqualVector {
                    to,
                    left,
                    right,
                    width,
                }
                | Instruction::LikeVector {
                    to,
                    left,
                    right,
                    width,
                } => exists(to) && row(left, width) && row(right, width),
                Instruction::Cross { to, left, right } => {
                    row(to, 3) && row(left, 3) && row(right, 3)
                }
                Instruction::MulQuat { to, left, right } => {
                    row(to, 4) && row(left, 4) && row(right, 4)
                }
                Instruction::TurnVector { to, quat, vector } => {
                    row(to, 3) && row(quat, 4) && row(vector, 3)
                }
                Instruction::Quat { to, from, function } => {
                    let end = usize::from(from.0) + function.width();
                    row(to, 4) && end <= code.registers
                }
                Instruction::Move { to, from }
                | Instruction::NegDouble { to, from }
                | Instruction::Maths { to, from, .. }
                | Instruction::AbsInt { to, from }
                | Instruction::IntToDouble { to, from }
                | Instruction::DoubleToInt { to, from }
                | Instruction::UintToDouble { to, from }
                | Instruction::DoubleToUint { to, from }
                | Instruction::IsNotZeroDouble { to, from }
                | Instruction::DoubleToFloat { to, from }
                | Instruction::AddConstantInt { to, from, .. }
                | Instruction::PlaceOfRegister { to, from }
                | Instruction::TextToName { to, from }
                | Instruction::NameToText { to, from }
                | Instruction::NegInt { to, from }
                | Instruction::NotInt { to, from }
                | Instruction::IsZero { to, from }
                | Instruction::IsNotZero { to, from } => exists(to) && exists(from),
                Instruction::AddInt { to, left, right }
                | Instruction::SubInt { to, left, right }
                | Instruction::AddDouble { to, left, right }
                | Instruction::SubDouble { to, left, right }
                | Instruction::MulDouble { to, left, right }
                | Instruction::DivDouble { to, left, right }
                | Instruction::RemDouble { to, left, right }
                | Instruction::PowDouble { to, left, right }
                | Instruction::ExtremeInt {
                    to, left, right, ..
                }
                | Instruction::ExtremeUint {
                    to, left, right, ..
                }
                | Instruction::ExtremeDouble {
                    to, left, right, ..
                }
                | Instruction::Direction {
                    to,
                    y: left,
                    x: right,
                }
                | Instruction::EqualDouble { to, left, right }
                | Instruction::LikeDouble { to, left, right }
                | Instruction::LessDouble { to, left, right }
                | Instruction::LessEqualDouble { to, left, right }
                | Instruction::OrderDouble { to, left, right }
                | Instruction::MulInt { to, left, right }
                | Instruction::DivInt { to, left, right }
                | Instruction::RemInt { to, left, right }
                | Instruction::ShlInt { to, left, right }
                | Instruction::ShrInt { to, left, right }
                | Instruction::ShrUnsignedInt { to, left, right }
                | Instruction::AndInt { to, left, right }
                | Instruction::OrInt { to, left, right }
                | Instruction::XorInt { to, left, right }
                | Instruction::OrderInt { to, left, right }
                | Instruction::EqualInt { to, left, right }
                | Instruction::EqualPlace { to, left, right }
                | Instruction::CompareText {
                    to, left, right, ..
                }
                | Instruction::NotEqualInt { to, left, right }
                | Instruction::LessInt { to, left, right }
                | Instruction::DivUint { to, left, right }
                | Instruction::RemUint { to, left, right }
                | Instruction::OrderUint { to, left, right }
                | Instruction::LessUint { to, left, right }
                | Instruction::LessEqualUint { to, left, right }
                | Instruction::LessEqualInt { to, left, right } => {
                    exists(to) && exists(left) && exists(right)
                }
                Instruction::New { to, class } => exists(to) && class.index() < self.classes.len(),
                Instruction::IsClass { to, object, class }
                | Instruction::Cast { to, object, class } => {
                    exists(to) && exists(object) && class.index() < self.classes.len()
                }
                // Whether the object has the field is asked while running.
                Instruction::ClassName { to, object }
                | Instruction::LoadField { to, object, .. }
                | Instruction::LoadObject { to, object, .. }
                | Instruction::PlaceOfField { to, object, .. } => exists(to) && exists(object),
                Instruction::StoreField { object, from, .. } => exists(object) && exists(from),
                Instruction::LoadFields {
                    to, object, width, ..
                } => row(to, width) && exists(object),
                Instruction::StoreFields {
                    object,
                    from,
                    width,
                    ..
                } => exists(object) && row(from, width),
                // The same goes for places.
                Instruction::LoadPlaces {
                    to, place, width, ..
                } => row(to, width) && exists(place),
                Instruction::StorePlaces {
                    place, from, width, ..
                } => exists(place) && row(from, width),
                Instruction::MovePlace { to, place, .. }
                | Instruction::LoadPlace { to, place, .. }
                | Instruction::LoadPlaceObject { to, place, .. } => exists(to) && exists(place),
                Instruction::StorePlace { place, from, .. } => exists(place) && exists(from),
                Instruction::CheckPlace { place } => exists(place),
                Instruction::Jump { target } => leads(target),
                Instruction::Switch { value, index } => {
                    let cases = code.switches.get(index as usize);
                    exists(value)
                        && cases.is_some_and(|it| {
                            leads(it.otherwise)
                                && it.targets.iter().all(|(_, target)| leads(*target))
                                && it.targets.is_sorted_by(|a, b| a.0 < b.0)
                        })
                }
                Instruction::JumpIfZero { value, target }
                | Instruction::JumpIfNotZero { value, target } => exists(value) && leads(target),
                Instruction::JumpIfEqualInt {
                    left,
                    right,
                    target,
                }
                | Instruction::JumpIfNotEqualInt {
                    left,
                    right,
                    target,
                }
                | Instruction::JumpIfLessInt {
                    left,
                    right,
                    target,
                }
                | Instruction::JumpIfLessUint {
                    left,
                    right,
                    target,
                }
                | Instruction::JumpIfLessEqualUint {
                    left,
                    right,
                    target,
                }
                | Instruction::JumpIfLessEqualInt {
                    left,
                    right,
                    target,
                } => exists(left) && exists(right) && leads(target),
                Instruction::Call { function, first } => {
                    let called = self.function(function).filter(|it| it.code.is_some());
                    fits(called, first, code.registers)
                }
                Instruction::CallVirtual {
                    function, first, ..
                } => fits(self.function(function), first, code.registers),
                Instruction::CallNative { function, first } => {
                    let called = self.function(function).filter(|it| it.is_native());
                    fits(called, first, code.registers)
                }
                Instruction::OpenArray { to, layout } => {
                    exists(to) && layout.index() < self.layouts.len()
                }
                Instruction::LoadArray {
                    to, object, layout, ..
                }
                | Instruction::LoadPlaceArray {
                    to,
                    place: object,
                    layout,
                    ..
                } => exists(to) && exists(object) && layout.index() < self.layouts.len(),
                Instruction::LoadElement { to, array, index }
                | Instruction::LoadElementObject { to, array, index }
                | Instruction::PlaceOfElement { to, array, index } => {
                    exists(to) && exists(array) && exists(index)
                }
                Instruction::Array {
                    to,
                    array,
                    from,
                    function,
                } => {
                    let end = usize::from(from.0) + function.parameters().len();
                    exists(to) && exists(array) && end <= code.registers
                }
                Instruction::Return => signature.results.is_empty(),
                Instruction::ReturnValue { from } => signature.results_width() == 1 && exists(from),
                Instruction::ReturnValues { first, count } => {
                    let (first, count) = (usize::from(first.0), usize::from(count));
                    signature.results_width() == count && first + count <= code.registers
                }
            };
            if !is_valid {
                return Err("an instruction names what does not exist or fit");
            }
        }
        match code.instructions.last() {
            Some(
                Instruction::Return
                | Instruction::ReturnValue { .. }
                | Instruction::ReturnValues { .. }
                | Instruction::Jump { .. }
                | Instruction::Switch { .. },
            ) => Ok(()),
            _ => Err("the last instruction does not leave the function"),
        }
    }
}

/// Whether the arguments and the results of a call lie within the registers of
/// the caller. `called` is missing if the function is, or is of another kind.
fn fits(called: Option<&Function>, first: Register, registers: usize) -> bool {
    let first = usize::from(first.0);
    called.is_some_and(|it| first + call_width(&it.signature) <= registers)
}
