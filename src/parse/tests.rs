use super::parse;
use super::tree::{
    BinaryOperator, Block, Body, Class, Constant, ExpressionId, ExpressionKind, Modifiers, Sizes,
    Statement, Tree, TypeName, UnaryOperator,
};
use crate::error::Errors;
use crate::source::{Sources, Span};

/// The tree of `text`, which has no errors.
fn tree(text: &str) -> Tree<'_> {
    let mut sources = Sources::default();
    let whole = sources.add("test.zs", text).unwrap();
    let mut errors = Errors::default();
    let tree = parse(text, whole.start, &mut errors);
    if let Err(error) = errors.finish(&sources) {
        panic!("{error}");
    }
    tree
}

/// An expression with a bracket around each part, to show what belongs together.
fn shown(body: &Body<'_>, id: ExpressionId) -> String {
    match &body.expressions[id.0].kind {
        ExpressionKind::Integer { value, unsigned } => {
            format!("{value}{}", if *unsigned { "u" } else { "" })
        }
        ExpressionKind::Name(name) => (*name).to_owned(),
        ExpressionKind::Null => "null".to_owned(),
        ExpressionKind::Text(parts) => format!("\"{}\"", parts.join("+")),
        ExpressionKind::QuotedName(name) => format!("'{name}'"),
        ExpressionKind::Super => "super".to_owned(),
        ExpressionKind::Vector(parts) => {
            let parts: Vec<_> = parts.iter().map(|it| shown(body, *it)).collect();
            format!("({})", parts.join(", "))
        }
        ExpressionKind::Is(object, class) => {
            format!("({} is {})", shown(body, *object), shown(body, *class))
        }
        ExpressionKind::Member(object, name) => format!("{}.{}", shown(body, *object), name.text),
        ExpressionKind::Index(array, index) => {
            format!("{}<{}>", shown(body, *array), shown(body, *index))
        }
        ExpressionKind::Call(function, arguments) => {
            let arguments = arguments.iter().map(|it| {
                let name = it.name.map(|name| format!("{}: ", name.text));
                name.unwrap_or_default() + &shown(body, it.value.id)
            });
            let arguments: Vec<_> = arguments.collect();
            format!("{}[{}]", shown(body, *function), arguments.join(", "))
        }
        ExpressionKind::Double(value) => format!("{value:?}"),
        ExpressionKind::Truth(truth) => truth.to_string(),
        ExpressionKind::Unary(operator, value) => {
            let sign = match operator {
                UnaryOperator::LogicalNot => "!",
                UnaryOperator::Negate => "-",
                UnaryOperator::BitNot => "~",
                UnaryOperator::Plus => "+",
            };
            format!("{sign}{}", shown(body, *value))
        }
        ExpressionKind::Logical(operator, left, right) => {
            format!(
                "({} {operator:?} {})",
                shown(body, *left),
                shown(body, *right)
            )
        }
        ExpressionKind::Conditional(condition, then, otherwise) => {
            let [condition, then, otherwise] =
                [condition, then, otherwise].map(|it| shown(body, *it));
            format!("({condition} ? {then} : {otherwise})")
        }
        ExpressionKind::Change(operator, target, value) => {
            format!(
                "({} {operator:?}= {})",
                shown(body, *target),
                shown(body, *value)
            )
        }
        ExpressionKind::Step(step, target) => {
            let sign = if step.adds { "++" } else { "--" };
            let target = shown(body, *target);
            if step.is_before {
                format!("({sign}{target})")
            } else {
                format!("({target}{sign})")
            }
        }
        ExpressionKind::Assign(target, value) => {
            format!("({} = {})", shown(body, *target), shown(body, *value))
        }
        ExpressionKind::Binary(operator, left, right) => {
            let sign = match operator {
                BinaryOperator::Add => "+",
                BinaryOperator::Subtract => "-",
                BinaryOperator::Multiply => "*",
                BinaryOperator::Divide => "/",
                BinaryOperator::Remainder => "%",
                BinaryOperator::Power => "**",
                BinaryOperator::Dot => "dot",
                BinaryOperator::Cross => "cross",
                BinaryOperator::ShiftLeft => "<<",
                BinaryOperator::ShiftRight => ">>",
                BinaryOperator::ShiftRightUnsigned => ">>>",
                BinaryOperator::BitAnd => "&",
                BinaryOperator::BitOr => "|",
                BinaryOperator::BitXor => "^",
                BinaryOperator::Join => "..",
                BinaryOperator::Order => "<>=",
                BinaryOperator::Equal => "==",
                BinaryOperator::NotEqual => "!=",
                BinaryOperator::Like => "~==",
                BinaryOperator::Less => "<",
                BinaryOperator::LessEqual => "<=",
                BinaryOperator::Greater => ">",
                BinaryOperator::GreaterEqual => ">=",
            };
            format!("({} {sign} {})", shown(body, *left), shown(body, *right))
        }
    }
}

