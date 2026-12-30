use super::parse;
use crate::error::Errors;
use crate::source::{Sources, Span};

/// The tree of `text`, which has no errors, with one line for each class and
/// function.
fn outline(text: &str) -> Vec<String> {
    let mut sources = Sources::default();
    let whole = sources.add("test.zs", text).unwrap();
    let mut errors = Errors::default();
    let tree = parse(text, whole.start, &mut errors);
    if let Err(error) = errors.finish(&sources) {
        panic!("{error}");
    }

    let at = |span: Span| &text[span.start as usize..span.end as usize];
    let mut lines = Vec::new();
    for class in tree.classes {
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
        }
    }
    lines
}

#[test]
fn classes_and_functions_become_a_tree() {
    assert_eq!(
        outline("class A { native static void F(int a, int b); int G(); } class B {}"),
        [
            "class A",
            "static native Void F(Int a, Int b)",
            "Int G()",
            "class B"
        ]
    );
}

// Everything here is accepted by the grammar of UZDoom at b3a66d026a.
#[test]
fn unusual_forms_are_accepted() {
    assert_eq!(
        outline(
            "CLASS A; STATIC Static INT int(VOID); void ui(int void); int Default(int default);"
        ),
        [
            "class A",
            "static Int int()",
            "Void ui(Int void)",
            "Int Default(Int default)"
        ]
    );
    assert!(outline(" // nothing").is_empty());
}
