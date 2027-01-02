use std::sync::Arc;

use super::super::arrays::Arrays;
use super::super::natives::{Call, Natives};
use super::super::out::Out;
use super::super::program::Program;
use super::super::session::{Limits, Session};
use super::super::texts::ALWAYS_DUE;
use super::{Failure, Linked, Machine, Shared, Stop, int_from_bits, int_to_bits};
use crate::array::ArrayFunction;
use crate::bytecode::{Bytecode, Cases, Class, Code, Function, Instruction, Register};
use crate::check::check;
use crate::compile::compile;
use crate::error::Errors;
use crate::maths::{Extreme, Maths};
use crate::names::NameValue;
use crate::parse::parse;
use crate::resolve::{Index, resolve};
use crate::source::{Sources, Span};
use crate::types::{
    ArrayLayout, ClassId, FunctionId, LayoutId, Parameter, References, Signature, Type,
};

fn compiled(functions: &str) -> Program {
    of_script(&format!("class T {{ {functions} }}"))
}

fn of_script(text: &str) -> Program {
    let mut sources = Sources::default();
    let whole = sources.add("a.zs", text).unwrap();
    let mut errors = Errors::default();
    let trees = vec![parse(text, whole.start, &mut errors)];
    let resolved = resolve(trees, &mut errors);
    let checked = check(&resolved, &mut errors);
    let bytecode = compile(&resolved, &checked, &mut errors);
    errors.finish(&sources).unwrap();
    bytecode.verify().unwrap();
    Program::new(resolved.index, bytecode, sources)
}

/// A program with one function, which takes numbers, made of instructions.
fn assembled(parameters: usize, registers: usize, instructions: Vec<Instruction>) -> Program {
    let code = Code {
        registers,
        doubles: vec![2.5, 0.1],
        spans: vec![Span::default(); instructions.len()],
        instructions,
        switches: vec![Cases {
            targets: vec![(i32::MIN, 3), (-1, 1), (4, 3), (i32::MAX, 1)],
            otherwise: 5,
        }],
        ..Code::default()
    };
    let function = Function {
        class: "T".into(),
        name: "F".to_owned(),
        span: Span::default(),
        signature: Signature {
            parameters: vec![Parameter::of(Type::Int); parameters],
            results: vec![Type::Int],
            has_format: false,
        },
        is_method: false,
        slot: None,
        is_abstract: false,
        code: Some(code),
    };
    let mut pair = class("Pair", 2);
    pair.references.arrays.push(1);
    let bytecode = Bytecode {
        classes: vec![class("Empty", 0), pair],
        functions: vec![function],
        texts: Arc::default(),
        names: Arc::default(),
        layouts: layouts(),
    };
    Program::new(Index::default(), bytecode, Sources::default())
}

/// Those of assembled programs.
fn layouts() -> Arc<Vec<ArrayLayout>> {
    Arc::new(vec![ArrayLayout {
        width: 1,
        size: Some(100),
        references: References::default(),
    }])
}

fn class(name: &str, fields: usize) -> Class {
    let name = name.into();
    Class {
        name,
        value: Some(NameValue(7)),
        parent: None,
        fields,
        references: References::default(),
        virtuals: Arc::default(),
    }
}

fn machine() -> Machine {
    Machine {
        shared: Shared {
            instructions_left: 1_000_000,
            max_memory: 1 << 20,
            arrays: Arrays::new(layouts()),
            ..Shared::default()
        },
        max_depth: 100,
        ..Machine::default()
    }
}

/// Calls the first function, without any functions of a host.
fn run(machine: &mut Machine, program: &Program, arguments: &[u64]) -> Result<u64, Failure> {
    run_all(machine, program, arguments).map(|[first, ..]| first)
}

/// The same with all results.
fn run_all(
    machine: &mut Machine,
    program: &Program,
    arguments: &[u64],
) -> Result<[u64; 8], Failure> {
    let linked = Linked {
        program,
        natives: &[],
    };
    machine.make_room(&program.loaded().bytecode, 0, 0)?;
    let places = machine.registers.iter_mut();
    places.zip(arguments).for_each(|(to, from)| *to = *from);
    machine.call(linked, FunctionId::new(0), 0, &mut ())?;
    Ok(*machine.registers.first_chunk().unwrap())
}

/// The same with numbers.
fn call(machine: &mut Machine, program: &Program, arguments: &[i32]) -> Result<i32, Stop> {
    let arguments: Vec<_> = arguments.iter().copied().map(int_to_bits).collect();
    let result = run(machine, program, &arguments);
    result.map(int_from_bits).map_err(|failure| failure.stop)
}

#[test]
fn sums_are_calculated_and_wrap_around() {
    let add = compiled("static int Add(int a, int b) { return a + b; }");
    let subtract = compiled("static int Subtract(int a, int b) { return a - b; }");

    assert_eq!(call(&mut machine(), &add, &[2, 3]), Ok(5));
    assert_eq!(call(&mut machine(), &add, &[i32::MAX, 1]), Ok(i32::MIN));
    assert_eq!(call(&mut machine(), &subtract, &[2, 3]), Ok(-1));
    assert_eq!(
        call(&mut machine(), &subtract, &[i32::MIN, 1]),
        Ok(i32::MAX)
    );
}