fn short(type_name: TypeName<'_>) -> String {
    match type_name {
        TypeName::Named(name) => name.text.to_owned(),
        TypeName::Array(name) => format!("array of {}", name.text),
        _ => format!("{type_name:?}"),
    }
}

fn brackets(body: &Body<'_>, sizes: &Sizes) -> String {
    match sizes {
        Sizes::One => String::new(),
        Sizes::Open => "[]".to_owned(),
        Sizes::Given(sizes) => {
            let sizes = sizes.iter().map(|it| format!("[{}]", shown(body, it.id)));
            sizes.collect()
        }
    }
}

/// Modifiers with a space after each, as the text spells them.
fn words(modifiers: &Modifiers, text: &str) -> String {
    let words = modifiers.0.iter().map(|(modifier, span)| {
        let word = &text[span.start as usize..span.end as usize];
        assert!(word.eq_ignore_ascii_case(modifier.word()));
        format!("{word} ")
    });
    words.collect()
}

/// A tree in short, one line for each class, function and statement.
fn outline(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let tree = tree(text);
    for class in tree.classes {
        outline_class("", class, &tree.values, text, &mut lines);
    }
    for class in tree.extensions {
        outline_class("extend ", class, &tree.values, text, &mut lines);
    }
    for mixin in tree.mixins {
        outline_class("mixin ", mixin.class, &mixin.values, text, &mut lines);
        lines.push(format!("values {}", mixin.values.expressions.len()));
    }
    lines
}

fn outline_class(
    before: &str,
    class: Class<'_>,
    values: &Body<'_>,
    text: &str,
    lines: &mut Vec<String>,
) {
    let at = |span: Span| &text[span.start as usize..span.end as usize];
    {
        assert_eq!(at(class.name.span), class.name.text);
        let parent = class.parent.map(|it| format!(": {} ", it.text));
        let parent = parent.unwrap_or_default();
        let modifiers = words(&class.modifiers, text);
        let word = if class.is_struct { "struct" } else { "class" };
        let line = format!("{before}{word} {} {parent}{modifiers}", class.name.text);
        lines.push(line.trim_end().to_owned());
        lines.extend(class.mixins.iter().map(|it| format!("mixin {}", it.text)));
        for inner in class.structs {
            outline_class("inner ", inner, values, text, lines);
        }
        for field in class.fields {
            assert_eq!(at(field.name.span), field.name.text);
            let modifiers = words(&field.modifiers, text);
            let name = field.name.text;
            let sizes = brackets(values, &field.sizes);
            lines.push(format!(
                "{modifiers}{} {name}{sizes}",
                short(field.type_name)
            ));
        }
        for function in class.functions {
            let parameters = function.parameters.iter();
            let parameters: Vec<_> = parameters
                .map(|it| {
                    let out = if it.is_out { "out " } else { "" };
                    format!("{out}{} {}", short(it.type_name), it.name.text)
                })
                .collect();
            let results = function.results.iter().map(|it| format!("{it:?}"));
            let results: Vec<_> = results.collect();
            lines.push(format!(
                "{}{} {}({})",
                words(&function.modifiers, text),
                results.join(", "),
                function.name.text,
                parameters.join(", ")
            ));
            let Some(body) = function.body else { continue };
            block(&body, &body.block, text, lines);
        }
    }
}

