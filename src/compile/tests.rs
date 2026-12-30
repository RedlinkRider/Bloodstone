use super::compile;
use crate::check::check;
use crate::error::Errors;
use crate::parse::parse;
use crate::resolve::resolve;
use crate::source::Sources;

/// The listing of all functions, or the errors, after checking that the
/// bytecode is valid.
fn listing(text: &str) -> Result<String, String> {
    let mut sources = Sources::default();
    let whole = sources.add("a.zs", text).unwrap();
    let mut errors = Errors::default();
    let trees = vec![parse(text, whole.start, &mut errors)];
    let resolved = resolve(trees, &mut errors);
    let bodies = check(&resolved, &mut errors);
    let bytecode = compile(&resolved, &bodies, &mut errors);
    errors.finish(&sources).map_err(|error| error.to_string())?;
    assert_eq!(bytecode.verify(), Ok(()));
    let mut listing = String::new();
    for function in &bytecode.functions {
        bytecode.list(function, &sources, &mut listing).unwrap();
    }
    Ok(listing)
}

/// The instructions of a function with the parameters `a` and `b`, without
/// their places.
fn instructions(body: &str) -> Vec<String> {
    let text = format!(
        "class T {{ static int Zero() {{ return 0; }} \
         static int G(int a, int b) {{ return a; }} \
         static int F(int a, int b) {{ {body} }} }}"
    );
    let listing = listing(&text).unwrap();
    let (_, own) = listing.split_once("int T.F(int r0, int r1)\n").unwrap();
    let words = own.lines().map(|line| line.split_whitespace().skip(2));
    words.map(|it| it.collect::<Vec<_>>().join(" ")).collect()
}

#[test]
fn the_samples_are_compiled() {
    let add = "int Numbers.Add(int r0, int r1)
   0  a.zs:5  add.int   r2 = r0 + r1
   1  a.zs:5  return    r2
";
    let rules = "native void Rules.Hurt(int r0)
void Rules.Attack(int r0, int r1)
   0  a.zs:8  sub.int   r2 = r0 - r1
   1  a.zs:8  native    Rules.Hurt(r2)
   2  a.zs:9  return
";
    assert_eq!(listing(include_str!("../../samples/add.zs")).unwrap(), add);
    assert_eq!(
        listing(include_str!("../../samples/rules.zs")).unwrap(),
        rules
    );
}

#[test]
fn arguments_stand_in_a_row() {
    let expected = [
        "load.int r3 = 1",
        "move r2 = r0",
        "call r2 = T.G(r2, r3)",
        "return r2",
    ];
    assert_eq!(instructions("return G(a, 1);"), expected);
}

#[test]
fn values_wait_behind_the_parameters_and_make_room() {
    let expected = [
        "add.int r2 = r1 - 1",
        "sub.int r2 = r0 - r2",
        "load.int r3 = 1",
        "add.int r3 = r3 + r0",
        "load.int r5 = 2",
        "move r4 = r1",
        "call r4 = T.G(r4, r5)",
        "call r3 = T.G(r3, r4)",
        "add.int r2 = r2 + r3",
        "return r2",
    ];
    let body = "return a - (b - 1) + G(1 + a, G(b, 2));";
    assert_eq!(instructions(body), expected);
}

#[test]
fn each_statement_starts_with_free_registers() {
    let expected = [
        "load.int r2 = 1",
        "call r2 = T.Zero()",
        "add.int r2 = r2 - 7",
        "return r2",
    ];
    assert_eq!(instructions("1; b; return Zero() - 7;"), expected);
}

#[test]
fn variables_keep_a_register_until_their_block_ends() {
    let body = "{ int c = a + b; c = c - b; } int d; int e = d; e = Zero(); return e;";
    let expected = [
        "add.int r2 = r0 + r1",
        "sub.int r2 = r2 - r1",
        "load.int r2 = 0",
        "move r3 = r2",
        "call r4 = T.Zero()",
        "move r3 = r4",
        "return r3",
    ];
    assert_eq!(instructions(body), expected);
}

#[test]
fn an_assignment_whose_value_is_used_keeps_it() {
    let expected = [
        "add.int r2 = r0 + r1",
        "move r1 = r2",
        "move r0 = r2",
        "return r0",
    ];
    // The last one could be left out, but not the first.
    assert_eq!(instructions("a = b = a + b; return a;"), expected);
}