#[test]
fn calls_get_their_arguments_and_leave_other_values_alone() {
    let bytecode = compiled(
        "static int F(int a, int b) { Nothing(); return a - (b - G(1 + a, G(b, 2))) - 4000000000u; } \
         static int G(int a, int b) { 5 + b; return a - b - Zero(); } \
         static int Zero() { return 0; } static void Nothing() { 1 + 2; }",
    );

    // G(30, 2) = 28, G(11, 28) = -17, 10 - (30 + 17) = -37
    let expected = (-37_i32).wrapping_sub(4_000_000_000_u32.cast_signed());
    assert_eq!(call(&mut machine(), &bytecode, &[10, 30]), Ok(expected));
}

#[test]
fn endless_calls_end_at_the_depth_and_the_machine_stays_usable() {
    let endless = compiled("static int F(int a) { return F(a + 1); }");
    let add = compiled("static int Add(int a, int b) { return a + b; }");
    let mut machine = machine();

    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Depth));
    assert_eq!(call(&mut machine, &add, &[2, 3]), Ok(5));
}

#[test]
fn a_failure_tells_what_was_running() {
    let bytecode = compiled(
        "static int F() { return 1 + G(); } static int G() { N(); return 2; } \
         native static void N();",
    );
    let failure = run(&mut machine(), &bytecode, &[]).unwrap_err();

    let running = failure.running.iter().map(|&(function, instruction)| {
        let function = bytecode.loaded().bytecode.function(function).unwrap();
        (function.full_name(), instruction)
    });
    // F loads 1 before it calls G.
    assert_eq!(
        running.collect::<Vec<_>>(),
        [("T.G".to_owned(), 0), ("T.F".to_owned(), 1)]
    );
    assert_eq!(failure.left_out, 0);

    let endless = compiled("static int F() { return F(); }");
    let mut machine = machine();
    machine.max_depth = 103;
    let failure = run(&mut machine, &endless, &[]).unwrap_err();
    assert_eq!((failure.running.len(), failure.left_out), (100, 3));
}

#[test]
fn exactly_as_many_calls_and_instructions_run_as_allowed() {
    // Three nested calls, and seven instructions.
    let bytecode = compiled(
        "static int F() { return G() + 1; } static int G() { return H(); } \
         static int H() { return 1; }",
    );
    let limited = |instructions_left, max_depth| {
        let mut machine = Machine {
            shared: Shared {
                instructions_left,
                max_memory: 1 << 20,
                ..Shared::default()
            },
            max_depth,
            ..Machine::default()
        };
        call(&mut machine, &bytecode, &[])
    };

    // F: call, add, return. G: call, return. H: load, return.
    assert_eq!(limited(7, 3), Ok(2));
    assert_eq!(limited(6, 3), Err(Stop::Instructions));
    assert_eq!(limited(7, 2), Err(Stop::Depth));
    assert_eq!(limited(7, 0), Err(Stop::Depth));
}

#[test]
fn the_values_of_all_calls_have_a_limit() {
    let endless = compiled("static int F(int a) { return F(a + 1); }");
    let mut machine = machine();
    // One function has room for 256 values. Each further call takes one more
    // here, because it starts at the argument of the one before.
    machine.shared.max_memory = (256 + 50) * 8;

    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Memory));
    machine.shared.max_memory += 50 * 8;
    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Depth));
    machine.shared.max_memory = 255 * 8;
    machine.registers.clear();
    machine.shared.register_bytes = 0;
    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Memory));
}

/// The result of an instruction for two numbers. For one that jumps, 1 means
/// that it did.
fn result_of(instruction: Instruction, left: i32, right: i32) -> i32 {
    let (to, from) = (Register(2), Register(2));
    let mut instructions = vec![
        Instruction::LoadInt { to, value: 1 },
        instruction,
        Instruction::LoadInt { to, value: 0 },
        Instruction::ReturnValue { from },
    ];
    let mut copy = instruction;
    if copy.result_mut().is_some() {
        instructions.remove(2);
    }
    let program = assembled(2, 3, instructions);
    call(&mut machine(), &program, &[left, right]).unwrap()
}

#[test]
fn comparisons_tell_the_order_of_two_numbers() {
    let (to, left, right, target) = (Register(2), Register(0), Register(1), 3);
    for (value, jump, expected) in [
        (
            Instruction::EqualInt { to, left, right },
            Instruction::JumpIfEqualInt {
                left,
                right,
                target,
            },
            [0, 1, 0],
        ),
        (
            Instruction::NotEqualInt { to, left, right },
            Instruction::JumpIfNotEqualInt {
                left,
                right,
                target,
            },
            [1, 0, 1],
        ),
        (
            Instruction::LessInt { to, left, right },
            Instruction::JumpIfLessInt {
                left,
                right,
                target,
            },
            [1, 0, 0],
        ),
        (
            Instruction::LessEqualInt { to, left, right },
            Instruction::JumpIfLessEqualInt {
                left,
                right,
                target,
            },
            [1, 1, 0],
        ),
    ] {
        let numbers = [(-1, 2), (2, 2), (i32::MAX, i32::MIN)];
        for instruction in [value, jump] {
            let found = numbers.map(|(left, right)| result_of(instruction, left, right));
            assert_eq!(found, expected, "{instruction:?}");
        }
    }
}