fn block(body: &Body<'_>, block: &Block<'_>, text: &str, lines: &mut Vec<String>) {
    let at = |span: Span| &text[span.start as usize..span.end as usize];
    if at(block.start) == "{" {
        assert_eq!(at(block.end), "}");
    }
    for statement in &block.statements {
        let line = match statement {
            Statement::Block(inner) => {
                lines.push("{".to_owned());
                self::block(body, inner, text, lines);
                "}".to_owned()
            }
            Statement::Locals(locals) => {
                let shown = locals.iter().map(|it| {
                    let value = it
                        .value
                        .map(|value| format!(" = {}", shown(body, value.id)));
                    let list = it.list.iter().map(|it| shown(body, it.id));
                    let list = list.collect::<Vec<_>>().join(", ");
                    let list = (!list.is_empty()).then(|| format!(" = {{{list}}}"));
                    let type_name = match it.type_name {
                        Some(array @ TypeName::Array(_)) => short(array),
                        other => format!("{other:?}"),
                    };
                    format!(
                        "{type_name} {}{}{}",
                        it.name.text,
                        brackets(body, &it.sizes),
                        value.or(list).unwrap_or_default()
                    )
                });
                shown.collect::<Vec<_>>().join(", ")
            }
            Statement::If { arms, otherwise } => {
                for arm in arms {
                    lines.push(format!("if {}", shown(body, arm.condition.id)));
                    self::block(body, &arm.then, text, lines);
                }
                if let Some(otherwise) = otherwise {
                    lines.push("else".to_owned());
                    self::block(body, otherwise, text, lines);
                }
                "end".to_owned()
            }
            Statement::Loop(it) => {
                let condition = it.condition.map(|root| shown(body, root.id));
                let (when, first) = (it.goes_on_if, it.checks_first);
                let start = at(it.start);
                lines.push(format!("{start} {condition:?} {when} {first}"));
                self::block(body, &it.body, text, lines);
                let steps = it.steps.iter().map(|root| shown(body, root.id));
                lines.extend(steps.map(|step| format!("then {step}")));
                "again".to_owned()
            }
            Statement::Switch {
                start,
                value,
                body: inner,
            } => {
                lines.push(format!("{} {}", at(*start), shown(body, value.id)));
                self::block(body, inner, text, lines);
                "end".to_owned()
            }
            Statement::Case(span, value) => {
                let value = value.map(|root| shown(body, root.id));
                format!("{} = {value:?}", at(*span))
            }
            Statement::Break(span) | Statement::Continue(span) => at(*span).to_owned(),
            Statement::Return(span, values) => {
                assert!(at(*span).eq_ignore_ascii_case("return"));
                let values = values.iter().map(|it| shown(body, it.id));
                let words: Vec<_> = std::iter::once("return".to_owned()).chain(values).collect();
                words.join(" ")
            }
            Statement::SetAll {
                span,
                targets,
                value,
            } => {
                let targets = targets.iter().map(|it| shown(body, it.id));
                let targets = targets.collect::<Vec<_>>().join(", ");
                format!("{} [{targets}] = {}", at(*span), shown(body, value.id))
            }
            Statement::LetAll { span, names, value } => {
                let names = names.iter().map(|it| it.text).collect::<Vec<_>>();
                let names = names.join(", ");
                format!("{} let {names} = {}", at(*span), shown(body, value.id))
            }
            Statement::Evaluate(value) => shown(body, value.id),
        };
        lines.push(line);
    }
}

/// The only statement of a function that returns `value`.
fn returned(value: &str) -> String {
    let text = format!("class A {{ int F() {{ return {value}; }} }}");
    outline(&text).pop().unwrap()
}

#[test]
fn the_samples_become_trees() {
    assert_eq!(
        outline(include_str!("../../samples/add.zs")),
        [
            "class Numbers",
            "static Int Add(Int a, Int b)",
            "return (a + b)"
        ]
    );
    assert_eq!(
        outline(include_str!("../../samples/rules.zs")),
        [
            "class Rules",
            "native static Void Hurt(Int amount)",
            "static Void Attack(Int damage, Int armor)",
            "Hurt[(damage - armor)]",
        ]
    );
}

#[test]
fn classes_have_fields_and_methods() {
    let text = "class A : B final Abstract {
        int a; private protected private A b, C;
        abstract double F(A a) const;
        virtual final void G() {}
    }
    class B : a;";
    assert_eq!(
        outline(text),
        [
            "class A : B final Abstract",
            "Int a",
            "private protected private A b",
            "private protected private A C",
            "abstract const Double F(A a)",
            "virtual final Void G()",
            "class B : a",
        ]
    );
}

