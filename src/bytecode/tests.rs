use std::sync::Arc;

use super::{Bytecode, Cases, Class, Code, Function, Instruction, Register};
use crate::array::ArrayFunction;
use crate::maths::{Extreme, Maths};
use crate::names::{NameValue, Names};
use crate::quaternion::QuatFunction;
use crate::source::{Sources, Span};
use crate::text::{Joined, TextFunction, TextRelation};
use crate::types::{
    ArrayLayout, ClassId, FunctionId, LayoutId, Parameter, References, Signature, TextId, Type,
};

const R0: Register = Register(0);
const R1: Register = Register(1);
const R2: Register = Register(2);

fn id(index: usize) -> FunctionId {
    FunctionId::new(index)
}

/// A function that takes and gives as many `int` as told.
fn function(name: &str, parameters: usize, result: bool, code: Option<Code>) -> Function {
    let signature = Signature {
        parameters: vec![Parameter::of(Type::Int); parameters],
        results: vec![Type::Int; result.into()],
        has_format: false,
    };
    Function {
        is_method: false,
        slot: None,
        is_abstract: false,
        class: "T".into(),
        name: name.to_owned(),
        span: Span::default(),
        signature,
        code,
    }
}

/// `T.One(int) -> int` with these instructions, behind the native
/// `T.Hurt(int)` and the script function `T.Two(int, int) -> int`.
fn program(registers: usize, instructions: &[Instruction]) -> Bytecode {
    let code = |registers, instructions: &[Instruction]| {
        let spans = vec![Span::default(); instructions.len()];
        Some(Code {
            registers,
            doubles: vec![0.1, -3.0],
            instructions: instructions.to_vec(),
            spans,
            ..Code::default()
        })
    };
    let two = [
        Instruction::AddInt {
            to: R0,
            left: R0,
            right: R1,
        },
        Instruction::ReturnValue { from: R0 },
    ];
    let class = Class {
        name: "Monster".into(),
        value: None,
        parent: None,
        fields: 2,
        references: References {
            objects: vec![1],
            texts: vec![0],
            arrays: Vec::new(),
        },
        virtuals: Arc::default(),
    };
    let mut names = Names::default();
    names.add("Imp");
    Bytecode {
        classes: vec![class],
        functions: vec![
            function("Hurt", 1, false, None),
            function("Two", 2, true, code(2, &two)),
            function("One", 1, true, code(registers, instructions)),
        ],
        texts: Arc::new(vec!["".as_bytes().into(), "a\nb".as_bytes().into()]),
        names: Arc::new(names),
        layouts: Arc::new(vec![ArrayLayout {
            width: 1,
            size: None,
            references: References::default(),
        }]),
    }
}

#[test]
fn an_instruction_takes_at_most_8_bytes() {
    assert_eq!(size_of::<Instruction>(), 8);
}

#[test]
fn the_listing_shows_every_instruction() {
    let bytecode = program(
        3,
        &[
            Instruction::LoadInt { to: R1, value: -7 },
            Instruction::Move { to: R2, from: R0 },
            Instruction::Call {
                function: id(1),
                first: R1,
            },
            Instruction::SubInt {
                to: R1,
                left: R0,
                right: R1,
            },
            Instruction::CallNative {
                function: id(0),
                first: R1,
            },
            Instruction::ReturnValue { from: R0 },
        ],
    );
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a\u{1b}.zs", "class T {}").unwrap();

    let mut text = String::new();
    for function in &bytecode.functions {
        bytecode.list(function, &sources, &mut text).unwrap();
    }

    let expected = r"native void T.Hurt(int r0)
int T.Two(int r0, int r1)
   0  a\u{1b}.zs:1  add.int   r0 = r0 + r1
   1  a\u{1b}.zs:1  return    r0
int T.One(int r0)
   0  a\u{1b}.zs:1  load.int  r1 = -7
   1  a\u{1b}.zs:1  move      r2 = r0
   2  a\u{1b}.zs:1  call      r1 = T.Two(r1, r2)
   3  a\u{1b}.zs:1  sub.int   r1 = r0 - r1
   4  a\u{1b}.zs:1  native    T.Hurt(r1)
   5  a\u{1b}.zs:1  return    r0
";
    assert_eq!(text, expected);
}

/// The instructions that compare and jump, with these registers.
fn conditions(to: Register, left: Register, right: Register, target: u32) -> Vec<Instruction> {
    let value = left;
    vec![
        Instruction::EqualInt { to, left, right },
        Instruction::NotEqualInt { to, left, right },
        Instruction::LessInt { to, left, right },
        Instruction::LessEqualInt { to, left, right },
        Instruction::IsZero { to, from: left },
        Instruction::IsNotZero { to, from: left },
        Instruction::JumpIfZero { value, target },
        Instruction::JumpIfNotZero { value, target },
        Instruction::JumpIfEqualInt {
            left,
            right,
            target,
        },
        Instruction::JumpIfNotEqualInt {
            left,
            right,
            target,
        },
        Instruction::JumpIfLessInt {
            left,
            right,
            target,
        },
        Instruction::JumpIfLessEqualInt {
            left,
            right,
            target,
        },
        Instruction::Jump { target },
    ]
}

/// The instructions that calculate, with these registers.
fn calculations(to: Register, left: Register, right: Register) -> Vec<Instruction> {
    vec![
        Instruction::MulInt { to, left, right },
        Instruction::DivInt { to, left, right },
        Instruction::RemInt { to, left, right },
        Instruction::ShlInt { to, left, right },
        Instruction::ShrInt { to, left, right },
        Instruction::ShrUnsignedInt { to, left, right },
        Instruction::AndInt { to, left, right },
        Instruction::OrInt { to, left, right },
        Instruction::XorInt { to, left, right },
        Instruction::OrderInt { to, left, right },
        Instruction::NegInt { to, from: left },
        Instruction::AddConstantInt {
            to,
            from: left,
            value: -5,
        },
        Instruction::AddConstantInt {
            to,
            from: left,
            value: i32::MIN,
        },
        Instruction::NotInt { to, from: left },
    ]
}