#[test]
fn numbers_without_a_sign_are_calculated_and_compared() {
    let (to, left, right, from) = (Register(2), Register(0), Register(1), Register(0));
    // The highest `uint` and 7, 7 twice, and 7 and the highest.
    let numbers = [(-1, 7), (7, 7), (7, -1)];
    for (instruction, expected) in [
        (
            Instruction::DivUint { to, left, right },
            [613_566_756, 1, 0],
        ),
        (Instruction::RemUint { to, left, right }, [3, 0, 7]),
        (Instruction::OrderUint { to, left, right }, [1, 0, -1]),
        (Instruction::LessUint { to, left, right }, [0, 0, 1]),
        (Instruction::LessEqualUint { to, left, right }, [0, 1, 1]),
        (
            Instruction::JumpIfLessUint {
                left,
                right,
                target: 3,
            },
            [0, 0, 1],
        ),
        (
            Instruction::JumpIfLessEqualUint {
                left,
                right,
                target: 3,
            },
            [0, 1, 1],
        ),
    ] {
        let found = numbers.map(|(left, right)| result_of(instruction, left, right));
        assert_eq!(found, expected, "{instruction:?}");
    }
    for instruction in [
        Instruction::DivUint { to, left, right },
        Instruction::RemUint { to, left, right },
    ] {
        let end = Instruction::ReturnValue { from: to };
        let program = assembled(2, 3, vec![instruction, end]);
        let result = call(&mut machine(), &program, &[1, 0]);
        assert_eq!(result, Err(Stop::DivisionByZero), "{instruction:?}");
    }

    let end = Instruction::ReturnValue { from: to };
    let converted = |instruction, value: u64| {
        let program = assembled(1, 3, vec![instruction, end]);
        run(&mut machine(), &program, &[value]).unwrap()
    };
    let to_double = converted(Instruction::UintToDouble { to, from }, int_to_bits(-1));
    assert_eq!(to_double, 4_294_967_295.0_f64.to_bits());
    let to_uint = converted(Instruction::DoubleToUint { to, from }, 3e9_f64.to_bits());
    assert_eq!(to_uint, 3_000_000_000);
}

#[test]
fn numbers_are_calculated() {
    let (to, left, right, from) = (Register(2), Register(0), Register(1), Register(0));
    for (instruction, expected) in [
        (Instruction::MulInt { to, left, right }, -14),
        (Instruction::DivInt { to, left, right }, -3),
        (Instruction::RemInt { to, left, right }, -1),
        (Instruction::ShlInt { to, left, right }, -28),
        (Instruction::ShrInt { to, left, right }, -2),
        (
            Instruction::ShrUnsignedInt { to, left, right },
            1_073_741_822,
        ),
        (Instruction::AndInt { to, left, right }, 0),
        (Instruction::OrInt { to, left, right }, -5),
        (Instruction::XorInt { to, left, right }, -5),
        (Instruction::OrderInt { to, left, right }, -1),
        (Instruction::NegInt { to, from }, 7),
        (Instruction::NotInt { to, from }, 6),
        (Instruction::AddConstantInt { to, from, value: 9 }, 2),
    ] {
        assert_eq!(result_of(instruction, -7, 2), expected, "{instruction:?}");
    }
    let multiply = Instruction::MulInt { to, left, right };
    assert_eq!(result_of(multiply, 65_536, 65_537), 65_536);
    assert_eq!(
        result_of(Instruction::NegInt { to, from }, i32::MIN, 0),
        i32::MIN
    );
}

#[test]
fn extremes_heed_the_sign_if_there_is_one() {
    let (to, left, right) = (Register(2), Register(0), Register(1));
    let (min, max) = (Extreme::Min, Extreme::Max);
    for (instruction, expected) in [
        (
            Instruction::ExtremeInt {
                to,
                left,
                right,
                which: min,
            },
            -7,
        ),
        (
            Instruction::ExtremeInt {
                to,
                left,
                right,
                which: max,
            },
            2,
        ),
        (
            Instruction::ExtremeUint {
                to,
                left,
                right,
                which: min,
            },
            2,
        ),
        (
            Instruction::ExtremeUint {
                to,
                left,
                right,
                which: max,
            },
            -7,
        ),
        (Instruction::AbsInt { to, from: left }, 7),
    ] {
        let program = assembled(
            2,
            3,
            vec![instruction, Instruction::ReturnValue { from: to }],
        );
        let found = run(&mut machine(), &program, &[int_to_bits(-7), int_to_bits(2)]).unwrap();
        assert_eq!(int_from_bits(found), expected, "{instruction:?}");
    }
}

#[test]
fn fractions_are_calculated() {
    let (to, left, right, from) = (Register(2), Register(0), Register(1), Register(0));
    let calculated = |instruction, left: f64, right: f64| {
        let end = Instruction::ReturnValue { from: to };
        let program = assembled(2, 3, vec![instruction, end]);
        let arguments = [left.to_bits(), right.to_bits()];
        run(&mut machine(), &program, &arguments).unwrap()
    };
    for (instruction, expected) in [
        (Instruction::LoadDouble { to, index: 0 }, 2.5_f64),
        (Instruction::AddDouble { to, left, right }, -5.5),
        (Instruction::SubDouble { to, left, right }, -9.5),
        (Instruction::MulDouble { to, left, right }, -15.0),
        (Instruction::DivDouble { to, left, right }, -3.75),
        (Instruction::RemDouble { to, left, right }, 0.5),
        (Instruction::PowDouble { to, left, right }, 56.25),
        (Instruction::NegDouble { to, from }, 7.5),
        (
            Instruction::Maths {
                to,
                from,
                function: Maths::Floor,
            },
            -8.0,
        ),
        (
            Instruction::ExtremeDouble {
                to,
                left,
                right,
                which: Extreme::Max,
            },
            2.0,
        ),
        (
            Instruction::ExtremeDouble {
                to,
                left,
                right,
                which: Extreme::Min,
            },
            -7.5,
        ),
        (
            Instruction::Direction {
                to,
                y: right,
                x: right,
            },
            45.0,
        ),
    ] {
        let found = f64::from_bits(calculated(instruction, -7.5, 2.0));
        assert_eq!(found.to_bits(), expected.to_bits(), "{instruction:?}");
    }
    let to_int = Instruction::DoubleToInt { to, from };
    assert_eq!(int_from_bits(calculated(to_int, -7.5, 0.0)), -7);
    let to_double = Instruction::IntToDouble { to, from };
    let minus_seven = f64::from_bits(int_to_bits(-7));
    assert_eq!(
        calculated(to_double, minus_seven, 0.0),
        (-7.0_f64).to_bits()
    );

    for (instruction, expected) in [
        (
            Instruction::EqualDouble { to, left, right },
            [0, 0, 1, 0, 0],
        ),
        (Instruction::LikeDouble { to, left, right }, [0, 1, 1, 0, 0]),
        (Instruction::LessDouble { to, left, right }, [1, 1, 0, 0, 0]),
        (
            Instruction::LessEqualDouble { to, left, right },
            [1, 1, 1, 0, 0],
        ),
        (
            Instruction::OrderDouble { to, left, right },
            [-1, -1, 0, 1, 0],
        ),
        (Instruction::IsNotZeroDouble { to, from }, [0, 1, 1, 1, 1]),
    ] {
        let numbers = [0.0, 2.499_99, 2.5, 3.0, f64::NAN];
        let found = numbers.map(|left| int_from_bits(calculated(instruction, left, 2.5)));
        assert_eq!(found, expected, "{instruction:?}");
    }
}