#[test]
fn classes_have_parts_and_structs() {
    let text = "struct S { int a; void F() {} }; struct Empty {}
    extend class A { mixin M; int b; }
    class A { struct Inner { const c = 1; }; struct Other { int d; } mixin M; mixin N; int e; }
    mixin class M { const f = 1 + 2; struct InMixin { int g; } void G(int a = 3) {} }
    extend struct S { int h; };
    extend class A; int i;";
    assert_eq!(
        outline(text),
        [
            "struct S",
            "Int a",
            "Void F()",
            "struct Empty",
            "class A",
            "mixin M",
            "mixin N",
            "inner struct Inner",
            "inner struct Other",
            "Int d",
            "Int e",
            "extend class A",
            "mixin M",
            "Int b",
            "extend struct S",
            "Int h",
            "extend class A",
            "Int i",
            "mixin class M",
            "inner struct InMixin",
            "Int g",
            "Void G(Int a)",
            "values 4",
        ]
    );
}

#[test]
fn parameters_can_set_variables() {
    let text = "class A { void F(out int a, in int b, in out A c, uint & d, out out int e) {} }";
    let expected = "Void F(out Int a, Int b, out A c, out Uint d, out Int e)";
    assert_eq!(outline(text), ["class A", expected]);
}

#[test]
fn sums_are_read_from_the_left() {
    assert_eq!(returned("1 - 2 + 3u"), "return ((1 - 2) + 3u)");
    assert_eq!(returned("1 - (2 + 3)"), "return (1 - (2 + 3))");
    assert_eq!(returned("((1))"), "return 1");
}

#[test]
fn arguments_can_have_a_name() {
    assert_eq!(
        returned("F(1, b: a ? b : c, default: G(x: 2))"),
        "return F[1, b: (a ? b : c), default: G[x: 2]]"
    );
}