#[test]
fn the_listing_shows_calculations() {
    let mut instructions = calculations(R2, R0, R1);
    instructions.push(Instruction::ReturnValue { from: R2 });
    let bytecode = program(3, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  mul.int   r2 = r0 * r1
   1  a.zs:1  div.int   r2 = r0 / r1
   2  a.zs:1  rem.int   r2 = r0 % r1
   3  a.zs:1  shl.int   r2 = r0 << r1
   4  a.zs:1  shr.int   r2 = r0 >> r1
   5  a.zs:1  shr.int   r2 = r0 >>> r1
   6  a.zs:1  and.int   r2 = r0 & r1
   7  a.zs:1  or.int    r2 = r0 | r1
   8  a.zs:1  xor.int   r2 = r0 ^ r1
   9  a.zs:1  order.int r2 = r0 <>= r1
  10  a.zs:1  neg.int   r2 = -r0
  11  a.zs:1  add.int   r2 = r0 - 5
  12  a.zs:1  add.int   r2 = r0 - 2147483648
  13  a.zs:1  not.int   r2 = ~r0
  14  a.zs:1  return    r2
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_calculations_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(2, &[instruction, end]).verify().is_ok();
    assert!(calculations(R1, R0, R1).iter().all(|it| is_valid(*it)));
    let faulty = [
        &calculations(R2, R0, R0)[..],
        &calculations(R0, R2, R0),
        &calculations(R0, R0, R2)[..10],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }
}

/// The instructions for `uint`, with these registers.
fn unsigned(to: Register, left: Register, right: Register, target: u32) -> Vec<Instruction> {
    vec![
        Instruction::DivUint { to, left, right },
        Instruction::RemUint { to, left, right },
        Instruction::OrderUint { to, left, right },
        Instruction::LessUint { to, left, right },
        Instruction::LessEqualUint { to, left, right },
        Instruction::JumpIfLessUint {
            left,
            right,
            target,
        },
        Instruction::JumpIfLessEqualUint {
            left,
            right,
            target,
        },
        Instruction::UintToDouble { to, from: left },
        Instruction::DoubleToUint { to, from: left },
    ]
}

#[test]
fn the_listing_shows_numbers_without_a_sign() {
    let mut instructions = unsigned(R2, R0, R1, 7);
    instructions.push(Instruction::ReturnValue { from: R2 });
    let bytecode = program(3, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  div.uint  r2 = r0 / r1
   1  a.zs:1  rem.uint  r2 = r0 % r1
   2  a.zs:1  ord.uint  r2 = r0 <>= r1
   3  a.zs:1  less.uint r2 = r0 < r1
   4  a.zs:1  less.uint r2 = r0 <= r1
   5  a.zs:1  jump.uint 7 if r0 < r1
   6  a.zs:1  jump.uint 7 if r0 <= r1
   7  a.zs:1  to.dbl    r2 = uint r0
   8  a.zs:1  to.uint   r2 = double r0
   9  a.zs:1  return    r2
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_instructions_for_uint_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(2, &[instruction, end]).verify().is_ok();
    assert!(unsigned(R1, R0, R1, 1).iter().all(|it| is_valid(*it)));
    assert!(extremes(R1, R0, R1).iter().all(|it| is_valid(*it)));
    let faulty = [
        &unsigned(R2, R0, R0, 1)[..5],
        &unsigned(R2, R0, R0, 1)[7..],
        &unsigned(R0, R2, R0, 1),
        &unsigned(R0, R0, R2, 1)[..7],
        &unsigned(R0, R0, R0, 2)[5..7],
        &extremes(R2, R0, R0),
        &extremes(R0, R2, R0),
        &extremes(R0, R0, R2)[1..],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }
}

/// `abs`, `min` and `max` of whole numbers, with these registers.
fn extremes(to: Register, left: Register, right: Register) -> [Instruction; 3] {
    let (min, max) = (Extreme::Min, Extreme::Max);
    [
        Instruction::AbsInt { to, from: left },
        Instruction::ExtremeInt {
            to,
            left,
            right,
            which: min,
        },
        Instruction::ExtremeUint {
            to,
            left,
            right,
            which: max,
        },
    ]
}

#[test]
fn the_listing_shows_extremes() {
    let mut instructions = extremes(R2, R0, R1).to_vec();
    instructions.push(Instruction::ReturnValue { from: R2 });
    let bytecode = program(3, &instructions);
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  abs.int   r2 = r0
   1  a.zs:1  min.int   r2 = r0, r1
   2  a.zs:1  max.uint  r2 = r0, r1
   3  a.zs:1  return    r2
";
    assert_eq!(text, expected);
}

/// The instructions for `double`, with these registers.
fn fractions(to: Register, left: Register, right: Register) -> Vec<Instruction> {
    vec![
        Instruction::LoadDouble { to, index: 1 },
        Instruction::NegDouble { to, from: left },
        Instruction::Maths {
            to,
            from: left,
            function: Maths::Sin,
        },
        Instruction::IntToDouble { to, from: left },
        Instruction::DoubleToInt { to, from: left },
        Instruction::IsNotZeroDouble { to, from: left },
        Instruction::AddDouble { to, left, right },
        Instruction::SubDouble { to, left, right },
        Instruction::MulDouble { to, left, right },
        Instruction::DivDouble { to, left, right },
        Instruction::RemDouble { to, left, right },
        Instruction::PowDouble { to, left, right },
        Instruction::EqualDouble { to, left, right },
        Instruction::LikeDouble { to, left, right },
        Instruction::LessDouble { to, left, right },
        Instruction::LessEqualDouble { to, left, right },
        Instruction::OrderDouble { to, left, right },
        Instruction::ExtremeDouble {
            to,
            left,
            right,
            which: Extreme::Max,
        },
        Instruction::Direction {
            to,
            y: left,
            x: right,
        },
    ]
}

#[test]
fn the_listing_shows_fractions() {
    let mut instructions = fractions(R2, R0, R1);
    instructions.push(Instruction::ReturnValue { from: R2 });
    let bytecode = program(3, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  load.dbl  r2 = -3.0
   1  a.zs:1  neg.dbl   r2 = -r0
   2  a.zs:1  maths     r2 = sin r0
   3  a.zs:1  to.dbl    r2 = int r0
   4  a.zs:1  to.int    r2 = double r0
   5  a.zs:1  bool.dbl  r2 = r0 != 0
   6  a.zs:1  add.dbl   r2 = r0 + r1
   7  a.zs:1  sub.dbl   r2 = r0 - r1
   8  a.zs:1  mul.dbl   r2 = r0 * r1
   9  a.zs:1  div.dbl   r2 = r0 / r1
  10  a.zs:1  rem.dbl   r2 = r0 % r1
  11  a.zs:1  pow.dbl   r2 = r0 ** r1
  12  a.zs:1  equal.dbl r2 = r0 == r1
  13  a.zs:1  like.dbl  r2 = r0 ~== r1
  14  a.zs:1  less.dbl  r2 = r0 < r1
  15  a.zs:1  less.dbl  r2 = r0 <= r1
  16  a.zs:1  order.dbl r2 = r0 <>= r1
  17  a.zs:1  max.dbl   r2 = r0, r1
  18  a.zs:1  atan2     r2 = r0, r1
  19  a.zs:1  return    r2
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_fractions_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(2, &[instruction, end]).verify().is_ok();
    assert!(fractions(R1, R0, R1).iter().all(|it| is_valid(*it)));
    let faulty = [
        &fractions(R2, R0, R0)[..],
        &fractions(R0, R2, R0)[1..],
        &fractions(R0, R0, R2)[6..],
        &[Instruction::LoadDouble { to: R0, index: 2 }],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }
}

#[test]
fn the_listing_shows_conditions() {
    let bytecode = program(3, &conditions(R2, R0, R1, 7));
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  equal.int r2 = r0 == r1
   1  a.zs:1  equal.int r2 = r0 != r1
   2  a.zs:1  less.int  r2 = r0 < r1
   3  a.zs:1  less.int  r2 = r0 <= r1
   4  a.zs:1  not       r2 = !r0
   5  a.zs:1  bool      r2 = r0 != 0
   6  a.zs:1  jump      7 if !r0
   7  a.zs:1  jump      7 if r0
   8  a.zs:1  jump.int  7 if r0 == r1
   9  a.zs:1  jump.int  7 if r0 != r1
  10  a.zs:1  jump.int  7 if r0 < r1
  11  a.zs:1  jump.int  7 if r0 <= r1
  12  a.zs:1  jump      7
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_conditions_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(2, &[instruction, end]).verify().is_ok();
    let fine = conditions(R0, R0, R1, 1);
    assert!(fine.iter().all(|it| is_valid(*it)));
    let faulty = [
        &conditions(R2, R0, R0, 1)[..6],
        &conditions(R0, R2, R0, 1)[..12],
        &conditions(R0, R0, R2, 1)[..4],
        &conditions(R0, R0, R2, 1)[8..12],
        &conditions(R0, R0, R0, 2)[6..],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }
}

/// A `switch` that leads back to itself, with these targets.
fn choosing(targets: Vec<(i32, u32)>, otherwise: u32, index: u32) -> Bytecode {
    let mut bytecode = program(1, &[Instruction::Switch { value: R0, index }]);
    let code = bytecode.functions[2].code.as_mut().unwrap();
    code.switches.push(Cases { targets, otherwise });
    bytecode
}

#[test]
fn the_listing_shows_a_switch() {
    let bytecode = choosing(vec![(-5, 0), (7, 0)], 0, 0);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  switch    r0: -5 to 0, 7 to 0, otherwise 0
";
    assert_eq!(text, expected);
}

#[test]
fn a_faulty_switch_is_refused() {
    assert!(choosing(vec![], 0, 0).verify().is_ok());
    for faulty in [
        choosing(vec![], 0, 1),
        choosing(vec![], 1, 0),
        choosing(vec![(1, 0), (2, 1)], 0, 0),
        choosing(vec![(2, 0), (1, 0)], 0, 0),
        choosing(vec![(1, 0), (1, 0)], 0, 0),
        program(
            1,
            &[Instruction::Switch {
                value: R2,
                index: 0,
            }],
        ),
    ] {
        assert!(faulty.verify().is_err(), "{faulty:?}");
    }
    let mut elsewhere = choosing(vec![], 0, 0);
    let code = elsewhere.functions[2].code.as_mut().unwrap();
    code.instructions[0] = Instruction::Switch {
        value: R1,
        index: 0,
    };
    assert!(elsewhere.verify().is_err());
}

#[test]
fn faulty_instructions_are_refused() {
    for faulty in [
        Instruction::LoadInt { to: R2, value: 0 },
        Instruction::Move { to: R2, from: R0 },
        Instruction::Move { to: R0, from: R2 },
        Instruction::AddInt {
            to: R2,
            left: R0,
            right: R0,
        },
        Instruction::SubInt {
            to: R0,
            left: R2,
            right: R0,
        },
        Instruction::SubInt {
            to: R0,
            left: R0,
            right: R2,
        },
        // The second argument would lie outside.
        Instruction::Call {
            function: id(1),
            first: R1,
        },
        Instruction::CallNative {
            function: id(0),
            first: R2,
        },
        // The other kind of function, and none.
        Instruction::Call {
            function: id(0),
            first: R0,
        },
        Instruction::CallNative {
            function: id(1),
            first: R0,
        },
        Instruction::Call {
            function: id(9),
            first: R0,
        },
        // The function gives a value.
        Instruction::Return,
        Instruction::ReturnValue { from: R2 },
    ] {
        let end = Instruction::ReturnValue { from: R0 };
        let result = program(2, &[faulty, end]).verify();
        let message = "an instruction names what does not exist or fit";
        assert_eq!(result, Err((id(2), message)), "{faulty:?}");
    }
}

#[test]
fn faulty_functions_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let load = Instruction::LoadInt { to: R0, value: 0 };
    let mut unplaced = program(1, &[end]);
    unplaced.functions[2].code.as_mut().unwrap().spans.clear();

    assert!(program(1, &[end]).verify().is_ok());
    assert!(program(256, &[end]).verify().is_ok());
    assert!(program(257, &[end]).verify().is_err());
    assert!(
        program(0, &[end]).verify().is_err(),
        "no room for parameters"
    );
    assert!(program(1, &[]).verify().is_err());
    assert!(program(1, &[end, load]).verify().is_err());
    assert!(unplaced.verify().is_err());

    let mut narrow = program(1, &[end]);
    narrow.functions[2]
        .signature
        .parameters
        .push(Parameter::of(Type::Int));
    assert!(narrow.verify().is_err(), "no room for the second parameter");

    let mut void = program(1, &[end]);
    void.functions[2].signature.results.clear();
    assert!(void.verify().is_err(), "a `void` function gives a value");

    let several = |first, count| Instruction::ReturnValues { first, count };
    for (instruction, fits) in [
        (several(R1, 2), true),
        (several(R0, 3), false),
        (several(R2, 2), false),
        (end, false),
    ] {
        let mut program = program(3, &[instruction]);
        program.functions[2].signature.results.push(Type::Double);
        assert_eq!(program.verify().is_ok(), fits, "{instruction:?}");
    }

    let call = Instruction::Call {
        function: id(1),
        first: R1,
    };
    let mut no_arguments = program(1, &[call, end]);
    no_arguments.functions[1].signature.parameters.clear();
    assert!(no_arguments.verify().is_err(), "no room for the result");

    let call = Instruction::CallNative {
        function: id(0),
        first: R1,
    };
    let mut native = program(2, &[call, end]);
    native.functions[0].signature.results = vec![Type::Int];
    assert!(native.verify().is_ok());
    native.functions[0].signature.results.push(Type::Int);
    assert!(native.verify().is_err(), "no room for the second result");
}

#[test]
fn the_listing_shows_several_results() {
    let call = Instruction::Call {
        function: id(2),
        first: R1,
    };
    let end = Instruction::ReturnValues {
        first: R1,
        count: 2,
    };
    let mut bytecode = program(3, &[call, end]);
    bytecode.functions[2].signature.results = vec![Type::Double, Type::Bool];
    bytecode.verify().unwrap();

    let mut sources = Sources::default();
    sources.add("a.zs", "").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    assert!(text.starts_with("double, bool T.One(int r0)\n"), "{text}");
    assert!(text.contains("r1, r2 = T.One(r1)\n"), "{text}");
    assert!(text.contains("return    r1, r2\n"), "{text}");
}

fn with_objects(to: Register, object: Register, class: usize) -> Vec<Instruction> {
    let class = ClassId::new(class);
    let field = 300;
    vec![
        Instruction::New { to: object, class },
        Instruction::LoadField { to, object, field },
        Instruction::DoubleToFloat { to, from: object },
        Instruction::StoreField {
            object,
            field,
            from: to,
        },
        Instruction::IsClass { to, object, class },
        Instruction::Cast { to, object, class },
        Instruction::LoadObject { to, object, field },
        Instruction::ClassName { to, object },
    ]
}

#[test]
fn the_listing_shows_objects() {
    let mut code = with_objects(R1, R2, 0);
    code.push(with_objects(R1, R2, 1)[0]);
    let bytecode = program(3, &code);
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode
        .list(function, &Sources::default(), &mut text)
        .unwrap();

    let lines: Vec<_> = text.lines().skip(1).map(|it| &it[10..]).collect();
    assert_eq!(
        lines,
        [
            "new       r2 = Monster",
            "load      r1 = r2[300]",
            "to.float  r1 = r2",
            "store     r2[300] = r1",
            "is        r1 = r2 is Monster",
            "cast      r1 = Monster(r2)",
            "load.obj  r1 = r2[300]",
            "classname r1 = r2",
            "new       r2 = a missing class",
        ]
    );
}

#[test]
fn faulty_instructions_for_objects_are_refused() {
    let verified = |code: Vec<Instruction>, index: usize| {
        let back = Instruction::ReturnValue { from: R0 };
        program(2, &[code[index], back]).verify().is_ok()
    };
    for index in 0..8 {
        assert!(verified(with_objects(R0, R1, 0), index));
        assert!(!verified(with_objects(R0, R2, 0), index));
        assert!(index == 0 || !verified(with_objects(R2, R1, 0), index));
    }
    assert!(!verified(with_objects(R0, R1, 1), 0));
    assert!(!verified(with_objects(R0, R1, 1), 4));
    assert!(!verified(with_objects(R0, R1, 1), 5));
}

#[test]
fn faulty_fields_are_refused() {
    let mut bytecode = program(1, &[Instruction::ReturnValue { from: R0 }]);
    assert!(bytecode.verify().is_ok());
    bytecode.classes[0].references.objects.push(2);
    assert!(bytecode.verify().is_err(), "no such field");
    bytecode.classes[0].references.objects.pop();
    assert!(bytecode.verify().is_ok());
    bytecode.classes[0].references.texts.push(2);
    assert!(bytecode.verify().is_err(), "no such field");
}

#[test]
fn faulty_layouts_are_refused() {
    let verified = |width, arrays: &[u16]| {
        let mut bytecode = program(1, &[Instruction::ReturnValue { from: R0 }]);
        bytecode.layouts = Arc::new(vec![ArrayLayout {
            width,
            size: None,
            references: References {
                arrays: arrays.to_vec(),
                ..References::default()
            },
        }]);
        bytecode.verify().is_ok()
    };
    assert!(verified(2, &[1]));
    assert!(!verified(2, &[2]), "no such value");
    assert!(!verified(0, &[]), "no width");
}

/// All instructions for arrays.
fn with_arrays(r: [Register; 3], layout: LayoutId) -> Vec<Instruction> {
    let [to, other, index] = r;
    let (array, object, field) = (other, other, 300);
    let call = |function| Instruction::Array {
        to,
        array,
        from: index,
        function,
    };
    vec![
        Instruction::OpenArray { to, layout },
        Instruction::LoadArray {
            to,
            object,
            field,
            layout,
        },
        Instruction::LoadPlaceArray {
            to,
            place: other,
            field,
            layout,
        },
        Instruction::LoadElement { to, array, index },
        Instruction::LoadElementObject { to, array, index },
        Instruction::PlaceOfElement { to, array, index },
        call(ArrayFunction::Push),
        call(ArrayFunction::Size),
        call(ArrayFunction::Clear),
    ]
}

#[test]
fn the_listing_shows_arrays() {
    let mut code = with_arrays([R1, R2, R0], LayoutId(0));
    code.push(Instruction::ReturnValue { from: R0 });
    let bytecode = program(3, &code);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut text = String::new();
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  array     r1, layout 0
   1  a.zs:1  load.arr  r1 = r2[300], layout 0
   2  a.zs:1  arr.at    r1 = @r2[300], layout 0
   3  a.zs:1  load.elem r1 = r2[r0]
   4  a.zs:1  obj.elem  r1 = r2[r0]
   5  a.zs:1  place     r1 = @r2[r0]
   6  a.zs:1  array     r1 = Push r2, r0
   7  a.zs:1  array     r1 = Size r2
   8  a.zs:1  array     Clear r2
   9  a.zs:1  return    r0
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_arrays_are_refused() {
    let verified = |registers, layout| -> Vec<bool> {
        let instructions = with_arrays(registers, LayoutId(layout)).into_iter();
        let verified = instructions.map(|instruction| {
            let end = Instruction::ReturnValue { from: R0 };
            program(2, &[instruction, end]).verify().is_ok()
        });
        verified.collect()
    };
    let (yes, no) = (true, false);
    assert_eq!(verified([R1, R1, R1], 0), [yes; 9]);
    assert_eq!(verified([R2, R1, R1], 0), [no; 9]);
    let other = [yes, no, no, no, no, no, no, no, no];
    assert_eq!(verified([R1, R2, R1], 0), other);
    // A register behind the last one is fine as long as nothing is read from it.
    let index = [yes, yes, yes, no, no, no, no, yes, yes];
    assert_eq!(verified([R1, R1, R2], 0), index);
    let layout = [no, no, no, yes, yes, yes, yes, yes, yes];
    assert_eq!(verified([R1, R1, R1], 1), layout);
}

#[test]
fn faulty_parents_are_refused() {
    let verified = |parents: [Option<usize>; 2]| {
        let mut bytecode = program(1, &[Instruction::ReturnValue { from: R0 }]);
        let classes = parents.map(|it| Class {
            name: "Imp".into(),
            value: None,
            parent: it.map(ClassId::new),
            fields: 0,
            references: References::default(),
            virtuals: Arc::default(),
        });
        bytecode.classes = classes.into();
        bytecode.verify().is_ok()
    };
    assert!(verified([Some(1), None]));
    assert!(!verified([Some(2), None]), "no such class");
    assert!(!verified([Some(1), Some(0)]), "its own parent");
}

#[test]
fn faulty_tables_of_virtual_functions_are_refused() {
    let mut bytecode = program(1, &[Instruction::ReturnValue { from: R0 }]);
    bytecode.classes[0].virtuals = Arc::new(vec![id(1)]);
    assert!(bytecode.verify().is_ok());
    bytecode.classes[0].virtuals = Arc::new(vec![id(1), id(3)]);
    assert!(bytecode.verify().is_err(), "no such function");
}

/// `T.One` calls the virtual function `called` with its arguments from `first` on.
fn with_virtual(called: usize, first: Register) -> Bytecode {
    let call = Instruction::CallVirtual {
        function: id(called),
        slot: 0,
        first,
    };
    let mut bytecode = program(3, &[call, Instruction::ReturnValue { from: R1 }]);
    let mut empty = function("Bite", 2, true, None);
    empty.is_abstract = true;
    bytecode.functions.push(empty);
    bytecode.classes[0].virtuals = Arc::new(vec![id(1)]);
    bytecode
}

#[test]
fn the_listing_shows_virtual_functions() {
    let bytecode = with_virtual(3, R1);
    let list = |index: usize| {
        let mut text = String::new();
        let function = &bytecode.functions[index];
        bytecode
            .list(function, &Sources::default(), &mut text)
            .unwrap();
        text
    };
    let calling = list(2);
    assert!(
        calling.contains("virtual   r1 = T.Bite(r1, r2)\n"),
        "{calling}"
    );
    let empty = list(3);
    assert!(
        empty.starts_with("abstract int T.Bite(int r0, int r1)\n"),
        "{empty}"
    );
}

#[test]
fn faulty_virtual_functions_are_refused() {
    assert!(with_virtual(3, R1).verify().is_ok());
    assert!(with_virtual(1, R1).verify().is_ok());
    assert!(with_virtual(1, R2).verify().is_err(), "no such register");
    assert!(with_virtual(4, R0).verify().is_err(), "no such function");

    for instruction in [
        Instruction::Call {
            function: id(3),
            first: R1,
        },
        Instruction::CallNative {
            function: id(3),
            first: R1,
        },
    ] {
        let mut direct = with_virtual(3, R1);
        let code = direct.functions[2].code.as_mut().unwrap();
        code.instructions[0] = instruction;
        assert!(direct.verify().is_err(), "nothing to run: {instruction:?}");
    }
}

fn with_places(to: Register, other: Register) -> Vec<Instruction> {
    let (place, object, from, field) = (other, other, other, 300);
    vec![
        Instruction::PlaceOfRegister { to, from },
        Instruction::PlaceOfField { to, object, field },
        Instruction::MovePlace { to, place, field },
        Instruction::LoadPlace { to, place, field },
        Instruction::LoadPlaceObject { to, place, field },
        Instruction::StorePlace {
            place: to,
            field,
            from,
        },
        Instruction::EqualPlace {
            to,
            left: place,
            right: place,
        },
        Instruction::CheckPlace { place },
    ]
}

#[test]
fn the_listing_shows_places() {
    let mut code = with_places(R1, R2);
    code.push(Instruction::ReturnValue { from: R0 });
    let bytecode = program(3, &code);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut text = String::new();
    let function = &bytecode.functions[2];
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  place     r1 = &r2
   1  a.zs:1  place     r1 = &r2[300]
   2  a.zs:1  place.at  r1 = &@r2[300]
   3  a.zs:1  load.at   r1 = @r2[300]
   4  a.zs:1  obj.at    r1 = @r2[300]
   5  a.zs:1  store.at  @r1[300] = r2
   6  a.zs:1  equal.at  r1 = r2 == r2
   7  a.zs:1  check.at  r2
   8  a.zs:1  return    r0
";
    assert_eq!(text, expected);
}

#[test]
fn faulty_places_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    for instruction in [with_places(R0, R2), with_places(R2, R2)].concat() {
        let result = program(2, &[instruction, end]).verify();
        assert!(result.is_err(), "{instruction:?}");
    }
}

/// The instructions for values that take several registers. Those of the first row
/// start at `to`, and those of the second at `from`.
fn with_rows(to: Register, from: Register, other: Register, width: u8) -> [Instruction; 5] {
    let (object, place, field) = (other, other, 300);
    [
        Instruction::MoveRow { to, from, width },
        Instruction::LoadFields {
            to,
            object,
            field,
            width,
        },
        Instruction::StoreFields {
            object,
            field,
            from,
            width,
        },
        Instruction::LoadPlaces {
            to,
            place,
            field,
            width,
        },
        Instruction::StorePlaces {
            place,
            field,
            from,
            width,
        },
    ]
}

/// The instructions that calculate with vectors.
fn with_vectors(to: Register, left: Register, right: Register, width: u8) -> [Instruction; 11] {
    let (from, by) = (left, right);
    [
        Instruction::AddVector {
            to,
            left,
            right,
            width,
        },
        Instruction::SubVector {
            to,
            left,
            right,
            width,
        },
        Instruction::ScaleVector {
            to,
            from,
            by,
            width,
        },
        Instruction::DivideVector {
            to,
            from,
            by,
            width,
        },
        Instruction::NegVector { to, from, width },
        Instruction::Dot {
            to,
            left,
            right,
            width,
        },
        Instruction::Cross { to, left, right },
        Instruction::EqualVector {
            to,
            left,
            right,
            width,
        },
        Instruction::LikeVector {
            to,
            left,
            right,
            width,
        },
        Instruction::MulQuat { to, left, right },
        Instruction::TurnVector {
            to,
            quat: left,
            vector: right,
        },
    ]
}

#[test]
fn vectors_past_the_registers_are_refused() {
    let (r3, r4) = (Register(3), Register(4));
    // For each instruction: whether it fits with the last row in the last registers.
    let valid = |to, left, right, width| {
        with_vectors(to, left, right, width).map(|instruction| {
            let end = Instruction::ReturnValue { from: R0 };
            u8::from(program(5, &[instruction, end]).verify().is_ok())
        })
    };
    // In this order: add, sub, scale, div, neg, dot, cross, equal, like, quat, turn
    assert_eq!(valid(R2, R2, R2, 3), [1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0]);
    assert_eq!(valid(r3, R0, R0, 2), [1, 1, 1, 1, 1, 1, 0, 1, 1, 0, 0]);
    assert_eq!(valid(r4, R0, R0, 2), [0, 0, 0, 0, 0, 1, 0, 1, 1, 0, 0]);
    assert_eq!(valid(R0, r4, R0, 2), [0; 11]);
    assert_eq!(valid(R0, R0, r4, 2), [0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0]);
    let past = Register(5);
    assert_eq!(valid(R0, R0, past, 2), [0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(valid(past, R0, R0, 2), [0; 11]);
    assert_eq!(valid(R0, R0, R0, 1), [0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1]);
    assert_eq!(valid(R0, R0, R0, 5), [0, 0, 0, 0, 0, 0, 1, 0, 0, 1, 1]);
    assert_eq!(valid(R0, r3, R0, 2)[6], 0);
    assert_eq!(valid(R0, R0, r3, 2)[6], 0);
    // The quaternion is wider than the vector that it turns.
    assert_eq!(valid(R1, R1, R1, 2)[9..], [1, 1]);
    assert_eq!(valid(R2, R1, R2, 2)[9..], [0, 1]);
    assert_eq!(valid(R1, R2, R1, 2)[9..], [0, 0]);
    assert_eq!(valid(R1, R1, R2, 2)[9..], [0, 1]);
    assert_eq!(valid(r3, R1, R1, 2)[9..], [0, 0]);
    assert_eq!(valid(R1, R1, r3, 2)[9..], [0, 0]);
}

#[test]
fn quaternions_past_the_registers_are_refused() {
    let quat = |to, from, function| Instruction::Quat { to, from, function };
    let valid = |to, from, function| {
        let end = Instruction::ReturnValue { from: R0 };
        let code = [quat(to, from, function), end];
        program(10, &code).verify().is_ok()
    };
    assert!(valid(Register(6), R1, QuatFunction::SLerp));
    assert!(!valid(Register(7), R1, QuatFunction::SLerp));
    assert!(!valid(R0, R2, QuatFunction::SLerp));
    assert!(valid(R0, Register(6), QuatFunction::AxisAngle));
    assert!(!valid(R0, Register(7), QuatFunction::AxisAngle));
    assert_eq!(quat(R0, R1, QuatFunction::FromAngles).result_width(), 4);
}

#[test]
fn an_instruction_tells_how_many_registers_it_sets() {
    let widths = with_vectors(R0, R1, R2, 4).map(|it| it.result_width());
    assert_eq!(widths, [4, 4, 4, 4, 4, 1, 3, 1, 1, 4, 3]);
    let text = |function| Instruction::Text {
        to: R0,
        from: R0,
        function,
    };
    assert_eq!(text(TextFunction::GetNextCodePoint).result_width(), 2);
    assert_eq!(text(TextFunction::Left).result_width(), 1);
    assert_eq!(text(TextFunction::Replace).result_width(), 1);
}

#[test]
fn the_listing_shows_vectors() {
    let mut code = with_vectors(R0, R1, R2, 2).to_vec();
    code.push(Instruction::Quat {
        to: R0,
        from: R1,
        function: QuatFunction::SLerp,
    });
    let bytecode = program(5, &code);
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let lines: Vec<_> = text.lines().skip(1).map(|it| &it[14..]).collect();
    let expected = [
        "add.2     r0 = r1 + r2",
        "sub.2     r0 = r1 - r2",
        "scale.2   r0 = r1 * r2",
        "div.2     r0 = r1 / r2",
        "neg.2     r0 = -r1",
        "dot.2     r0 = r1 dot r2",
        "cross     r0 = r1 cross r2",
        "equal.2   r0 = r1 == r2",
        "like.2    r0 = r1 ~== r2",
        "quat      r0 = r1 * r2",
        "turn      r0 = r1 * r2",
        "quat      r0 = SLerp r1",
    ];
    assert_eq!(lines, expected);
}

#[test]
fn the_listing_shows_rows() {
    let mut code = with_rows(R1, R2, R0, 3).to_vec();
    code.push(Instruction::Call {
        function: id(2),
        first: R1,
    });
    code.push(Instruction::ReturnValues {
        first: R2,
        count: 3,
    });
    let mut bytecode = program(5, &code);
    bytecode.functions[2].signature = Signature {
        parameters: vec![Parameter::of(Type::Vector2)],
        results: vec![Type::Vector3],
        has_format: false,
    };
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "Vector3 T.One(Vector2 r0)
   0  a.zs:1  move.3    r1 = r2
   1  a.zs:1  load.3    r1 = r0[300]
   2  a.zs:1  store.3   r0[300] = r2
   3  a.zs:1  load.3    r1 = @r0[300]
   4  a.zs:1  store.3   @r0[300] = r2
   5  a.zs:1  call      r1, r2, r3 = T.One(r1, r2)
   6  a.zs:1  return    r2, r3, r4
";
    assert_eq!(text, expected);
}

#[test]
fn rows_past_the_registers_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(3, &[instruction, end]).verify().is_ok();
    assert!(with_rows(R0, R1, R2, 2).into_iter().all(is_valid));
    assert!(with_rows(R0, R0, R2, 3).into_iter().all(is_valid));
    let [_, load, store, load_places, store_places] = with_rows(R0, R0, Register(3), 2);
    let faulty = [
        &with_rows(R0, R0, R2, 4)[..],
        &with_rows(R0, R0, R2, 1),
        &with_rows(R0, R0, R2, 5),
        &with_rows(R2, R0, R2, 2)[..2],
        &with_rows(R0, R2, R2, 2)[..1],
        &with_rows(R0, R2, R2, 2)[2..3],
        &with_rows(R0, R2, R2, 2)[4..],
        &with_rows(R2, R0, R2, 2)[3..4],
        &[load, store, load_places, store_places],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }
}

#[test]
fn a_call_needs_room_for_whole_vectors() {
    let call = Instruction::Call {
        function: id(1),
        first: R1,
    };
    let fits = |registers, parameters: &[Type], results: &[Type]| {
        let end = Instruction::ReturnValue { from: R0 };
        let mut program = program(registers, &[call, end]);
        let called = &mut program.functions[1];
        let two = called.code.as_mut().unwrap();
        two.registers = 5;
        two.instructions = vec![Instruction::Jump { target: 0 }];
        two.spans.truncate(1);
        called.signature = Signature {
            parameters: parameters.iter().copied().map(Parameter::of).collect(),
            results: results.to_vec(),
            has_format: false,
        };
        program.verify().is_ok()
    };
    assert!(fits(6, &[Type::Vector2, Type::Vector3], &[]));
    assert!(!fits(5, &[Type::Vector2, Type::Vector3], &[]));
    assert!(fits(4, &[Type::Int], &[Type::Vector3]));
    assert!(!fits(3, &[Type::Int], &[Type::Vector3]));
    assert!(
        !fits(9, &[Type::Vector3, Type::Vector3], &[]),
        "too few of its own"
    );

    // The place of a vector takes one register only.
    let mut place = program(1, &[Instruction::ReturnValue { from: R0 }]);
    place.functions[2].signature.parameters[0] = Parameter {
        needed: Type::Vector3,
        is_out: true,
    };
    assert_eq!(place.verify(), Ok(()));

    let several = |count| Instruction::ReturnValues { first: R0, count };
    for (instruction, is_valid) in [
        (Instruction::ReturnValue { from: R0 }, false),
        (several(2), false),
        (several(3), true),
    ] {
        let mut program = program(4, &[instruction]);
        program.functions[2].signature.results = vec![Type::Vector3];
        assert_eq!(program.verify().is_ok(), is_valid, "{instruction:?}");
    }
}

/// The instructions for text, with these registers.
fn with_text(to: Register, left: Register, right: Register) -> Vec<Instruction> {
    let text = TextId(1);
    let compared = [
        TextRelation::Equal,
        TextRelation::NotEqual,
        TextRelation::Like,
        TextRelation::Less,
        TextRelation::LessEqual,
        TextRelation::Greater,
        TextRelation::GreaterEqual,
    ];
    let compared = compared.map(|relation| Instruction::CompareText {
        to,
        left,
        right,
        relation,
    });
    let [left_kind, right_kind] = [Joined::NewText, Joined::Text];
    let joined = Instruction::JoinText {
        to,
        left,
        left_kind,
        right,
        right_kind,
    };
    [
        &[Instruction::LoadText { to, text }],
        &compared[..],
        &[joined],
    ]
    .concat()
}

#[test]
fn the_listing_shows_text() {
    let mut instructions = with_text(R2, R0, R1);
    instructions.push(Instruction::ReturnValue { from: R2 });
    let bytecode = program(3, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = r#"int T.One(int r0)
   0  a.zs:1  load.text r2 = "a\nb"
   1  a.zs:1  comp.text r2 = r0 == r1
   2  a.zs:1  comp.text r2 = r0 != r1
   3  a.zs:1  comp.text r2 = r0 ~== r1
   4  a.zs:1  comp.text r2 = r0 < r1
   5  a.zs:1  comp.text r2 = r0 <= r1
   6  a.zs:1  comp.text r2 = r0 > r1
   7  a.zs:1  comp.text r2 = r0 >= r1
   8  a.zs:1  join.text r2 = r0:new .. r1
   9  a.zs:1  return    r2
"#;
    assert_eq!(text, expected);
}

/// A value of each kind on both sides of a text.
fn joined(from: Register) -> impl Iterator<Item = Instruction> {
    let kinds = [
        Joined::Int,
        Joined::Uint,
        Joined::Double,
        Joined::Object,
        Joined::Vector2,
        Joined::Vector3,
        Joined::Vector4,
    ];
    let join = |left, left_kind, right, right_kind| Instruction::JoinText {
        to: R0,
        left,
        left_kind,
        right,
        right_kind,
    };
    let joined = kinds.map(|kind| {
        [
            join(from, kind, R0, Joined::Text),
            join(R0, Joined::Text, from, kind),
        ]
    });
    joined.into_iter().flatten()
}

#[test]
fn the_listing_shows_what_is_joined() {
    let mut instructions: Vec<_> = joined(R1).collect();
    instructions.push(Instruction::ReturnValue { from: R0 });
    let bytecode = program(5, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut text = String::new();
    let function = &bytecode.functions[2];
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    bytecode.list(function, &sources, &mut text).unwrap();
    for kind in ["int", "uint", "dbl", "obj", "vec2", "vec3", "vec4"] {
        for line in [
            format!("r0 = r1:{kind} .. r0\n"),
            format!("r0 = r0 .. r1:{kind}\n"),
        ] {
            assert!(text.contains(&line), "{line}{text}");
        }
    }
}

#[test]
fn what_is_joined_has_all_its_registers() {
    let end = Instruction::ReturnValue { from: R0 };
    let widths = [1, 1, 1, 1, 2, 3, 4].into_iter().flat_map(|it| [it, it]);
    for (instruction, width) in joined(R1).zip(widths) {
        assert!(program(1 + width, &[instruction, end]).verify().is_ok());
        assert!(program(width, &[instruction, end]).verify().is_err());
    }
}

#[test]
fn names_are_listed_and_have_to_exist() {
    let end = Instruction::ReturnValue { from: R0 };
    let load = |to, number| Instruction::LoadName {
        to,
        name: NameValue(number),
    };
    let to_name = |to, from| Instruction::TextToName { to, from };
    let to_text = |to, from| Instruction::NameToText { to, from };
    let instructions = [
        load(R0, 1),
        load(R1, 0),
        to_text(R1, R0),
        to_name(R0, R1),
        Instruction::JoinText {
            to: R1,
            left: R0,
            left_kind: Joined::Name,
            right: R0,
            right_kind: Joined::Name,
        },
        end,
    ];
    let bytecode = program(2, &instructions);
    assert_eq!(bytecode.verify(), Ok(()));
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "int T.One(int r0)
   0  a.zs:1  load.name r0 = 'Imp'
   1  a.zs:1  load.name r1 = 'None'
   2  a.zs:1  to.text   r1 = r0
   3  a.zs:1  to.name   r0 = r1
   4  a.zs:1  join.text r1 = r0:name .. r0:name
   5  a.zs:1  return    r0
";
    assert_eq!(text, expected);
    for faulty in [
        load(R0, 2),
        load(R2, 0),
        to_name(R2, R0),
        to_name(R0, R2),
        to_text(R2, R0),
        to_text(R0, R2),
    ] {
        let bytecode = program(2, &[faulty, end]);
        assert!(bytecode.verify().is_err(), "{faulty:?}");
    }
}

#[test]
fn faulty_instructions_for_text_are_refused() {
    let end = Instruction::ReturnValue { from: R0 };
    let is_valid = |instruction| program(2, &[instruction, end]).verify().is_ok();
    assert!(with_text(R1, R0, R1).iter().all(|it| is_valid(*it)));
    let missing = TextId(2);
    let faulty = [
        &with_text(R2, R0, R0)[..],
        &with_text(R0, R2, R0)[1..],
        &with_text(R0, R0, R2)[1..],
        &[Instruction::LoadText {
            to: R0,
            text: missing,
        }],
    ];
    for instruction in faulty.concat() {
        assert!(!is_valid(instruction), "{instruction:?}");
    }

    // 0 has to be the empty one.
    let mut bytecode = program(1, &[end]);
    bytecode.texts = Arc::new(vec![b"a"[..].into()]);
    assert!(bytecode.verify().is_err());
}

#[test]
fn a_function_of_a_text_has_its_arguments() {
    let end = Instruction::ReturnValue { from: R0 };
    let call = |to, from, function| Instruction::Text { to, from, function };
    let is_valid = |instruction| program(3, &[instruction, end]).verify().is_ok();
    assert!(is_valid(call(R2, R0, TextFunction::Mid)));
    assert!(!is_valid(call(R0, R1, TextFunction::Mid)));
    assert!(is_valid(call(R0, R2, TextFunction::Length)));
    assert!(!is_valid(call(Register(3), R0, TextFunction::Length)));
    // It has two results.
    assert!(is_valid(call(R1, R0, TextFunction::GetNextCodePoint)));
    assert!(!is_valid(call(R2, R0, TextFunction::GetNextCodePoint)));

    let bytecode = program(3, &[call(R2, R0, TextFunction::Mid), end]);
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    assert!(text.contains("  text      r2 = Mid r0\n"), "{text}");
}

/// A function with these kinds of values for the first format.
fn with_format(registers: usize, kinds: &[Joined], format: Instruction) -> Bytecode {
    let end = Instruction::ReturnValue { from: R0 };
    let mut bytecode = program(registers, &[format, end]);
    let code = bytecode.functions[2].code.as_mut().unwrap();
    code.formats.push(kinds.to_vec());
    bytecode
}

#[test]
fn a_format_has_its_values() {
    let format = |to, from, index| Instruction::Format { to, from, index };
    let is_valid = |kinds: &[Joined], it| with_format(3, kinds, it).verify().is_ok();
    assert!(is_valid(&[Joined::Int, Joined::Text], format(R2, R0, 0)));
    assert!(!is_valid(&[Joined::Int, Joined::Text], format(R2, R1, 0)));
    assert!(is_valid(&[Joined::Vector2], format(R0, R0, 0)));
    assert!(!is_valid(&[Joined::Vector3], format(R0, R0, 0)));
    assert!(is_valid(&[], format(R0, R2, 0)));
    assert!(!is_valid(&[], format(Register(3), R0, 0)));
    assert!(!is_valid(&[], format(R0, R0, 1)));
    assert!(!is_valid(&[Joined::Int; 300], format(R0, R0, 0)));
    // It cannot be called like other functions.
    let function = TextFunction::Format;
    let (to, from) = (R0, R0);
    let text = Instruction::Text { to, from, function };
    assert!(!is_valid(&[], text));
}

#[test]
fn the_listing_shows_the_values_of_a_format() {
    let kinds = [Joined::Vector2, Joined::Text, Joined::Int];
    let (to, from, index) = (R2, R0, 0);
    let bytecode = with_format(5, &kinds, Instruction::Format { to, from, index });
    let mut sources = Sources::default();
    sources.add("a.zs", "class T {}").unwrap();
    let mut text = String::new();
    let function = &bytecode.functions[2];
    bytecode.list(function, &sources, &mut text).unwrap();
    let expected = "  format    r2 = r0, r1:vec2, r3, r4:int\n";
    assert!(text.contains(expected), "{text}");
}