#[test]
fn division_by_0_ends_the_call() {
    let (to, left, right) = (Register(0), Register(0), Register(1));
    for instruction in [
        Instruction::DivInt { to, left, right },
        Instruction::RemInt { to, left, right },
        Instruction::DivDouble { to, left, right },
        Instruction::RemDouble { to, left, right },
    ] {
        let end = Instruction::ReturnValue { from: to };
        let program = assembled(2, 2, vec![instruction, end]);
        let result = call(&mut machine(), &program, &[1, 0]);
        assert_eq!(result, Err(Stop::DivisionByZero));
    }
}

#[test]
fn every_number_but_0_is_true() {
    let (to, from, value, target) = (Register(2), Register(0), Register(0), 3);
    for (instruction, expected) in [
        (Instruction::IsZero { to, from }, [1, 0, 0]),
        (Instruction::IsNotZero { to, from }, [0, 1, 1]),
        (Instruction::JumpIfZero { value, target }, [1, 0, 0]),
        (Instruction::JumpIfNotZero { value, target }, [0, 1, 1]),
        (Instruction::Jump { target }, [1, 1, 1]),
    ] {
        let found = [0, 1, -7].map(|number| result_of(instruction, number, 0));
        assert_eq!(found, expected, "{instruction:?}");
    }
}

#[test]
fn an_endless_jump_is_stopped() {
    let program = assembled(0, 0, vec![Instruction::Jump { target: 0 }]);
    assert_eq!(call(&mut machine(), &program, &[]), Err(Stop::Instructions));
}

/// Each function calls the next one twice, which would take years.
#[test]
fn a_call_that_takes_too_long_is_stopped() {
    let doubling = (0..60).map(|index| {
        let next = index + 1;
        format!("static int F{index}() {{ return F{next}() + F{next}(); }} ")
    });
    let functions = doubling.collect::<String>() + "static int F60() { return 1; }";

    let result = call(&mut machine(), &compiled(&functions), &[]);

    assert_eq!(result, Err(Stop::Instructions));
}

#[test]
fn a_native_function_that_is_missing_is_an_error() {
    let bytecode = compiled("static void F() { N(1); } native static void N(int a);");
    let result = call(&mut machine(), &bytecode, &[]);
    assert_eq!(result, Err(Stop::Broken));
}

/// The verifier refuses these, but even without it nothing would panic.
#[test]
fn faulty_bytecode_is_an_error() {
    let first = Register(0);
    let missing = Instruction::Call {
        function: FunctionId::new(9),
        first,
    };
    for instructions in [
        vec![],
        vec![missing],
        vec![Instruction::LoadInt {
            to: first,
            value: 1,
        }],
    ] {
        let program = assembled(0, 0, instructions);
        assert_eq!(call(&mut machine(), &program, &[]), Err(Stop::Broken));
    }
}

#[test]
fn a_switch_goes_on_at_the_case_of_the_value() {
    let load = |value| {
        let to = Register(0);
        let end = Instruction::ReturnValue { from: to };
        [Instruction::LoadInt { to, value }, end]
    };
    let switch = Instruction::Switch {
        value: Register(0),
        index: 0,
    };
    let instructions = [&[switch][..], &load(10), &load(20), &load(30)].concat();
    let program = assembled(1, 1, instructions);

    for (value, expected) in [
        (i32::MIN, 20),
        (-1, 10),
        (4, 20),
        (i32::MAX, 10),
        (0, 30),
        (i32::MIN + 1, 30),
        (5, 30),
    ] {
        assert_eq!(call(&mut machine(), &program, &[value]), Ok(expected));
    }
}

#[test]
fn several_values_are_returned_in_line() {
    let program = assembled(
        2,
        4,
        vec![
            Instruction::AddInt {
                to: Register(2),
                left: Register(0),
                right: Register(1),
            },
            Instruction::ReturnValues {
                first: Register(1),
                count: 3,
            },
        ],
    );
    let results = run_all(&mut machine(), &program, &[4, 5]).unwrap();
    assert_eq!(results[..3], [5, 9, 0]);
}

