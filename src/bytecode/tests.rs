use super::{Bytecode, Code, Function, Instruction, Register};
use crate::source::{Sources, Span};
use crate::types::{FunctionId, Signature, Type};

const R0: Register = Register(0);
const R1: Register = Register(1);
const R2: Register = Register(2);

fn id(index: usize) -> FunctionId {
    FunctionId::new(index)
}

/// A function that takes and gives as many `int` as told.
fn function(name: &str, parameters: usize, result: bool, code: Option<Code>) -> Function {
    let signature = Signature {
        parameters: vec![Type::Int; parameters],
        result: result.then_some(Type::Int),
    };
    Function {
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
            instructions: instructions.to_vec(),
            spans,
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
    Bytecode {
        functions: vec![
            function("Hurt", 1, false, None),
            function("Two", 2, true, code(2, &two)),
            function("One", 1, true, code(registers, instructions)),
        ],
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
    narrow.functions[2].signature.parameters.push(Type::Int);
    assert!(narrow.verify().is_err(), "no room for the second parameter");

    let mut void = program(1, &[end]);
    void.functions[2].signature.result = None;
    assert!(void.verify().is_err(), "a `void` function gives a value");

    let call = Instruction::Call {
        function: id(1),
        first: R1,
    };
    let mut no_arguments = program(1, &[call, end]);
    no_arguments.functions[1].signature.parameters.clear();
    assert!(no_arguments.verify().is_err(), "no room for the result");
}
