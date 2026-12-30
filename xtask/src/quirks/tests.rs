use super::compare;

const DOCUMENT: &str = "# Quirks\n\n## Copied\n\n### Loops go on\n\n```c\n### No entry\n```\n\n\
                        ## Not copied\n\n### Dividing by -1\n";

fn problems(text: &str) -> Vec<String> {
    compare(DOCUMENT, &[("src/a.rs".into(), text.to_owned())])
}

#[test]
fn marks_and_entries_that_fit_are_accepted() {
    let text = "// QUIRK(loops-go-on): seen.\nfn f() {}\n    // QUIRK(dividing-by--1): seen.";

    assert!(problems(text).is_empty());
    assert!(problems("// QUIRK(loops-go-on)").is_empty());
}

#[test]
fn an_entry_that_is_copied_needs_a_mark() {
    assert_eq!(
        problems("fn f() {}"),
        ["dev-docs/quirks.md:5: no code is marked with `QUIRK(loops-go-on)`"]
    );
}

#[test]
fn a_mark_needs_the_name_of_an_entry() {
    for mark in ["QUIRK: odd", "QUIRK(no-entry): odd", "QUIRK(loops-go-on"] {
        let found = problems(&format!("// QUIRK(loops-go-on): seen.\n// {mark}"));

        assert_eq!(found.len(), 1, "{mark}");
        assert!(found[0].starts_with("src/a.rs:2: "), "{mark}");
    }
}
