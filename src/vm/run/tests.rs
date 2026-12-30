use super::super::program::Program;
use super::{Failure, Linked, Machine, Stop, int_from_bits, int_to_bits};
use crate::bytecode::{Bytecode, Code, Function, Instruction, Register};
use crate::check::check;
use crate::compile::compile;
use crate::error::Errors;
use crate::parse::parse;
use crate::resolve::{Index, resolve};
use crate::source::{Sources, Span};
use crate::types::{FunctionId, Signature};

fn compiled(functions: &str) -> Program {
    let text = format!("class T {{ {functions} }}");
    let mut sources = Sources::default();
    let whole = sources.add("a.zs", &text).unwrap();
    let mut errors = Errors::default();
    let trees = vec![parse(&text, whole.start, &mut errors)];
    let resolved = resolve(trees, &mut errors);
    let bodies = check(&resolved, &mut errors);
    let bytecode = compile(&resolved, &bodies, &mut errors);
    errors.finish(&sources).unwrap();
    bytecode.verify().unwrap();
    Program::new(resolved.index, bytecode, sources)
}

fn machine() -> Machine {
    Machine {
        instructions_left: 1_000_000,
        max_depth: 100,
        max_memory: 1 << 20,
        ..Machine::default()
    }
}

/// Calls the first function, without any functions of a host.
fn run(machine: &mut Machine, program: &Program, arguments: &[u64]) -> Result<u64, Failure> {
    let linked = Linked {
        program,
        natives: &[],
    };
    machine.call(linked, FunctionId::new(0), 0, arguments, &mut ())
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
    // Three nested calls, and eight instructions.
    let bytecode = compiled(
        "static int F() { return G() + 1; } static int G() { return H(); } \
         static int H() { return 1; }",
    );
    let limited = |instructions_left, max_depth| {
        let mut machine = Machine {
            instructions_left,
            max_depth,
            max_memory: 1 << 20,
            ..Machine::default()
        };
        call(&mut machine, &bytecode, &[])
    };

    // F: call, load, add, return. G: call, return. H: load, return.
    assert_eq!(limited(8, 3), Ok(2));
    assert_eq!(limited(7, 3), Err(Stop::Instructions));
    assert_eq!(limited(8, 2), Err(Stop::Depth));
    assert_eq!(limited(8, 0), Err(Stop::Depth));
}

#[test]
fn the_values_of_all_calls_have_a_limit() {
    let endless = compiled("static int F(int a) { return F(a + 1); }");
    let mut machine = machine();
    // One function has room for 256 values. Each further call takes one more
    // here, because it starts at the argument of the one before.
    machine.max_memory = (256 + 50) * 8;

    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Memory));
    machine.max_memory += 50 * 8;
    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Depth));
    machine.max_memory = 255 * 8;
    machine.registers.clear();
    assert_eq!(call(&mut machine, &endless, &[0]), Err(Stop::Memory));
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
        let bytecode = Bytecode {
            functions: vec![Function {
                class: "T".into(),
                name: "F".to_owned(),
                span: Span::default(),
                signature: Signature {
                    parameters: Vec::new(),
                    result: None,
                },
                code: Some(Code {
                    registers: 0,
                    spans: vec![Span::default(); instructions.len()],
                    instructions,
                }),
            }],
        };
        let program = Program::new(Index::default(), bytecode, Sources::default());
        assert_eq!(call(&mut machine(), &program, &[]), Err(Stop::Broken));
    }
}