#[test]
fn objects_and_their_classes() {
    assert_eq!(
        returned("!new(\"A\").next is 'B' == null"),
        "return ((!new[\"A\"].next is 'B') == null)"
    );
    assert_eq!(
        returned(r#"a < b is "" && SUPER.F("b\"c")"#),
        r#"return (((a < b) is "") And super.F["b\"c"])"#
    );
}

#[test]
fn calls_and_members_bind_before_sums() {
    assert_eq!(
        returned("a + B.F(1, G() - 2).c"),
        "return (a + B.F[1, (G[] - 2)].c)"
    );
}

// Everything here is accepted by the grammar of UZDoom at b3a66d026a.
#[test]
fn unusual_forms_are_accepted() {
    assert_eq!(
        outline("CLASS A; STATIC Static INT int(VOID) { ;; Return; } void property(int void);"),
        [
            "class A",
            "STATIC Static Int int()",
            "return",
            "Void property(Int void)"
        ]
    );
    assert_eq!(
        outline("class B { int Default(int default) { return default; } }"),
        ["class B", "Int Default(Int default)", "return default"]
    );
    assert_eq!(
        outline("class C { int, void F() { [a, ++b] = F(1); let [c, d] = 5; return a, b; } }"),
        [
            "class C",
            "Int, Void F()",
            "[a, ++b] [a, (++b)] = F[1]",
            "[c, d] let c, d = 5",
            "return a b"
        ]
    );
    assert!(outline(" // nothing").is_empty());
}

#[test]
fn an_expression_comes_after_its_parts() {
    let text = "class A { int F() { return (a - B.F(1, c[3])) + 2 == !d ? e && 1 : f = true; } }";
    let mut tree = tree(text);
    let body = tree.classes[0].functions.remove(0).body.unwrap();

    for (index, expression) in body.expressions.iter().enumerate() {
        let parts = match &expression.kind {
            ExpressionKind::Integer { .. }
            | ExpressionKind::Double(_)
            | ExpressionKind::Truth(_)
            | ExpressionKind::Null
            | ExpressionKind::Text(_)
            | ExpressionKind::QuotedName(_)
            | ExpressionKind::Super
            | ExpressionKind::Name(_) => Vec::new(),
            ExpressionKind::Unary(_, value) | ExpressionKind::Step(_, value) => vec![*value],
            ExpressionKind::Change(_, target, value) => vec![*target, *value],
            ExpressionKind::Conditional(condition, then, otherwise) => {
                vec![*condition, *then, *otherwise]
            }
            ExpressionKind::Logical(_, left, right) | ExpressionKind::Index(left, right) => {
                vec![*left, *right]
            }
            ExpressionKind::Member(object, _) => vec![*object],
            ExpressionKind::Vector(parts) => parts.clone(),
            ExpressionKind::Call(function, arguments) => {
                let arguments = arguments.iter().map(|it| it.value.id);
                [*function].into_iter().chain(arguments).collect()
            }
            ExpressionKind::Binary(_, left, right)
            | ExpressionKind::Assign(left, right)
            | ExpressionKind::Is(left, right) => vec![*left, *right],
        };
        assert!(parts.iter().all(|part| part.0 < index));
    }
    assert_eq!(body.expressions[0].span.start, 28);
    assert_eq!(body.expressions.last().unwrap().span.start, 27);
}

#[test]
fn blocks_can_be_nested() {
    assert_eq!(
        outline("class A { int F() { G(1); { ; { return 2 + a; } } {} } }")[2..],
        ["G[1]", "{", "{", "return (2 + a)", "}", "}", "{", "}"]
    );
}

#[test]
fn variables_are_declared_and_set() {
    assert_eq!(
        outline("class A { void F() { int a, B = 1 + 2; let c = a = b = 3 - 4; a.b = 1; } }")[2..],
        [
            "Some(Int) a, Some(Int) B = (1 + 2)",
            "None c = (a = (b = (3 - 4)))",
            "(a.b = 1)"
        ]
    );
}

#[test]
fn comparisons_and_conditions_bind_less_than_sums() {
    for (text, expected) in [
        ("1 < 2 + 3 == 4 > 5", "((1 < (2 + 3)) == (4 > 5))"),
        ("a <= b != c >= d", "((a <= b) != (c >= d))"),
        ("a || b && c || d", "((a Or (b And c)) Or d)"),
        ("a == b && !c", "((a == b) And !c)"),
        ("!!a.b(1) + 2", "(!!a.b[1] + 2)"),
        (
            "a | b ^ c & d << 1 + 2 * 3 ** 4",
            "(a | (b ^ (c & (d << (1 + (2 * (3 ** 4)))))))",
        ),
        (
            "a ** 1 * b - c >> 2 & d ^ e | f == g",
            "((((((((a ** 1) * b) - c) >> 2) & d) ^ e) | f) == g)",
        ),
        (
            "a / b % c * d ** e ** f",
            "(((a / b) % c) * ((d ** e) ** f))",
        ),
        (
            "a + -b dot c * d cross e ** 2 == f",
            "((a + (((-b dot c) * d) cross (e ** 2))) == f)",
        ),
        ("a >>> 1 << 2 >> 3", "(((a >>> 1) << 2) >> 3)"),
        ("a ~== 1.5 == b < .5", "((a ~== 1.5) == (b < 0.5))"),
        ("a <>= b < c", "((a <>= b) < c)"),
        ("a <=> b < c | d", "((a <>= b) < (c | d))"),
        ("a += b = c -= 1", "(a Add= (b = (c Subtract= 1)))"),
        (
            "a <<= b ? c : d >>>= e",
            "(a ShiftLeft= ((b ? c : d) ShiftRightUnsigned= e))",
        ),
        (
            "a++ + ++b - --c-- ** 2",
            "(((a++) + (++b)) - ((--(c--)) ** 2))",
        ),
        ("-a++ - -b--.c", "(-(a++) - -(b--).c)"),
        ("- -a ** ~+b - -1", "((--a ** ~+b) - -1)"),
        ("a ? b : c ? d : e", "(a ? b : (c ? d : e))"),
        ("a ? b ? 1 : 2 : 3", "(a ? (b ? 1 : 2) : 3)"),
        ("a || b ? c = 1 : 2", "((a Or b) ? (c = 1) : 2)"),
        ("a = b ? 1 : c = 2", "(a = ((b ? 1 : c) = 2))"),
    ] {
        assert_eq!(returned(text), format!("return {expected}"));
    }
}

#[test]
fn an_else_belongs_to_the_last_if() {
    let text =
        "class A { void F() { if (a) if (b) 1; else 2; if (a) ; else if (b) { 3; } else 4; } }";
    let expected = [
        "if a", "if b", "1", "else", "2", "end", "end", "if a", "if b", "3", "else", "4", "end",
    ];
    assert_eq!(outline(text)[2..], expected);
}

#[test]
fn a_loop_is_read_with_its_parts() {
    let text = "class A { void F() {
        while (a) b; until (c) { break; } do continue; while (d) do { } until (e)
        for (int i = 1, j; i < j; i = 2, j) { } for (a, b = 1; ; ) ; for (;;) 3; } }";
    let expected = [
        "while Some(\"a\") true true",
        "b",
        "again",
        "until Some(\"c\") false true",
        "break",
        "again",
        "do Some(\"d\") true false",
        "continue",
        "again",
        "do Some(\"e\") false false",
        "again",
        "{",
        "Some(Int) i = 1, Some(Int) j",
        "for Some(\"(i < j)\") true true",
        "then (i = 2)",
        "then j",
        "again",
        "}",
        "{",
        "a",
        "(b = 1)",
        "for None true true",
        "again",
        "}",
        "{",
        "for None true true",
        "3",
        "again",
        "}",
    ];
    assert_eq!(outline(text)[2..], expected);
}