/// Creates a `Pair` and another object of the class, sets both fields of the
/// first to the parameters, and gives their difference.
fn pair(class: usize) -> Program {
    let [left, right, object, other] = [0, 1, 2, 3].map(Register);
    let class = ClassId::new(class);
    let store = |object, field, from| Instruction::StoreField {
        object,
        field,
        from,
    };
    let load = |to, field| Instruction::LoadField { to, object, field };
    let code = vec![
        Instruction::New {
            to: object,
            class: ClassId::new(1),
        },
        Instruction::New { to: other, class },
        store(object, 0, left),
        store(object, 1, right),
        store(other, 0, right),
        load(left, 0),
        load(right, 1),
        Instruction::SubInt {
            to: left,
            left,
            right,
        },
        Instruction::ReturnValue { from: left },
    ];
    assembled(2, 4, code)
}

#[test]
fn objects_keep_their_fields_apart() {
    let mut machine = machine();

    assert_eq!(call(&mut machine, &pair(1), &[7, 5]), Ok(2));
    assert_eq!(call(&mut machine, &pair(1), &[-1, 5]), Ok(-6));
    // An object without fields shows a fault in Bloodstone, not in a script.
    assert_eq!(call(&mut machine, &pair(0), &[7, 5]), Err(Stop::Broken));
}

#[test]
fn an_object_knows_the_name_of_its_class() {
    let [object, name] = [0, 1].map(Register);
    let asked = |first: Instruction| {
        let ask = Instruction::ClassName { to: name, object };
        let back = Instruction::ReturnValue { from: name };
        assembled(0, 2, vec![first, ask, back])
    };
    let class = ClassId::new(1);
    let made = asked(Instruction::New { to: object, class });
    let null = asked(Instruction::LoadInt {
        to: object,
        value: 0,
    });

    assert_eq!(call(&mut machine(), &made, &[]), Ok(7));
    assert_eq!(call(&mut machine(), &null, &[]), Err(Stop::NullObject));
}

#[test]
fn the_fields_of_null_cannot_be_used() {
    let [value, object] = [0, 1].map(Register);
    let null = Instruction::LoadInt {
        to: object,
        value: 0,
    };
    let load = Instruction::LoadField {
        to: value,
        object,
        field: 0,
    };
    let store = Instruction::StoreField {
        object,
        field: 0,
        from: value,
    };
    let back = Instruction::ReturnValue { from: value };
    let mut machine = machine();

    for instruction in [load, store] {
        let program = assembled(1, 2, vec![null, instruction, back]);
        // Also once there are objects.
        for _ in 0..2 {
            assert_eq!(call(&mut machine, &program, &[1]), Err(Stop::NullObject));
            assert_eq!(call(&mut machine, &pair(1), &[7, 5]), Ok(2));
        }
    }
}

#[test]
fn a_float_field_has_32_bits() {
    let r0 = Register(0);
    let program = assembled(
        1,
        1,
        vec![
            Instruction::LoadDouble { to: r0, index: 1 },
            Instruction::DoubleToFloat { to: r0, from: r0 },
            Instruction::ReturnValue { from: r0 },
        ],
    );
    assert_eq!(
        f64::from_bits(run(&mut machine(), &program, &[0]).unwrap()),
        f64::from(0.1_f32)
    );
}

#[test]
fn objects_count_as_memory() {
    let r0 = Register(0);
    let class = ClassId::new(1);
    let endless = vec![
        Instruction::New { to: r0, class },
        Instruction::Jump { target: 0 },
    ];
    let mut machine = machine();

    assert_eq!(
        call(&mut machine, &assembled(1, 1, endless), &[0]),
        Err(Stop::Memory)
    );
    let one = size_of::<u64>() * 2;
    let used = machine.shared.objects.bytes() + machine.registers.len() * size_of::<u64>();
    assert!(used <= machine.shared.max_memory);
    assert!(
        machine.shared.objects.bytes() > machine.shared.max_memory / 2
            && one < machine.shared.max_memory
    );
    // They stay after the call, so there is no room for the registers either.
    machine.registers.clear();
    machine.shared.register_bytes = 0;
    machine.shared.max_memory = machine.shared.objects.bytes() + 255 * 8;
    let add = compiled("static int Add(int a, int b) { return a + b; }");
    assert_eq!(call(&mut machine, &add, &[2, 3]), Err(Stop::Memory));
    machine.shared.max_memory += 8;
    assert_eq!(call(&mut machine, &add, &[2, 3]), Ok(5));
}

/// Lets instructions use the place in register 1, which is that of register 0, of
/// a field, of nothing, or of an element. Then gives what lies there.
fn at_place(kind: u8, instructions: &[Instruction]) -> Program {
    let [value, place, object, from] = [0, 1, 2, 3].map(Register);
    let mut code = vec![
        Instruction::New {
            to: object,
            class: ClassId::new(1),
        },
        Instruction::StoreField {
            object,
            field: 1,
            from: value,
        },
        Instruction::LoadInt { to: from, value: 0 },
        match kind {
            0 => Instruction::PlaceOfRegister {
                to: place,
                from: value,
            },
            1 => Instruction::PlaceOfField {
                to: place,
                object,
                field: 1,
            },
            2 => Instruction::PlaceOfField {
                to: place,
                object: from,
                field: 1,
            },
            _ => Instruction::LoadInt {
                to: object,
                value: 0,
            },
        },
    ];
    if kind == 3 {
        code.extend([
            Instruction::OpenArray {
                to: object,
                layout: LayoutId(0),
            },
            Instruction::LoadInt { to: from, value: 7 },
            Instruction::PlaceOfElement {
                to: place,
                array: object,
                index: from,
            },
            Instruction::StorePlace {
                place,
                field: 0,
                from: value,
            },
            Instruction::LoadElement {
                to: value,
                array: object,
                index: from,
            },
            // The place must not be that of the register.
            Instruction::LoadInt {
                to: value,
                value: 0,
            },
        ]);
    }
    code.extend(instructions);
    code.push(Instruction::LoadPlace {
        to: value,
        place,
        field: 0,
    });
    code.push(Instruction::ReturnValue { from: value });
    assembled(1, 4, code)
}

