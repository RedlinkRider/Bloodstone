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
    let checked = check(&resolved, &mut errors);
    let bytecode = compile(&resolved, &checked, &mut errors);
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

/// The registers behind the parameters belong to `s`.
#[test]
fn a_struct_is_as_fast_as_variables() {
    let of_struct = |body: &str| {
        let text = format!(
            "struct S {{ int x, y; float f; }} class T {{ static int F(int a) {{ S s; {body} }} }}"
        );
        let listing = listing(&text).unwrap();
        let words = listing.lines().skip(4);
        let words = words.map(|line| {
            line.split_whitespace()
                .skip(2)
                .collect::<Vec<_>>()
                .join(" ")
        });
        words.collect::<Vec<_>>()
    };
    let expected = [
        "add.int r1 = r0 + 1",
        "add.int r2 = r1 + 2",
        "add.int r1 = r1 + 1",
        "return r1",
    ];
    let body = "s.x = a + 1; s.y = s.x + 2; s.x++; return s.x;";
    assert_eq!(of_struct(body), expected);
    // Only here is the old value needed after the change.
    let expected = [
        "move r4 = r1",
        "move r1 = r0",
        "add.int r4 = r4 + r0",
        "return r4",
    ];
    assert_eq!(of_struct("return s.x + (s.x = a);"), expected);
    let expected = [
        "load.dbl r4 = 1.0",
        "add.dbl r4 = r3 + r4",
        "to.float r3 = r4",
        "return r0",
    ];
    assert_eq!(of_struct("s.f += 1; return a;"), expected);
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
    let refused = "a.zs:1: a function can have at most 256 parameters";
    // Loading stops at the first of these errors.
    assert!(parameters(257).unwrap_err().ends_with(refused));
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

#[test]
fn several_results_are_not_copied_more_than_needed() {
    let compiled = |body: &str| {
        let text = format!(
            "class T {{ static int, int Two() {{ return 1, 2; }} static int, int F(int a) {{ {body} }} }}"
        );
        let listing = listing(&text).unwrap();
        let (_, own) = listing.split_once("int, int T.F(int r0)\n").unwrap();
        let words = own.lines().map(|line| line.split_whitespace().skip(2));
        words
            .map(|it| it.collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
    };
    // New variables stand where the results are left.
    let expected = [
        "call r1, r2 = T.Two()",
        "move r3 = r2",
        "move r4 = r1",
        "return r3, r4",
    ];
    assert_eq!(compiled("let [b, c] = Two(); return c, b;"), expected);
    let expected = [
        "load.int r1 = 0",
        "call r2, r3 = T.Two()",
        "move r0 = r2",
        "to.dbl r1 = int r3",
        "add.int r2 = r0 + 1",
        "move r3 = r0",
        "return r2, r3",
    ];
    assert_eq!(
        compiled("double b; [a, b] = Two(); return a + 1, a;"),
        expected
    );
    // A case may use the variables without setting them.
    let expected = [
        "load.int r1 = 0",
        "load.int r2 = 0",
        "switch r0: 1 to 3, 2 to 6, otherwise 6",
        "call r3, r4 = T.Two()",
        "move r1 = r3",
        "move r2 = r4",
        "move r3 = r1",
        "move r4 = r2",
        "return r3, r4",
    ];
    assert_eq!(
        compiled("switch (a) { case 1: let [b, c] = Two(); case 2: } return b, c;"),
        expected
    );
}

#[test]
fn too_many_results_are_refused() {
    let several = |count: usize, body: &str| {
        let types = vec!["int"; count].join(", ");
        listing(&format!(
            "class T {{ native static {types} N(); static int F() {{ {body} }} }}"
        ))
    };
    let refused = "a.zs:1: the function needs more than 256 values at the same time";
    assert!(several(256, "return N();").is_ok());
    assert_eq!(several(257, "return N();").unwrap_err(), refused);
    assert_eq!(several(256, "return 1 + N() + N();").unwrap_err(), refused);

    let values = vec!["1"; 256].join(", ");
    let types = vec!["int"; 256].join(", ");
    let whole = listing(&format!(
        "class T {{ static {types} F() {{ return {values}; }} }}"
    ));
    assert_eq!(whole.unwrap_err(), refused);
}

#[test]
fn out_parameters_hold_places() {
    let text = "class T { int x; T next; \
         static int F(out int a, out T b) { a += b.x; return a; } \
         static void G(T it, int c) { F(c, it.next); } \
         static void H(out int a) { a = F(a, null); } }";
    let listing = listing(text).unwrap();
    assert!(listing.contains("int T.F(out int r0, out T r1)\n"));
    let words = listing.lines().map(|it| it.split_whitespace());
    let lines = words.map(|it| it.skip_while(|it| *it != "a.zs:1").skip(1));
    let lines = lines.map(|it| it.collect::<Vec<_>>().join(" "));
    let own = lines.skip_while(|it| !it.starts_with("load.at"));
    let expected = [
        "load.at r2 = @r0[0]",
        "obj.at r3 = @r1[0]",
        "load r3 = r3[0]",
        "add.int r2 = r2 + r3",
        "store.at @r0[0] = r2",
        "load.at r2 = @r0[0]",
        "return r2",
        "",
        "place r2 = &r1",
        "place r3 = &r0[1]",
        "call r2 = T.F(r2, r3)",
        "return",
        "",
        "load.int r2 = 0",
        "move r1 = r0",
        "call r1 = T.F(r1, r2)",
        "store.at @r0[0] = r1",
        "return",
    ];
    assert_eq!(own.collect::<Vec<_>>(), expected);
}

#[test]
fn vectors_are_made_in_place() {
    let own = |body: &str| {
        let text = format!(
            "class T {{ Vector3 v; static Vector2 G(Vector2 a, Vector3 b) {{ return a; }} \
             static void F(T it, double x) {{ {body} }} }}"
        );
        let listing = listing(&text).unwrap();
        let (_, own) = listing.split_once("void T.F(T r0, double r1)\n").unwrap();
        let words = own.lines().map(|line| line.split_whitespace().skip(2));
        let words = words.map(|it| it.collect::<Vec<_>>().join(" "));
        words.collect::<Vec<_>>()
    };
    let expected = [
        "load.dbl r2 = 1.0",
        "move r3 = r1",
        "move r5 = r2",
        "move r4 = r3",
        "move.2 r2 = r4",
        "return",
    ];
    assert_eq!(own("Vector2 a = (1, x); a = (a.y, a.x);"), expected);
    let expected = [
        "load.3 r2 = r0[0]",
        "store.2 r0[0] = r2",
        "store.3 r0[0] = r2",
        "load.3 r2 = r0[0]",
        "return",
    ];
    let body = "let a = it.v; it.v.xy = a.xy; it.v = a; a = it.v;";
    assert_eq!(own(body), expected);
    let expected = [
        "load.dbl r3 = 2.0",
        "move r2 = r1",
        "load.3 r4 = r0[0]",
        "call r2, r3 = T.G(r2, r3, r4, r5, r6)",
        "load.dbl r8 = 3.0",
        "move.2 r6 = r2",
        "move.2 r4 = r2",
        "call r4, r5 = T.G(r4, r5, r6, r7, r8)",
        "return",
    ];
    assert_eq!(own("let a = G((x, 2), it.v); G(a, (a, 3));"), expected);
}

#[test]
fn vectors_take_several_of_the_256_registers() {
    let refused = "a.zs:1: the function needs more than 256 values at the same time";
    let parameters = |count: usize, others: &str| {
        let list: Vec<_> = (0..count).map(|it| format!("Vector3 p{it}")).collect();
        let list = list.join(", ");
        listing(&format!("class T {{ static void F({list}{others}) {{}} }}"))
    };
    assert!(parameters(85, ", int a").is_ok());
    assert_eq!(parameters(85, ", Vector2 a").unwrap_err(), refused);
    assert_eq!(parameters(256, "").unwrap_err(), refused);
    let called = |count: usize| {
        let types = vec!["Vector2"; count].join(", ");
        listing(&format!(
            "class T {{ native static {types} N(); static void F() {{ N(); }} }}"
        ))
    };
    assert!(called(128).is_ok());
    assert_eq!(called(129).unwrap_err(), refused);

    // The last one starts at register 255.
    let variables = |more: &str| {
        let body: String = (0..127).map(|it| format!("Vector2 a{it}; ")).collect();
        listing(&format!(
            "class T {{ Vector2 field; void F() {{ {body} {more} }} }}"
        ))
    };
    assert!(variables("int b;").is_ok());
    assert_eq!(variables("Vector2 b;").unwrap_err(), refused);
    assert_eq!(variables("field;").unwrap_err(), refused);
}

#[test]
fn the_place_of_a_vector_takes_one_register() {
    let text = listing(
        "class T { static void Set(out Vector2 v) {} static void F(out Vector2 v) { Set(v); } }",
    )
    .unwrap();

    assert!(!text.contains("move.2"), "{text}");
}

#[test]
fn vectors_calculate_in_place() {
    let text = listing(
        "class T { static void F(Vector3 a, Vector2 b, double x) {
            a = a + a + b; a = a + b; a += a; a *= 2; if (b != (x, x)) b.x = b dot b; a = x * -a; a = b.x * a; } }",
    );
    let text = text.unwrap();
    let words = text
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().skip(2));
    let words: Vec<_> = words.map(|it| it.collect::<Vec<_>>().join(" ")).collect();
    let expected = [
        "add.3 r6 = r0 + r0",
        "add.2 r6 = r6 + r3",
        "move.3 r0 = r6",
        "move r8 = r2",
        "add.2 r6 = r0 + r3",
        "move.3 r0 = r6",
        "add.3 r0 = r0 + r0",
        "load.dbl r6 = 2.0",
        "scale.3 r0 = r0 * r6",
        "move r7 = r5",
        "move r6 = r5",
        "equal.2 r6 = r3 == r6",
        "jump 14 if r6",
        "dot.2 r3 = r3 dot r3",
        "neg.3 r6 = -r0",
        "scale.3 r0 = r6 * r5",
        "scale.3 r0 = r0 * r3",
        "return",
    ];
    assert_eq!(words, expected);
}

