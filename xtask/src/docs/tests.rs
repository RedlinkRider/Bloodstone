use super::{Document, Target, check_link, check_name, named_file, parse};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The links and file names of `text` with their lines.
fn references(text: &str) -> Vec<(usize, String)> {
    parse(text)
        .references
        .into_iter()
        .map(|reference| {
            let (Target::Link(name) | Target::File(name)) = reference.target;
            (reference.line, name)
        })
        .collect()
}

fn anchors(text: &str) -> Vec<String> {
    parse(text).anchors.into_iter().collect()
}

#[test]
fn links_and_file_names_are_found_with_their_lines() {
    let text = "# Title\n\nSee [a](a.md),\n[`b`\ntwo](b.md#c \"b\")\nand \
                `door.rs:12`.\n\n`x.rs`\n";

    assert_eq!(
        references(text),
        [
            (3, "a.md".to_owned()),
            (5, "b.md#c".to_owned()),
            (6, "door.rs".to_owned()),
            (8, "x.rs".to_owned()),
        ]
    );
}

#[test]
fn code_blocks_and_links_inside_code_are_skipped() {
    let text = "```sh\n# no heading\n[a](a.md) `b.rs`\n~~~\n```\n\n\
                `[c](c.md)`\n`` `d.rs` ``\n[e](e.md)\n";

    assert_eq!(references(text), [(9, "e.md".to_owned())]);
    assert!(anchors(text).is_empty());
}

#[test]
fn an_open_backtick_ends_with_its_paragraph() {
    assert_eq!(references("a ` b\n\n[c](c.md)\n"), [(3, "c.md".to_owned())]);
}

#[test]
fn text_that_goes_on_in_the_next_line_is_found() {
    let continued = |text| parse(text).continued;

    assert_eq!(continued("one\ntwo\nthree\n\nfour\n"), [2, 3]);
    assert_eq!(continued("- one\n  two\n- three\n"), [2]);
    assert_eq!(continued("1. one\ntwo\n"), [2]);
    assert_eq!(continued("> one\n> two\n"), [2]);
    assert_eq!(continued("```sh\na\nb\n```\none\ntwo\n"), [6]);
    assert_eq!(continued("---\na: b\nc: d\n---\none\ntwo\n"), [6]);
}

#[test]
fn blocks_and_deliberate_breaks_may_follow_a_line() {
    for text in [
        "# Title\ntext\n## Next\n",
        "Items:\n- one\n  * two\n1. three\n2) four\n",
        "| a | b |\n|---|---|\n| c | d |\n",
        "> one\n>\n> two\n",
        "> [!NOTE]\n> one\n",
        "one  \ntwo\\\nthree\n",
        "Title\n===\ntext\n---\n",
        "text\n```sh\na\nb\n```\ntext\n",
    ] {
        let continued = parse(text).continued;
        assert!(continued.is_empty(), "{text:?}: {continued:?}");
    }
}

#[test]
fn html_blocks_may_span_lines_until_a_blank_one() {
    let continued = |text| parse(text).continued;

    assert_eq!(continued("<p>\n  <a>\n  b\n</p>\n\none\ntwo\n"), [7]);
    assert_eq!(continued("# Title\n<!-- one\ntwo -->\n"), []);
    assert_eq!(continued("<https://example.com> one\ntwo\n"), [2]);
    assert_eq!(continued("<kbd>A</kbd> one\ntwo\n"), [2]);
}

#[test]
fn anchors_follow_the_rules_of_github() {
    let text = "## The `World` type\n## Same\n### Same\n\
                ## [Name](a.md), 16:9 & más_x\n#not a heading\n";

    assert_eq!(
        anchors(text),
        ["name-169--más_x", "same", "same-1", "the-world-type"]
    );
}

#[test]
fn code_spans_name_files_by_extension_or_workspace_folder() {
    let name = |span| named_file(span);

    assert_eq!(name("check/types.rs:40").as_deref(), Some("check/types.rs"));
    assert_eq!(name("xtask/src").as_deref(), Some("xtask/src"));
    assert_eq!(name("p_doors.c"), None);
    assert_eq!(name("<name>/tests.rs"), None);
    assert_eq!(name("and/or"), None);
    assert_eq!(name(".rs"), None);
}

#[test]
fn missing_files_and_headings_are_reported() {
    let documents: BTreeMap<PathBuf, Document> =
        [("dev-docs/roadmap.md".into(), parse("# Bugs\n"))].into();
    let check = |link| {
        check_link(
            &root(),
            Path::new("dev-docs/verification.md"),
            link,
            &documents,
        )
    };

    assert_eq!(check("roadmap.md#bugs"), None);
    assert_eq!(check("../src/lib.rs#L4"), None);
    assert_eq!(check("/README.md"), None);
    assert_eq!(check("https://example.com/none.md#none"), None);
    assert!(check("roadmap.md#none").is_some_and(|it| it.contains("heading")));
    assert!(check("none.md").is_some_and(|it| it.contains("file")));
    assert!(check("../../outside.md").is_some());
    assert!(
        check("#none").is_none(),
        "the document itself is not listed"
    );
}

#[test]
fn a_named_file_may_be_the_end_of_a_path() {
    let files = [PathBuf::from("src/check/types.rs")];
    let check = |document: &str, name| check_name(&root(), Path::new(document), name, &files);

    assert_eq!(check("dev-docs/roadmap.md", "check/types.rs"), None);
    assert_eq!(
        check("dev-docs/roadmap.md", "/dev-docs/verification.md"),
        None
    );
    assert!(check("dev-docs/roadmap.md", "k/types.rs").is_some());
    assert!(check("dev-docs/roadmap.md", "elsewhere.rs").is_some());
    assert_eq!(
        check("dev-docs/engineering-standards.md", "name/tests.rs"),
        None
    );
    assert_eq!(check("CHANGELOG.md", "removed.rs"), None);
}