#[test]
fn a_condition_jumps_around_what_it_rules_out() {
    let expected = [
        "jump.int 3 if r1 <= r0",
        "add.int r0 = r0 + 1",
        "jump 5",
        "jump 5 if !r1",
        "load.int r0 = 2",
        "return r0",
    ];
    let body = "if (a < b) a = a + 1; else if (b) a = 2; return a;";
    assert_eq!(instructions(body), expected);
}

#[test]
fn the_parts_of_a_condition_jump_at_once() {
    let expected = [
        "jump 5 if !r0",
        "jump.int 5 if r1 == r0",
        "jump.int 5 if r1 < r0",
        "load.int r2 = 1",
        "return r2",
        "jump 8 if !r0",
        "move r2 = r1",
        "jump 9",
        "load.int r2 = 3",
        "return r2",
    ];
    let body = "if (a && !(b == a || a > b)) return 1; return a ? b : 3;";
    assert_eq!(instructions(body), expected);
}

#[test]
fn a_round_of_a_loop_has_one_jump() {
    let expected = [
        "load.int r2 = 0",
        "jump 4",
        "add.int r0 = r0 + r2",
        "add.int r2 = r2 + 1",
        "jump.int 2 if r2 < r1",
        "return r0",
    ];
    let body = "for (int i = 0; i < b; i = i + 1) a = a + i; return a;";
    assert_eq!(instructions(body), expected);
}

#[test]
fn a_loop_without_a_condition_only_jumps() {
    let expected = [
        "load.int r2 = 1",
        "load.int r2 = 2",
        "load.int r2 = 3",
        "jump 0",
        "return r0",
    ];
    assert_eq!(instructions("for (;; 2, 3) 1; return a;"), expected);
}

#[test]
fn a_variable_is_changed_in_its_register() {
    let expected = [
        "add.int r0 = r0 + 1",
        "mul.int r0 = r0 * r1",
        "add.int r0 = r0 - 3",
        "move r2 = r0",
        "add.int r0 = r0 - 1",
        "return r2",
    ];
    assert_eq!(instructions("a++; a *= b; a -= 3; return a--;"), expected);
}

#[test]
fn an_int_is_converted_once_and_a_constant_while_loading() {
    let expected = [
        "to.dbl r2 = int r0",
        "load.dbl r3 = 2.0",
        "mul.dbl r2 = r2 * r3",
        "to.dbl r3 = int r0",
        "add.dbl r3 = r3 + r2",
        "to.int r0 = double r3",
        "load.dbl r3 = 1.0",
        "add.dbl r2 = r2 + r3",
        "less.dbl r3 = r2 <= r2",
        "jump 11 if r3",
        "load.int r0 = 1",
        "return r0",
    ];
    let body = "double c = a * 2.0; a += c; c++; if (c > c) a = 1; return a;";
    assert_eq!(instructions(body), expected);
}

#[test]
fn constants_are_calculated_while_loading() {
    let expected = ["add.int r2 = r0 + 7", "return r2"];
    assert_eq!(instructions("return a + (1 + 2 * 3);"), expected);
    // Nothing remains of the part that is not needed.
    let expected = ["load.int r2 = 1", "return r2"];
    assert_eq!(instructions("return -G(a, Zero()) || !0;"), expected);
    assert_eq!(instructions("return (a += Zero()) || !0;"), expected);
    assert_eq!(instructions("return double(-Zero()) || !0;"), expected);
}

#[test]
fn a_function_has_at_most_256_registers() {
    let nested = |levels| {
        let (open, close) = ("-a + (".repeat(levels), ")".repeat(levels));
        listing(&format!(
            "class T {{ static int F(int a, int b) {{ return {open}-b{close}; }} }}"
        ))
    };
    let parameters = |count| {
        let list: Vec<_> = (0..count).map(|index| format!("int p{index}")).collect();
        let list = list.join(", ");
        listing(&format!("class T {{ static void F({list}) {{}} }}"))
    };
    let refused = "a.zs:1: the function needs more than 256 values at the same time";

    assert!(nested(253).is_ok());
    assert_eq!(nested(254).unwrap_err(), refused);
    assert!(parameters(256).is_ok());
    assert_eq!(parameters(257).unwrap_err(), refused);
}

#[test]
fn a_switch_is_one_jump_and_its_variables_are_set_before() {
    let body = "switch (a) { case 7: int x = b + 1; return x; case -2: a = 3; } return a;";
    let expected = [
        "load.int r2 = 0",
        "switch r0: -2 to 4, 7 to 2, otherwise 5",
        "add.int r2 = r1 + 1",
        "return r2",
        "load.int r0 = 3",
        "return r0",
    ];
    assert_eq!(instructions(body), expected);
}