#[test]
fn quaternions_multiply_in_place() {
    let text = listing(
        "class T { static void F(Quat a, Vector3 b) {
            a = a * a; b = a * b; b = (a * a) * (b + b); a *= 2; a *= a; a = a.Conjugate(); a = (a * a).Inverse(); } }",
    );
    let text = text.unwrap();
    let words = text
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().skip(2));
    let words: Vec<_> = words.map(|it| it.collect::<Vec<_>>().join(" ")).collect();
    let expected = [
        "quat r0 = r0 * r0",
        "turn r4 = r0 * r4",
        "quat r7 = r0 * r0",
        "add.3 r11 = r4 + r4",
        "turn r4 = r7 * r11",
        "load.dbl r7 = 2.0",
        "scale.4 r0 = r0 * r7",
        "quat r0 = r0 * r0",
        "neg.3 r7 = -r0",
        "move r10 = r3",
        "move.4 r0 = r7",
        "quat r7 = r0 * r0",
        "dot.4 r11 = r7 dot r7",
        "neg.3 r7 = -r7",
        "div.4 r0 = r7 / r11",
        "return",
    ];
    assert_eq!(words, expected);
}

#[test]
fn functions_of_quaternions_find_their_arguments_in_a_row() {
    let text = listing(
        "class T { static void F(Quat a, Vector3 b, double x) {
            a = Quat.SLerp(a, a * a, x); a = Quat.AxisAngle(b, x + x); a *= Quat.FromAngles(x, 1, x); } }",
    );
    let text = text.unwrap();
    let words = text
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().skip(2));
    let words: Vec<_> = words.map(|it| it.collect::<Vec<_>>().join(" ")).collect();
    let expected = [
        "quat r12 = r0 * r0",
        "move r16 = r7",
        "move.4 r8 = r0",
        "quat r0 = SLerp r8",
        "add.dbl r11 = r7 + r7",
        "move.3 r8 = r4",
        "quat r0 = AxisAngle r8",
        "load.dbl r9 = 1.0",
        "move r10 = r7",
        "move r8 = r7",
        "quat r8 = FromAngles r8",
        "quat r0 = r0 * r8",
        "return",
    ];
    assert_eq!(words, expected);
}