#[test]
fn a_place_is_read_and_set() {
    let (place, from) = (Register(1), Register(3));
    let set = [
        Instruction::LoadInt { to: from, value: 9 },
        Instruction::StorePlace {
            place,
            field: 0,
            from,
        },
    ];
    for kind in [0, 1, 3] {
        assert_eq!(
            call(&mut machine(), &at_place(kind, &[]), &[-5]),
            Ok(-5),
            "{kind}"
        );
        assert_eq!(
            call(&mut machine(), &at_place(kind, &set), &[-5]),
            Ok(9),
            "{kind}"
        );
    }
}

#[test]
fn nothing_is_read_or_set_without_a_place() {
    let (place, from) = (Register(1), Register(3));
    let to = from;
    let moved = Instruction::MovePlace {
        to: place,
        place,
        field: 1,
    };
    let load = Instruction::LoadPlaceObject {
        to,
        place,
        field: 0,
    };
    let store = Instruction::StorePlace {
        place,
        field: 0,
        from,
    };
    for instructions in [&[][..], &[moved], &[load], &[store]] {
        let program = at_place(2, instructions);
        let result = call(&mut machine(), &program, &[1]);
        assert_eq!(result, Err(Stop::NullObject), "{instructions:?}");
    }
    // Such a field does not exist, which is never compiled.
    for kind in [0, 1] {
        let program = at_place(
            kind,
            &[Instruction::MovePlace {
                to: place,
                place,
                field: u16::MAX,
            }],
        );
        let result = call(&mut machine(), &program, &[1]);
        assert_eq!(result, Err(Stop::Broken), "{kind}");
    }
}

#[test]
fn a_place_lies_further_on_and_forgets_destroyed_objects() {
    let [other, place, object, to] = [0, 1, 2, 3].map(Register);
    let class = ClassId::new(1);
    // The first field of an object tells whether it is destroyed.
    let program = |is_destroyed, from| {
        let field = u16::from(from == object);
        let code = vec![
            Instruction::New { to: object, class },
            Instruction::New { to: other, class },
            Instruction::LoadInt {
                to,
                value: is_destroyed,
            },
            Instruction::StoreField {
                object: other,
                field: 0,
                from: to,
            },
            Instruction::StoreField {
                object,
                field: 1,
                from: other,
            },
            if from == object {
                Instruction::PlaceOfField {
                    to: place,
                    object,
                    field: 0,
                }
            } else {
                Instruction::PlaceOfRegister { to: place, from }
            },
            Instruction::LoadPlaceObject { to, place, field },
            Instruction::ReturnValue { from: to },
        ];
        assembled(0, 4, code)
    };
    for from in [other, object] {
        assert_eq!(call(&mut machine(), &program(0, from), &[]), Ok(2));
        assert_eq!(call(&mut machine(), &program(1, from), &[]), Ok(0));
    }
}

#[test]
fn places_are_compared_as_a_whole() {
    let [first, second, object, to] = [0, 1, 2, 3].map(Register);
    let class = ClassId::new(1);
    let of = |to, field| Instruction::PlaceOfField { to, object, field };
    let of_register = |to, from| Instruction::PlaceOfRegister { to, from };
    let equal = |places: [Instruction; 3]| {
        let mut code = vec![Instruction::New { to: object, class }];
        code.extend(places);
        code.push(Instruction::EqualPlace {
            to,
            left: first,
            right: second,
        });
        code.push(Instruction::ReturnValue { from: to });
        let mut machine = machine();
        call(&mut machine, &assembled(0, 4, code), &[]).unwrap()
    };
    let another = Instruction::New { to: object, class };
    let same = Instruction::LoadInt { to, value: 0 };
    assert_eq!(equal([of(first, 1), of(second, 1), same]), 1);
    assert_eq!(equal([of(first, 1), of(second, 0), same]), 0);
    assert_eq!(equal([of(first, 1), another, of(second, 1)]), 0);
    assert_eq!(
        equal([of_register(first, to), of_register(second, to), same]),
        1
    );
    assert_eq!(
        equal([of_register(first, to), of_register(second, object), same]),
        0
    );
    assert_eq!(equal([of_register(first, to), of(second, 0), same]), 0);
}

#[test]
fn places_that_differ_in_their_upper_half_are_not_the_same() {
    let bits = [
        super::Place::Field(1, 1).to_bits(),
        super::Place::Field(1 + (1 << 14), 1).to_bits(),
    ];
    assert_eq!(int_from_bits(bits[0]), int_from_bits(bits[1]));
    let [left, right, to] = [0, 1, 2].map(Register);
    let code = vec![
        Instruction::EqualPlace { to, left, right },
        Instruction::ReturnValue { from: to },
    ];
    let program = assembled(2, 3, code);
    assert_eq!(run(&mut machine(), &program, &bits).unwrap(), 0);
    assert_eq!(
        run(&mut machine(), &program, &[bits[0], bits[0]]).unwrap(),
        1
    );
}