#[test]
fn a_long_expression_is_accepted() {
    let text = format!(
        "class A {{ int F() {{ return 1{}; }} }}",
        " + 1".repeat(100_000)
    );

    assert_eq!(tree(&text).classes.len(), 1);
    for part in ["!", "a = ", "a ? 1 : ", "a || "] {
        let text = format!(
            "class A {{ int F() {{ return {}1; }} }}",
            part.repeat(100_000)
        );
        assert_eq!(tree(&text).classes.len(), 1);
    }
    let text = format!(
        "class A {{ void F() {{ {} ; }} }}",
        "if (a) ; else ".repeat(100_000)
    );
    assert_eq!(tree(&text).classes.len(), 1);
}

#[test]
fn constants_keep_their_place_and_value() {
    let tree = tree("const A = 1; class B { const C = A + 2; int F() { return 3; } const D = 4; }");

    let [class] = &tree.classes[..] else {
        panic!("{tree:?}");
    };
    let found = |constants: &[Constant<'_>]| {
        let value = |it: &Constant<'_>| (it.value.first.0, it.value.id.0);
        let found = constants
            .iter()
            .map(|it| (it.name.text.to_owned(), value(it)));
        found.collect::<Vec<_>>()
    };
    assert_eq!(found(&tree.constants), [("A".to_owned(), (0, 0))]);
    let expected = [("C".to_owned(), (1, 3)), ("D".to_owned(), (4, 4))];
    assert_eq!(found(&class.constants), expected);
    assert_eq!(tree.values.expressions.len(), 5);
}

#[test]
fn cases_are_statements_of_a_switch() {
    let text =
        "class A { void F(int a) { switch (a + 1) { case 1 + 2: case a ? b : c: x; default: } } }";
    let expected = [
        "switch (a + 1)",
        "case 1 + 2: = Some(\"(1 + 2)\")",
        "case a ? b : c: = Some(\"(a ? b : c)\")",
        "x",
        "default: = None",
        "end",
    ];
    assert_eq!(outline(text)[2..], expected);
}

#[test]
fn arrays_are_declared_and_used() {
    let text =
        "class A { int a[2], b, c[N][1 + 2]; int[4] d, e[3]; ARRAY<Imp> f; Array < int > g[2];
        void F(out array<string> names) {
            Array<int> a, b[2]; int c[] = { 1, 2 + 3 }, d[2][3], e = 1; Imp f;
            a[1] = b[0][c[2]].x[3]++; -a[1](2); [a[0], b] = F();
        } }";
    let expected = [
        "class A",
        "Int a[2]",
        "Int b",
        "Int c[N][(1 + 2)]",
        "Int d[4]",
        "Int e[3][4]",
        "array of Imp f",
        "array of int g[2]",
        "Void F(out array of string names)",
        "array of int a, array of int b[2]",
        "Some(Int) c[] = {1, (2 + 3)}, Some(Int) d[2][3], Some(Int) e = 1",
    ];
    let lines = outline(text);
    assert_eq!(lines[..11], expected);
    let expected = [
        "(a<1> = (b<0><c<2>>.x<3>++))",
        "-a<1>[2]",
        "[a[0], b] [a<0>, b] = F[]",
    ];
    assert_eq!(lines[12..], expected);
}