/// The result often takes the registers of the vector, so the order matters.
#[test]
fn methods_of_vectors_read_before_they_set() {
    let text = listing(
        "class T { static void F(Vector3 a, double x) {
            x = a.Length(); x = a.LengthSquared(); x = (-a).Sum() + a.x * x; a = (-a).Unit(); x = a.Angle();
            a = a.PlusZ(x + x); a = (-a).PlusZ(x); a.xy = (x + x).ToVector(); } }",
    );
    let text = text.unwrap();
    let words = text
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().skip(2));
    let words: Vec<_> = words.map(|it| it.collect::<Vec<_>>().join(" ")).collect();
    let expected = [
        "dot.3 r4 = r0 dot r0",
        "maths r3 = sqrt r4",
        "dot.3 r3 = r0 dot r0",
        "neg.3 r4 = -r0",
        "maths r4 = abs r4",
        "maths r5 = abs r5",
        "add.dbl r4 = r4 + r5",
        "maths r5 = abs r6",
        "add.dbl r4 = r4 + r5",
        "mul.dbl r5 = r0 * r3",
        "add.dbl r3 = r4 + r5",
        "neg.3 r4 = -r0",
        "dot.3 r7 = r4 dot r4",
        "maths r7 = sqrt r7",
        "div.3 r0 = r4 / r7",
        "atan2 r3 = r1, r0",
        "add.dbl r4 = r3 + r3",
        "add.dbl r6 = r2 + r4",
        "move.2 r4 = r0",
        "move.3 r0 = r4",
        "neg.3 r4 = -r0",
        "add.dbl r6 = r6 + r3",
        "move.3 r0 = r4",
        "add.dbl r4 = r3 + r3",
        "maths r5 = sin r4",
        "maths r4 = cos r4",
        "move.2 r0 = r4",
        "return",
    ];
    assert_eq!(words, expected);
}