#[test]
fn a_function_cannot_give_the_place_of_its_own_register() {
    let place = Register(1);
    let check = [Instruction::CheckPlace { place }];
    let result = |kind| call(&mut machine(), &at_place(kind, &check), &[4]);
    assert_eq!(result(0), Err(Stop::OwnStruct));
    // An object is still there afterwards, and nowhere is fine too until it is used.
    assert_eq!(result(1), Ok(4));
    assert_eq!(result(2), Err(Stop::NullObject));
}

/// Runs instructions in 12 registers that start with 10 to 14, and gives the
/// first 8 of them afterwards.
fn rows(instructions: &[Instruction]) -> Result<[u64; 8], Stop> {
    let mut code = instructions.to_vec();
    code.push(Instruction::ReturnValues {
        first: Register(0),
        count: 8,
    });
    let results = run_all(
        &mut machine(),
        &assembled(5, 12, code),
        &[10, 11, 12, 13, 14],
    );
    results.map_err(|failure| failure.stop)
}

#[test]
fn rows_are_moved_even_if_they_overlap() {
    let moved = |to, from, width| {
        let (to, from) = (Register(to), Register(from));
        rows(&[Instruction::MoveRow { to, from, width }]).unwrap()
    };
    assert_eq!(moved(0, 3, 2), [13, 14, 12, 13, 14, 0, 0, 0]);
    assert_eq!(moved(1, 0, 3), [10, 10, 11, 12, 14, 0, 0, 0]);
    assert_eq!(moved(0, 1, 4), [11, 12, 13, 14, 14, 0, 0, 0]);
}

#[test]
fn rows_of_fields_are_stored_and_loaded() {
    let object = Register(8);
    let create = |class| Instruction::New {
        to: object,
        class: ClassId::new(class),
    };
    let null = Instruction::LoadInt {
        to: object,
        value: 0,
    };
    let (place, field) = (Register(9), 1);
    let place_of = Instruction::PlaceOfField {
        to: place,
        object,
        field: 0,
    };
    let store = |field| Instruction::StoreFields {
        object,
        field,
        from: Register(3),
        width: 2,
    };
    let load = |field| Instruction::LoadFields {
        to: Register(1),
        object,
        field,
        width: 2,
    };
    let store_place = |field| Instruction::StorePlaces {
        place,
        field,
        from: Register(3),
        width: 2,
    };
    let load_place = |field| Instruction::LoadPlaces {
        to: Register(1),
        place,
        field,
        width: 2,
    };
    let expected = [10, 13, 14, 13, 14, 0, 0, 0];
    for [store, load] in [
        [store(0), load(0)],
        [store_place(0), load(0)],
        [store(0), load_place(0)],
    ] {
        let found = rows(&[create(1), place_of, store, load]);
        assert_eq!(found, Ok(expected), "{store:?}");
        let found = rows(&[null, place_of, store, load]);
        assert_eq!(found, Err(Stop::NullObject), "{store:?}");
        let found = rows(&[null, place_of, load]);
        assert_eq!(found, Err(Stop::NullObject), "{load:?}");
    }
    // The object has only 2 fields, which shows a fault in Bloodstone.
    for instruction in [
        store(field),
        load(field),
        store_place(field),
        load_place(field),
    ] {
        let found = rows(&[create(1), place_of, instruction]);
        assert_eq!(found, Err(Stop::Broken), "{instruction:?}");
    }
}

#[test]
fn rows_behind_a_place_can_be_registers() {
    let place = Register(9);
    let place_of = Instruction::PlaceOfRegister {
        to: place,
        from: Register(0),
    };
    let store = Instruction::StorePlaces {
        place,
        field: 1,
        from: Register(3),
        width: 2,
    };
    let load = Instruction::LoadPlaces {
        to: Register(5),
        place,
        field: 1,
        width: 3,
    };
    let expected = [10, 13, 14, 13, 14, 13, 14, 13];
    assert_eq!(rows(&[place_of, store, load]), Ok(expected));
    for instruction in [store, load] {
        let faulty = Instruction::LoadInt {
            to: place,
            // The place of a register that no function has.
            value: 1_000_000 << 2 | 1,
        };
        assert_eq!(rows(&[faulty, instruction]), Err(Stop::Broken));
    }
}

/// The scripts that test themselves do so here while every unused text is freed
/// at once, which shows if one of them was still needed.
#[test]
fn no_text_is_freed_too_early() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/scripts/run/text");
    let mut natives = Natives::new();
    natives.add(
        "Test",
        "Equal",
        |call: &mut Call<(i32, i32)>, a: i32, b: i32| {
            let differs = i32::from(a != b);
            let (count, differing) = *call.host();
            *call.host() = (count + 1, differing + differs);
            Ok(())
        },
    );
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        let program = of_script(&format!(
            "class Test {{ native static void Equal(int a, int b); }} {text}"
        ));
        let limits = Limits::default().with_instructions(10_000_000);
        let mut session = Session::start(&program, &natives, limits).unwrap();
        let run = program.function::<(), ()>("Checks", "Run").unwrap();
        let mut found = (0, 0);
        ALWAYS_DUE.set(true);
        let result = session.call(&run, (), &mut found);
        ALWAYS_DUE.set(false);
        result.unwrap();
        assert!(found.0 > 5 && found.1 == 0, "{}: {found:?}", path.display());
    }
}

