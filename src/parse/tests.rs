use super::parse;
use super::tree::{BinaryOperator, Block, Body, ExpressionId, ExpressionKind, Statement, Tree};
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
        ExpressionKind::Member(object, name) => format!("{}.{}", shown(body, *object), name.text),
        ExpressionKind::Call(function, arguments) => {
            let arguments: Vec<_> = arguments.iter().map(|&it| shown(body, it)).collect();
            format!("{}[{}]", shown(body, *function), arguments.join(", "))
        }
        ExpressionKind::Assign(target, value) => {
            format!("({} = {})", shown(body, *target), shown(body, *value))
        }
        ExpressionKind::Binary(operator, left, right) => {
            let sign = match operator {
                BinaryOperator::Add => '+',
                BinaryOperator::Subtract => '-',
            };
            format!("({} {sign} {})", shown(body, *left), shown(body, *right))
        }
    }
}

/// A tree in short, one line for each class, function and statement.
fn outline(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let at = |span: Span| &text[span.start as usize..span.end as usize];
    for class in tree(text).classes {
        assert_eq!(at(class.name.span), class.name.text);
        lines.push(format!("class {}", class.name.text));
        for function in class.functions {
            let parameters = function.parameters.iter();
            let parameters: Vec<_> = parameters
                .map(|it| format!("{:?} {}", it.type_name, it.name.text))
                .collect();
            lines.push(format!(
                "{}{}{:?} {}({})",
                if function.is_static { "static " } else { "" },
                if function.is_native { "native " } else { "" },
                function.result,
                function.name.text,
                parameters.join(", ")
            ));
            let Some(body) = function.body else { continue };
            block(&body, &body.block, text, &mut lines);
        }
    }
    lines
}

fn block(body: &Body<'_>, block: &Block<'_>, text: &str, lines: &mut Vec<String>) {
    let at = |span: Span| &text[span.start as usize..span.end as usize];
    assert_eq!([at(block.start), at(block.end)], ["{", "}"]);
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
                    format!(
                        "{:?} {}{}",
                        it.type_name,
                        it.name.text,
                        value.unwrap_or_default()
                    )
                });
                shown.collect::<Vec<_>>().join(", ")
            }
            Statement::Return(span, value) => {
                assert!(at(*span).eq_ignore_ascii_case("return"));
                value.map_or("return".to_owned(), |value| {
                    format!("return {}", shown(body, value.id))
                })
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
            "static native Void Hurt(Int amount)",
            "static Void Attack(Int damage, Int armor)",
            "Hurt[(damage - armor)]",
        ]
    );
}

#[test]
fn sums_are_read_from_the_left() {
    assert_eq!(returned("1 - 2 + 3u"), "return ((1 - 2) + 3u)");
    assert_eq!(returned("1 - (2 + 3)"), "return (1 - (2 + 3))");
    assert_eq!(returned("((1))"), "return 1");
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
        outline("CLASS A; STATIC Static INT int(VOID) { ;; Return; } void ui(int void);"),
        ["class A", "static Int int()", "return", "Void ui(Int void)"]
    );
    assert_eq!(
        outline("class B { int Default(int default) { return default; } }"),
        ["class B", "Int Default(Int default)", "return default"]
    );
    assert!(outline(" // nothing").is_empty());
}

#[test]
fn an_expression_comes_after_its_parts() {
    let text = "class A { int F() { return (a - B.F(1, c)) + 2; } }";
    let mut tree = tree(text);
    let body = tree.classes[0].functions.remove(0).body.unwrap();

    for (index, expression) in body.expressions.iter().enumerate() {
        let parts = match &expression.kind {
            ExpressionKind::Integer { .. } | ExpressionKind::Name(_) => Vec::new(),
            ExpressionKind::Member(object, _) => vec![*object],
            ExpressionKind::Call(function, arguments) => {
                [&[*function], arguments.as_slice()].concat()
            }
            ExpressionKind::Binary(_, left, right) | ExpressionKind::Assign(left, right) => {
                vec![*left, *right]
            }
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
fn a_long_sum_is_accepted() {
    let text = format!(
        "class A {{ int F() {{ return 1{}; }} }}",
        " + 1".repeat(100_000)
    );

    assert_eq!(tree(&text).classes.len(), 1);
}
