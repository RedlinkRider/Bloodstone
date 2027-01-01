use super::check;
use super::tree::{Body, ExpressionId, ExpressionKind, Root, Statement};
use crate::error::Errors;
use crate::parse::parse;
use crate::parse::tree::BinaryOperator;
use crate::resolve::resolve;
use crate::source::Sources;
use crate::types::{FunctionId, Type};

fn checked(text: &str) -> Vec<Option<Body>> {
    let mut sources = Sources::default();
    let whole = sources.add("test.zs", text).unwrap();
    let mut errors = Errors::default();
    let trees = vec![parse(text, whole.start, &mut errors)];
    let resolved = resolve(trees, &mut errors);
    let bodies = check(&resolved, &mut errors).bodies;
    errors.finish(&sources).unwrap();
    bodies
}

#[test]
fn only_values_and_calls_remain_with_their_types() {
    let bodies = checked(
        "class Game { native static void Hurt(int a); \
         static int F(int a, int b) { Game.Hurt(b - 1); return a; } }",
    );

    let [None, Some(body)] = &bodies[..] else {
        panic!("{bodies:?}");
    };
    let found = body.expressions.iter().map(|it| (&it.kind, it.result));
    let difference =
        ExpressionKind::Binary(BinaryOperator::Subtract, ExpressionId(0), ExpressionId(1));
    let expected = [
        (&ExpressionKind::Local(1, 0), Some(Type::Int)),
        (&ExpressionKind::Integer(1), Some(Type::Int)),
        (&difference, Some(Type::Int)),
        (
            &ExpressionKind::Call(FunctionId::new(0), vec![ExpressionId(2)]),
            None,
        ),
        (&ExpressionKind::Local(0, 0), Some(Type::Int)),
    ];
    assert_eq!(found.collect::<Vec<_>>(), expected);
    // Both the difference and the call are placed where they start.
    assert!(body.expressions[2].span.start > body.expressions[3].span.start);
    let [first, last] = [(3, 0), (4, 4)].map(|(id, first)| Root {
        id: ExpressionId(id),
        first: ExpressionId(first),
    });
    assert_eq!(body.block.statements[0], Statement::Evaluate(first));
    assert!(
        matches!(&body.block.statements[1], Statement::Return(_, roots) if roots[..] == [last])
    );
}

/// Seen in UZDoom 5.0.4, as the errors in `tests/scripts/errors/check`.
#[test]
fn what_fits_is_accepted() {
    checked(
        "class A { static void V() { return; F(1); } static void W() {} \
         static int G() { { { return 1; } } } \
         static int F(int a) { 1; F(a); V(); return F(4000000000u) + 1u; } }",
    );
}
