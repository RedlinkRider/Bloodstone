//! Bytecode as text, for people. Nothing reads it back.

use std::fmt::{self, Write};

use super::{Bytecode, Code, Function, Instruction, Register};
use crate::error::{shortened, shown_place};
use crate::maths::BuiltIn;
use crate::source::Sources;
use crate::text::{Joined, TextRelation};
use crate::types::{FunctionId, Type};

impl Bytecode {
    /// Writes one function with its instructions, or `native` if it has none.
    /// The same script always gives the same text.
    pub(crate) fn list(
        &self,
        function: &Function,
        sources: &Sources,
        out: &mut impl Write,
    ) -> fmt::Result {
        let word = match &function.code {
            Some(_) => "",
            None if function.is_abstract => "abstract ",
            None => "native ",
        };
        let result = self.result_names(&function.signature);
        write!(out, "{word}{result} {}.{}(", function.class, function.name)?;
        for (index, parameter) in function.signature.parameters.iter().enumerate() {
            let separator = if index == 0 { "" } else { ", " };
            write!(
                out,
                "{separator}{} r{index}",
                self.parameter_name(*parameter)
            )?;
        }
        if function.signature.has_format {
            write!(out, ", ...")?;
        }
        writeln!(out, ")")?;
        let Some(code) = &function.code else {
            return Ok(());
        };
        let places: Vec<_> = code
            .spans
            .iter()
            .map(|span| {
                let (file, line) = sources.locate(*span);
                shown_place(file, line)
            })
            .collect();
        let width = places.iter().map(|it| it.chars().count()).max();
        let width = width.unwrap_or_default();
        let lines = code.instructions.iter().zip(&places);
        for (index, (instruction, place)) in lines.enumerate() {
            write!(out, "{index:>4}  {place:<width$}  ")?;
            self.instruction(code, *instruction, out)?;
        }
        Ok(())
    }