#[test]
fn a_row_of_texts_grows_in_one_place() {
    let expected = [
        "load.text r2 = \"xy\"",
        "join.text r2 = r2 .. r0:int",
        "load.text r3 = \"-\"",
        "join.text r2 = r2:new .. r3",
        "join.text r2 = r2:new .. r1:int",
        "return r0",
    ];
    let body = "string s = \"x\" .. \"y\" .. a .. \"-\" .. b; return a;";
    assert_eq!(instructions(body), expected);
}

#[test]
fn elements_are_read_without_a_place() {
    let expected = [
        "load.int r2 = 0",
        "array r2, layout 0",
        "load.int r3 = 7",
        "array r3 = Push r2, r3",
        "place r3 = @r2[r1]",
        "load.elem r4 = r2[r0]",
        "add.int r4 = r4 + 1",
        "store.at @r3[0] = r4",
        "array r3 = Size r2",
        "return r3",
    ];
    let body = "Array<int> s; s.Push(7); s[b] = s[a] + 1; return s.Size();";
    assert_eq!(instructions(body), expected);

    // A variable needs no copy.
    let found = instructions("Array<int> s; return s.Push(a);");
    assert!(
        found.contains(&"array r3 = Push r2, r0".to_owned()),
        "{found:?}"
    );
}

#[test]
fn an_array_in_a_loop_is_cleared() {
    let has_clear = |body: &str| instructions(body).iter().any(|it| it == "array Clear r2");
    assert!(!has_clear("Array<int> s; return s.Size();"));
    assert!(has_clear(
        "while (a) { if (b) { Array<int> s; return s.Size(); } } return 0;"
    ));
}
