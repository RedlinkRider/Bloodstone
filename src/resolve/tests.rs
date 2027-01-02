use super::array::{ArrayTypes, Element};
use super::{Meaning, Resolved, resolve};
use crate::error::Errors;
use crate::parse::parse;
use crate::source::Sources;
use crate::types::{ClassId, FunctionId, Parameter, References, Signature, Type};

/// The names in `texts`, one package each, which have no errors.
fn resolved<'text>(texts: &[&'text str]) -> Resolved<'text> {
    let mut sources = Sources::default();
    let mut errors = Errors::default();
    let trees = texts.iter().map(|text| {
        let whole = sources.add("test.zs", text).unwrap();
        parse(text, whole.start, &mut errors)
    });
    let trees = trees.collect();
    let resolved = resolve(trees, &mut errors);
    if let Err(error) = errors.finish(&sources) {
        panic!("{error}");
    }
    resolved
}

/// The meanings in the function with this number.
fn meanings(resolved: &Resolved<'_>, function: usize) -> Vec<Meaning> {
    let body = resolved.functions[function].body.as_ref().unwrap();
    assert_eq!(body.meanings.len(), body.tree.expressions.len());
    body.meanings.clone()
}

#[test]
fn the_names_in_rules_are_found() {
    let resolved = resolved(&[include_str!("../../samples/rules.zs")]);

    let hurt = resolved
        .index
        .find_function(ClassId::new(0), "HURT")
        .unwrap();
    assert!(resolved.functions[hurt.index()].body.is_none());
    assert_eq!(resolved.functions[1].name.text, "Attack");
    assert_eq!(
        resolved.functions[1].signature,
        Signature {
            parameters: vec![Parameter::of(Type::Int); 2],
            results: vec![],
            has_format: false,
        }
    );
    assert_eq!(
        meanings(&resolved, 1),
        [
            Meaning::Function(hurt),
            Meaning::Local(0),
            Meaning::Local(1),
            Meaning::Value,
            Meaning::Value,
        ]
    );
}

#[test]
fn functions_are_found_in_later_classes_and_packages() {
    let resolved = resolved(&[
        "class A { static int G() { return b.f() + K(); } static int K() { return 1; } }",
        "class B { static int F() { return A.K(); } }",
    ]);

    let expected = [
        Meaning::Class(ClassId::new(1)),
        Meaning::Function(FunctionId::new(2)),
        Meaning::Value,
        Meaning::Function(FunctionId::new(1)),
        Meaning::Value,
        Meaning::Value,
    ];
    assert_eq!(meanings(&resolved, 0), expected);
    assert_eq!(resolved.functions[2].class, ClassId::new(1));
}

// UZDoom 5.0.4 accepts all of these, and returns the first `a`.
#[test]
fn names_may_repeat() {
    let resolved = resolved(&[
        "class A { static int F(int F) { return F(F); } static int G(int a, int A) { return a; } }",
    ]);

    assert_eq!(
        meanings(&resolved, 0),
        [
            Meaning::Function(FunctionId::new(0)),
            Meaning::Local(0),
            Meaning::Value
        ]
    );
    assert_eq!(meanings(&resolved, 1), [Meaning::Local(0)]);
}

#[test]
fn the_body_of_a_native_function_is_ignored() {
    let resolved = resolved(&["class A { native static int F() { return missing; } }"]);

    assert!(resolved.functions[0].body.is_none());
}

#[test]
fn a_class_knows_which_of_its_own_fields_hold_objects() {
    let resolved = resolved(&["class B : A { C z; int b; A a; bool c; C d, e; } \
         class A { int x; A y; } class C : B { int only; } class D : C { D it; }"]);

    let references = |class| resolved.index.references(ClassId::new(class)).objects;
    assert_eq!(references(0), [2, 4, 6, 7]);
    assert_eq!(references(1), [1]);
    assert!(references(2).is_empty());
    assert_eq!(references(3), [9]);
}

#[test]
fn a_class_knows_which_of_its_own_fields_hold_texts() {
    let text = "struct S { int a; string b; } class A { string a; S b; B c; string d; } \
         class B : A { vector2 e; string f; S g; }";
    let resolved = resolved(&[text]);
    let ids = resolved.index.classes();
    let references: Vec<_> = ids.map(|it| resolved.index.references(it)).collect();
    let texts = |it: &References| it.texts.clone();
    assert!(
        references
            .iter()
            .any(|it| texts(it) == [0, 2, 4] && it.objects == [3])
    );
    assert!(
        references
            .iter()
            .any(|it| texts(it) == [7, 9] && it.objects.is_empty())
    );
}

#[test]
fn each_type_of_array_has_one_number() {
    let mut types = ArrayTypes::default();
    let mut add = |result, is_float| types.growing(Element { result, is_float });
    let numbers = [
        add(Type::Int, false),
        add(Type::Double, false),
        add(Type::Double, true),
    ];
    assert_eq!(numbers.map(|it| it.unwrap().0), [0, 1, 2]);
    assert_eq!(add(Type::Double, false), numbers[1]);
    for class in 3..1 << 16 {
        let id = add(Type::Object(ClassId::new(class)), false);
        assert_eq!(id.map(crate::types::LayoutId::index), Some(class));
    }
    assert_eq!(add(Type::Name, false), None);
    assert_eq!(add(Type::Int, false), numbers[0]);
}