    fn instruction(
        &self,
        code: &Code,
        instruction: Instruction,
        out: &mut impl Write,
    ) -> fmt::Result {
        match instruction {
            Instruction::LoadInt { to, value } => writeln!(out, "load.int  r{} = {value}", to.0),
            Instruction::Move { to, from } => writeln!(out, "move      r{} = r{}", to.0, from.0),
            Instruction::AddInt { to, left, right } => {
                writeln!(out, "add.int   r{} = r{} + r{}", to.0, left.0, right.0)
            }
            Instruction::AddConstantInt { to, from, value } => {
                let sign = if value < 0 { '-' } else { '+' };
                let value = value.unsigned_abs();
                writeln!(out, "add.int   r{} = r{} {sign} {value}", to.0, from.0)
            }
            Instruction::SubInt { to, left, right } => {
                writeln!(out, "sub.int   r{} = r{} - r{}", to.0, left.0, right.0)
            }
            Instruction::MulInt { to, left, right } => {
                writeln!(out, "mul.int   r{} = r{} * r{}", to.0, left.0, right.0)
            }
            Instruction::DivInt { to, left, right } => {
                writeln!(out, "div.int   r{} = r{} / r{}", to.0, left.0, right.0)
            }
            Instruction::RemInt { to, left, right } => {
                writeln!(out, "rem.int   r{} = r{} % r{}", to.0, left.0, right.0)
            }
            Instruction::ShlInt { to, left, right } => {
                writeln!(out, "shl.int   r{} = r{} << r{}", to.0, left.0, right.0)
            }
            Instruction::ShrInt { to, left, right } => {
                writeln!(out, "shr.int   r{} = r{} >> r{}", to.0, left.0, right.0)
            }
            Instruction::ShrUnsignedInt { to, left, right } => {
                writeln!(out, "shr.int   r{} = r{} >>> r{}", to.0, left.0, right.0)
            }
            Instruction::AndInt { to, left, right } => {
                writeln!(out, "and.int   r{} = r{} & r{}", to.0, left.0, right.0)
            }
            Instruction::OrInt { to, left, right } => {
                writeln!(out, "or.int    r{} = r{} | r{}", to.0, left.0, right.0)
            }
            Instruction::XorInt { to, left, right } => {
                writeln!(out, "xor.int   r{} = r{} ^ r{}", to.0, left.0, right.0)
            }
            Instruction::OrderInt { to, left, right } => {
                writeln!(out, "order.int r{} = r{} <>= r{}", to.0, left.0, right.0)
            }
            Instruction::NegInt { to, from } => writeln!(out, "neg.int   r{} = -r{}", to.0, from.0),
            Instruction::NotInt { to, from } => writeln!(out, "not.int   r{} = ~r{}", to.0, from.0),
            Instruction::EqualInt { to, left, right } => {
                writeln!(out, "equal.int r{} = r{} == r{}", to.0, left.0, right.0)
            }
            Instruction::NotEqualInt { to, left, right } => {
                writeln!(out, "equal.int r{} = r{} != r{}", to.0, left.0, right.0)
            }
            Instruction::LessInt { to, left, right } => {
                writeln!(out, "less.int  r{} = r{} < r{}", to.0, left.0, right.0)
            }
            Instruction::LessEqualInt { to, left, right } => {
                writeln!(out, "less.int  r{} = r{} <= r{}", to.0, left.0, right.0)
            }
            Instruction::DivUint { to, left, right } => {
                writeln!(out, "div.uint  r{} = r{} / r{}", to.0, left.0, right.0)
            }
            Instruction::RemUint { to, left, right } => {
                writeln!(out, "rem.uint  r{} = r{} % r{}", to.0, left.0, right.0)
            }
            Instruction::OrderUint { to, left, right } => {
                writeln!(out, "ord.uint  r{} = r{} <>= r{}", to.0, left.0, right.0)
            }
            Instruction::LessUint { to, left, right } => {
                writeln!(out, "less.uint r{} = r{} < r{}", to.0, left.0, right.0)
            }
            Instruction::LessEqualUint { to, left, right } => {
                writeln!(out, "less.uint r{} = r{} <= r{}", to.0, left.0, right.0)
            }
            Instruction::IsZero { to, from } => writeln!(out, "not       r{} = !r{}", to.0, from.0),
            Instruction::IsNotZero { to, from } => {
                writeln!(out, "bool      r{} = r{} != 0", to.0, from.0)
            }
            Instruction::LoadText { to, text } => {
                let text = self.texts.get(text.index());
                let text = String::from_utf8_lossy(text.map(|it| &**it).unwrap_or_default());
                writeln!(out, "load.text r{} = \"{}\"", to.0, shortened(&text))
            }
            Instruction::LoadName { to, name } => {
                let name = String::from_utf8_lossy(self.names.spelling(name));
                writeln!(out, "load.name r{} = '{}'", to.0, shortened(&name))
            }
            Instruction::TextToName { to, from } => {
                writeln!(out, "to.name   r{} = r{}", to.0, from.0)
            }
            Instruction::NameToText { to, from } => {
                writeln!(out, "to.text   r{} = r{}", to.0, from.0)
            }
            Instruction::CompareText {
                to,
                left,
                right,
                relation,
            } => {
                let sign = match relation {
                    TextRelation::Equal => "==",
                    TextRelation::NotEqual => "!=",
                    TextRelation::Like => "~==",
                    TextRelation::Less => "<",
                    TextRelation::LessEqual => "<=",
                    TextRelation::Greater => ">",
                    TextRelation::GreaterEqual => ">=",
                };
                writeln!(out, "comp.text r{} = r{} {sign} r{}", to.0, left.0, right.0)
            }
            Instruction::JoinText {
                to,
                left,
                left_kind,
                right,
                right_kind,
            } => {
                let (left, right) = (joined(left, left_kind), joined(right, right_kind));
                writeln!(out, "join.text r{} = {left} .. {right}", to.0)
            }
            Instruction::Text { to, from, function } => {
                let name = function.name();
                writeln!(out, "text      r{} = {name} r{}", to.0, from.0)
            }
            Instruction::Format { to, from, index } => {
                write!(out, "format    r{} = r{}", to.0, from.0)?;
                let Some(kinds) = code.formats.get(index as usize) else {
                    return writeln!(out, " with missing values");
                };
                let mut next = usize::from(from.0) + 1;
                for kind in kinds {
                    let value = Register(u8::try_from(next).unwrap_or(u8::MAX));
                    write!(out, ", {}", joined(value, *kind))?;
                    next += kind.width();
                }
                writeln!(out)
            }
            Instruction::LoadDouble { to, index } => {
                let value = code.doubles.get(index as usize).copied();
                writeln!(out, "load.dbl  r{} = {:?}", to.0, value.unwrap_or(f64::NAN))
            }
            Instruction::AddDouble { to, left, right } => {
                writeln!(out, "add.dbl   r{} = r{} + r{}", to.0, left.0, right.0)
            }
            Instruction::SubDouble { to, left, right } => {
                writeln!(out, "sub.dbl   r{} = r{} - r{}", to.0, left.0, right.0)
            }
            Instruction::MulDouble { to, left, right } => {
                writeln!(out, "mul.dbl   r{} = r{} * r{}", to.0, left.0, right.0)
            }
            Instruction::DivDouble { to, left, right } => {
                writeln!(out, "div.dbl   r{} = r{} / r{}", to.0, left.0, right.0)
            }
            Instruction::RemDouble { to, left, right } => {
                writeln!(out, "rem.dbl   r{} = r{} % r{}", to.0, left.0, right.0)
            }
            Instruction::PowDouble { to, left, right } => {
                writeln!(out, "pow.dbl   r{} = r{} ** r{}", to.0, left.0, right.0)
            }
            Instruction::EqualDouble { to, left, right } => {
                writeln!(out, "equal.dbl r{} = r{} == r{}", to.0, left.0, right.0)
            }
            Instruction::LikeDouble { to, left, right } => {
                writeln!(out, "like.dbl  r{} = r{} ~== r{}", to.0, left.0, right.0)
            }
            Instruction::LessDouble { to, left, right } => {
                writeln!(out, "less.dbl  r{} = r{} < r{}", to.0, left.0, right.0)
            }
            Instruction::LessEqualDouble { to, left, right } => {
                writeln!(out, "less.dbl  r{} = r{} <= r{}", to.0, left.0, right.0)
            }
            Instruction::OrderDouble { to, left, right } => {
                writeln!(out, "order.dbl r{} = r{} <>= r{}", to.0, left.0, right.0)
            }
            Instruction::NegDouble { to, from } => {
                writeln!(out, "neg.dbl   r{} = -r{}", to.0, from.0)
            }
            Instruction::AddVector {
                to,
                left,
                right,
                width,
            } => {
                writeln!(
                    out,
                    "add.{width}     r{} = r{} + r{}",
                    to.0, left.0, right.0
                )
            }
            Instruction::SubVector {
                to,
                left,
                right,
                width,
            } => {
                writeln!(
                    out,
                    "sub.{width}     r{} = r{} - r{}",
                    to.0, left.0, right.0
                )
            }
            Instruction::ScaleVector {
                to,
                from,
                by,
                width,
            } => {
                writeln!(out, "scale.{width}   r{} = r{} * r{}", to.0, from.0, by.0)
            }
            Instruction::DivideVector {
                to,
                from,
                by,
                width,
            } => {
                writeln!(out, "div.{width}     r{} = r{} / r{}", to.0, from.0, by.0)
            }
            Instruction::Dot {
                to,
                left,
                right,
                width,
            } => {
                writeln!(
                    out,
                    "dot.{width}     r{} = r{} dot r{}",
                    to.0, left.0, right.0
                )
            }
            Instruction::EqualVector {
                to,
                left,
                right,
                width,
            } => {
                writeln!(
                    out,
                    "equal.{width}   r{} = r{} == r{}",
                    to.0, left.0, right.0
                )
            }
            Instruction::LikeVector {
                to,
                left,
                right,
                width,
            } => {
                writeln!(
                    out,
                    "like.{width}    r{} = r{} ~== r{}",
                    to.0, left.0, right.0
                )
            }
            Instruction::NegVector { to, from, width } => {
                writeln!(out, "neg.{width}     r{} = -r{}", to.0, from.0)
            }
            Instruction::Cross { to, left, right } => {
                writeln!(out, "cross     r{} = r{} cross r{}", to.0, left.0, right.0)
            }
            Instruction::MulQuat { to, left, right } => {
                writeln!(out, "quat      r{} = r{} * r{}", to.0, left.0, right.0)
            }
            Instruction::TurnVector { to, quat, vector } => {
                writeln!(out, "turn      r{} = r{} * r{}", to.0, quat.0, vector.0)
            }
            Instruction::Quat { to, from, function } => {
                let name = function.name();
                writeln!(out, "quat      r{} = {name} r{}", to.0, from.0)
            }
            Instruction::Maths { to, from, function } => {
                writeln!(out, "maths     r{} = {} r{}", to.0, function.name(), from.0)
            }
            Instruction::ExtremeInt {
                to,
                left,
                right,
                which,
            } => {
                let name = BuiltIn::Extreme(which).name();
                writeln!(out, "{name}.int   r{} = r{}, r{}", to.0, left.0, right.0)
            }
            Instruction::ExtremeUint {
                to,
                left,
                right,
                which,
            } => {
                let name = BuiltIn::Extreme(which).name();
                writeln!(out, "{name}.uint  r{} = r{}, r{}", to.0, left.0, right.0)
            }
            Instruction::ExtremeDouble {
                to,
                left,
                right,
                which,
            } => {
                let name = BuiltIn::Extreme(which).name();
                writeln!(out, "{name}.dbl   r{} = r{}, r{}", to.0, left.0, right.0)
            }
            Instruction::AbsInt { to, from } => writeln!(out, "abs.int   r{} = r{}", to.0, from.0),
            Instruction::Direction { to, y, x } => {
                writeln!(out, "atan2     r{} = r{}, r{}", to.0, y.0, x.0)
            }
            Instruction::IntToDouble { to, from } => {
                writeln!(out, "to.dbl    r{} = int r{}", to.0, from.0)
            }
            Instruction::DoubleToInt { to, from } => {
                writeln!(out, "to.int    r{} = double r{}", to.0, from.0)
            }
            Instruction::UintToDouble { to, from } => {
                writeln!(out, "to.dbl    r{} = uint r{}", to.0, from.0)
            }
            Instruction::DoubleToUint { to, from } => {
                writeln!(out, "to.uint   r{} = double r{}", to.0, from.0)
            }
            Instruction::IsNotZeroDouble { to, from } => {
                writeln!(out, "bool.dbl  r{} = r{} != 0", to.0, from.0)
            }
            Instruction::Jump { target } => writeln!(out, "jump      {target}"),
            Instruction::JumpIfZero { value, target } => {
                writeln!(out, "jump      {target} if !r{}", value.0)
            }
            Instruction::JumpIfNotZero { value, target } => {
                writeln!(out, "jump      {target} if r{}", value.0)
            }
            Instruction::JumpIfEqualInt {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.int  {target} if r{} == r{}", left.0, right.0)
            }
            Instruction::JumpIfNotEqualInt {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.int  {target} if r{} != r{}", left.0, right.0)
            }
            Instruction::JumpIfLessInt {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.int  {target} if r{} < r{}", left.0, right.0)
            }
            Instruction::JumpIfLessEqualInt {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.int  {target} if r{} <= r{}", left.0, right.0)
            }
            Instruction::JumpIfLessUint {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.uint {target} if r{} < r{}", left.0, right.0)
            }
            Instruction::JumpIfLessEqualUint {
                left,
                right,
                target,
            } => {
                writeln!(out, "jump.uint {target} if r{} <= r{}", left.0, right.0)
            }
            Instruction::DoubleToFloat { to, from } => {
                writeln!(out, "to.float  r{} = r{}", to.0, from.0)
            }
            Instruction::New { to, class } => {
                let class = self.type_name(Type::Object(class));
                writeln!(out, "new       r{} = {class}", to.0)
            }
            Instruction::IsClass { to, object, class } => {
                let class = self.type_name(Type::Object(class));
                writeln!(out, "is        r{} = r{} is {class}", to.0, object.0)
            }
            Instruction::ClassName { to, object } => {
                writeln!(out, "classname r{} = r{}", to.0, object.0)
            }
            Instruction::Cast { to, object, class } => {
                let class = self.type_name(Type::Object(class));
                writeln!(out, "cast      r{} = {class}(r{})", to.0, object.0)
            }
            Instruction::LoadField { to, object, field } => {
                writeln!(out, "load      r{} = r{}[{field}]", to.0, object.0)
            }
            Instruction::LoadObject { to, object, field } => {
                writeln!(out, "load.obj  r{} = r{}[{field}]", to.0, object.0)
            }
            Instruction::StoreField {
                object,
                field,
                from,
            } => {
                writeln!(out, "store     r{}[{field}] = r{}", object.0, from.0)
            }
            Instruction::MoveRow { to, from, width } => {
                writeln!(out, "move.{width}    r{} = r{}", to.0, from.0)
            }
            Instruction::LoadFields {
                to,
                object,
                field,
                width,
            } => {
                writeln!(out, "load.{width}    r{} = r{}[{field}]", to.0, object.0)
            }
            Instruction::StoreFields {
                object,
                field,
                from,
                width,
            } => {
                writeln!(out, "store.{width}   r{}[{field}] = r{}", object.0, from.0)
            }
            Instruction::LoadPlaces {
                to,
                place,
                field,
                width,
            } => {
                writeln!(out, "load.{width}    r{} = @r{}[{field}]", to.0, place.0)
            }
            Instruction::StorePlaces {
                place,
                field,
                from,
                width,
            } => {
                writeln!(out, "store.{width}   @r{}[{field}] = r{}", place.0, from.0)
            }
            Instruction::PlaceOfRegister { to, from } => {
                writeln!(out, "place     r{} = &r{}", to.0, from.0)
            }
            Instruction::PlaceOfField { to, object, field } => {
                writeln!(out, "place     r{} = &r{}[{field}]", to.0, object.0)
            }
            // `@r0[3]` lies 3 values behind the place that `r0` holds.
            Instruction::MovePlace { to, place, field } => {
                writeln!(out, "place.at  r{} = &@r{}[{field}]", to.0, place.0)
            }
            Instruction::LoadPlace { to, place, field } => {
                writeln!(out, "load.at   r{} = @r{}[{field}]", to.0, place.0)
            }
            Instruction::OpenArray { to, layout } => {
                writeln!(out, "array     r{}, layout {}", to.0, layout.0)
            }
            Instruction::LoadArray {
                to,
                object,
                field,
                layout,
            } => {
                writeln!(
                    out,
                    "load.arr  r{} = r{}[{field}], layout {}",
                    to.0, object.0, layout.0
                )
            }
            Instruction::LoadPlaceArray {
                to,
                place,
                field,
                layout,
            } => {
                writeln!(
                    out,
                    "arr.at    r{} = @r{}[{field}], layout {}",
                    to.0, place.0, layout.0
                )
            }
            Instruction::LoadElement { to, array, index } => {
                writeln!(out, "load.elem r{} = r{}[r{}]", to.0, array.0, index.0)
            }
            Instruction::LoadElementObject { to, array, index } => {
                writeln!(out, "obj.elem  r{} = r{}[r{}]", to.0, array.0, index.0)
            }
            Instruction::PlaceOfElement { to, array, index } => {
                writeln!(out, "place     r{} = @r{}[r{}]", to.0, array.0, index.0)
            }
            Instruction::Array {
                to,
                array,
                from,
                function,
            } => {
                write!(out, "array     ")?;
                if function.has_result() {
                    write!(out, "r{} = ", to.0)?;
                }
                write!(out, "{} r{}", function.name(), array.0)?;
                for index in (from.0..).take(function.parameters().len()) {
                    write!(out, ", r{index}")?;
                }
                writeln!(out)
            }
            Instruction::LoadPlaceObject { to, place, field } => {
                writeln!(out, "obj.at    r{} = @r{}[{field}]", to.0, place.0)
            }
            Instruction::StorePlace { place, field, from } => {
                writeln!(out, "store.at  @r{}[{field}] = r{}", place.0, from.0)
            }
            Instruction::CheckPlace { place } => writeln!(out, "check.at  r{}", place.0),
            Instruction::EqualPlace { to, left, right } => {
                writeln!(out, "equal.at  r{} = r{} == r{}", to.0, left.0, right.0)
            }
            Instruction::Switch { value, index } => {
                write!(out, "switch    r{}: ", value.0)?;
                let cases = code.switches.get(index as usize);
                let Some(cases) = cases else {
                    return writeln!(out, "missing cases");
                };
                for (value, target) in &cases.targets {
                    write!(out, "{value} to {target}, ")?;
                }
                writeln!(out, "otherwise {}", cases.otherwise)
            }
            Instruction::Call { function, first } => {
                write!(out, "call      ")?;
                self.call(function, first.0, out)
            }
            Instruction::CallVirtual {
                function, first, ..
            } => {
                write!(out, "virtual   ")?;
                self.call(function, first.0, out)
            }
            Instruction::CallNative { function, first } => {
                write!(out, "native    ")?;
                self.call(function, first.0, out)
            }
            Instruction::Return => writeln!(out, "return"),
            Instruction::ReturnValue { from } => writeln!(out, "return    r{}", from.0),
            Instruction::ReturnValues { first, count } => {
                write!(out, "return    ")?;
                registers(first.0, count.into(), out)?;
                writeln!(out)
            }
        }
    }