#[test]
fn texts_of_the_host_are_not_freed_for_each_other() {
    let program = of_script(
        "class T {
            native static string, string Both(string a, string b, out string c);
            static string F(string a, string b) {
                string own = a .. \"+\", given;
                string x, y; [x, y] = Both(b .. \"!\", a .. \"?\", given);
                return own .. x .. y .. given .. a .. b;
            }
        }",
    );
    let mut natives = Natives::new();
    let both = |call: &mut Call<()>, a: String, b: String, c: Out<String>| {
        call.set(c, format!("<{a}"))?;
        call.set(c, format!("{}{b}>", call.get(c)?))?;
        Ok((format!("1{a}"), format!("2{b}")))
    };
    natives.add("T", "Both", both);
    let mut session = Session::start(&program, &natives, Limits::default()).unwrap();
    let run = program.function::<(String, String), String>("T", "F");
    let run = run.unwrap();

    ALWAYS_DUE.set(true);
    for _ in 0..3 {
        let result = session.call(&run, ("ab".to_owned(), "cd".to_owned()), &mut ());
        assert_eq!(result.as_deref(), Ok("ab+1cd!2ab?<cd!ab?>abcd"));
    }
    ALWAYS_DUE.set(false);
}

// A larger result made all calls of functions about 8 % slower.
#[test]
fn the_result_of_the_loop_is_small() {
    assert!(size_of::<Stop>() <= 16);
    assert!(size_of::<Result<super::Step, Stop>>() <= 24);
}

/// Creates as many arrays as the first argument tells and keeps only the last one, and
/// another one in an object.
fn many_arrays() -> Program {
    let (r0, r1, r2, r3) = (Register(0), Register(1), Register(2), Register(3));
    let layout = LayoutId(0);
    let load = |to| Instruction::LoadArray {
        to,
        object: r2,
        field: 1,
        layout,
    };
    let instructions = vec![
        Instruction::New {
            to: r2,
            class: ClassId::new(1),
        },
        load(r3),
        Instruction::LoadInt { to: r1, value: 0 },
        Instruction::OpenArray { to: r1, layout },
        Instruction::AddConstantInt {
            to: r0,
            from: r0,
            value: -1,
        },
        Instruction::JumpIfNotZero {
            value: r0,
            target: 2,
        },
        // That of the object is still the same.
        Instruction::Move { to: r1, from: r3 },
        load(r3),
        Instruction::SubInt {
            to: r0,
            left: r1,
            right: r3,
        },
        Instruction::ReturnValue { from: r0 },
    ];
    let program = assembled(1, 4, instructions);
    program.loaded().bytecode.verify().unwrap();
    program
}

#[test]
fn unused_arrays_are_freed_during_a_call() {
    let program = many_arrays();
    let machine = |max_memory| {
        let mut machine = machine();
        machine.shared.max_memory = max_memory;
        machine
    };
    for is_always_due in [false, true] {
        let mut machine = machine(8 * 1024);
        ALWAYS_DUE.set(is_always_due);
        let result = call(&mut machine, &program, &[1000]);
        ALWAYS_DUE.set(false);
        assert_eq!(result, Ok(0));
        assert!(machine.shared.arrays.bytes() > 1600);
    }
    // Enough for the registers and one array, but not for a second one, and then not even
    // for the first one.
    for max_memory in [2048 + 1700, 2048 + 600] {
        let result = call(&mut machine(max_memory), &program, &[1]);
        assert_eq!(result, Err(Stop::Memory));
    }
}

#[test]
fn an_array_of_null_is_an_error() {
    let to = Register(0);
    let (object, field, layout) = (to, 1, LayoutId(0));
    let load = Instruction::LoadArray {
        to,
        object,
        field,
        layout,
    };
    let program = assembled(1, 1, vec![load, Instruction::ReturnValue { from: to }]);
    assert_eq!(call(&mut machine(), &program, &[0]), Err(Stop::NullObject));
}

#[test]
fn an_element_is_read() {
    let [value, array, index] = [0, 1, 2].map(Register);
    let layout = LayoutId(0);
    let code = vec![
        Instruction::LoadInt {
            to: array,
            value: 0,
        },
        Instruction::OpenArray { to: array, layout },
        Instruction::PlaceOfElement {
            to: index,
            array,
            index: value,
        },
        Instruction::StorePlace {
            place: index,
            field: 0,
            from: value,
        },
        Instruction::LoadElement {
            to: index,
            array,
            index: value,
        },
        Instruction::ReturnValue { from: index },
    ];
    let program = assembled(1, 3, code);
    assert_eq!(call(&mut machine(), &program, &[99]), Ok(99));
    for index in [100, -1] {
        let result = call(&mut machine(), &program, &[index]);
        assert_eq!(result, Err(Stop::Outside { index, size: 100 }));
    }
}

#[test]
fn an_array_grows_during_a_call() {
    let [count, array, size] = [0, 1, 2].map(Register);
    let push = Instruction::Array {
        to: size,
        array,
        from: count,
        function: ArrayFunction::Push,
    };
    let code = vec![
        Instruction::LoadInt {
            to: array,
            value: 0,
        },
        Instruction::OpenArray {
            to: array,
            layout: LayoutId(0),
        },
        push,
        Instruction::AddConstantInt {
            to: count,
            from: count,
            value: -1,
        },
        Instruction::JumpIfNotZero {
            value: count,
            target: 2,
        },
        Instruction::ReturnValue { from: size },
    ];
    let program = assembled(1, 3, code);
    for is_always_due in [false, true] {
        let mut machine = machine();
        ALWAYS_DUE.set(is_always_due);
        let result = call(&mut machine, &program, &[30_000]);
        ALWAYS_DUE.set(false);
        assert_eq!(result, Ok(100 + 29_999));
    }
    // Before the memory is full, the array is not larger than it has to be.
    let mut machine = machine();
    machine.shared.max_memory = 1 << 16;
    assert_eq!(call(&mut machine, &program, &[1 << 20]), Err(Stop::Memory));
    assert!(machine.shared.available() < 2048 + 64);
}