    fn call(&self, function: FunctionId, first: u8, out: &mut impl Write) -> fmt::Result {
        let Some(function) = self.function(function) else {
            return writeln!(out, "a missing function");
        };
        let signature = &function.signature;
        if !signature.results.is_empty() {
            registers(first, signature.results_width(), out)?;
            write!(out, " = ")?;
        }
        write!(out, "{}.{}(", function.class, function.name)?;
        registers(first, signature.parameters_width(), out)?;
        writeln!(out, ")")
    }
}

/// Writes registers that stand in line.
fn registers(first: u8, count: usize, out: &mut impl Write) -> fmt::Result {
    for index in 0..count {
        let separator = if index == 0 { "" } else { ", " };
        write!(out, "{separator}r{}", usize::from(first) + index)?;
    }
    Ok(())
}

/// A value that becomes a part of a text, with its type unless it is one.
fn joined(from: Register, kind: Joined) -> String {
    let kind = match kind {
        Joined::Text => return format!("r{}", from.0),
        Joined::NewText => "new",
        Joined::Name => "name",
        Joined::Int => "int",
        Joined::Uint => "uint",
        Joined::Double => "dbl",
        Joined::Vector2 => "vec2",
        Joined::Vector3 => "vec3",
        Joined::Vector4 => "vec4",
        Joined::Object => "obj",
    };
    format!("r{}:{kind}", from.0)
}
