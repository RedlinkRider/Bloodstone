use super::{APART, JOINING, SHARED, STAGES, check, check_file};
use std::path::Path;

/// The lines on which `text`, as the content of `file`, is refused.
fn refused(file: &str, text: &str) -> Vec<String> {
    let problems = check_file(Path::new(file), text);
    let line = |problem: &String| problem.split(':').nth(1).unwrap().to_owned();
    problems.iter().map(line).collect()
}

#[test]
fn a_stage_uses_itself_shared_modules_and_earlier_stages() {
    let text = "use crate::error::Errors;\n\
                use crate::parse::tree::{self, Name};\n\
                use crate::resolve::Resolved;\n\
                pub(crate) fn f(x: crate::source::Span) {}\n";

    assert!(refused("src/resolve/mod.rs", text).is_empty());
}

#[test]
fn a_stage_uses_no_later_stage_however_it_is_written() {
    for text in [
        "use crate::resolve::Resolved;",
        "fn f(x: crate::resolve::Resolved) {}",
        "use crate::\n    resolve;",
        "use crate::{error, resolve};",
        "use crate as root;",
        "use crate::Program;",
        "use crate::load::Package;",
        "use super::super::resolve;",
        "use super::{super::resolve, reader};",
    ] {
        assert_eq!(refused("src/parse/tree.rs", text), ["1"], "{text}");
    }
    assert_eq!(refused("src/parse/mod.rs", "\nuse super::resolve;"), ["2"]);
}

#[test]
fn shared_modules_use_no_stage() {
    assert_eq!(refused("src/error.rs", "use crate::parse::parse;"), ["1"]);
    assert_eq!(refused("src/error/tests.rs", "use crate::parse;"), ["1"]);
    assert!(refused("src/error.rs", "use crate::source::Span;").is_empty());
}

#[test]
fn a_module_apart_uses_almost_nothing_and_is_used_by_none() {
    let excerpt = |text| refused("src/excerpt.rs", text);
    assert!(excerpt("use crate::escape::escaped;").is_empty());
    assert_eq!(excerpt("use crate::error::ScriptError;"), ["1"]);
    assert_eq!(excerpt("use crate::parse::parse;"), ["1"]);

    let user = "use crate::excerpt::Excerpt;";
    for file in ["src/error.rs", "src/parse/mod.rs", "src/vm/mod.rs"] {
        assert_eq!(refused(file, user), ["1"], "{file}");
    }
}

#[test]
fn going_up_within_a_module_is_fine() {
    let text = "use super::reader::{Parsed, Reader};\npub(super) fn f() {}\n";
    assert!(refused("src/parse/tree.rs", text).is_empty());
    assert!(refused("src/parse/tokenize/tests.rs", "use super::super::token;").is_empty());
}

#[test]
fn comments_are_skipped_and_files_that_join_the_stages_are_free() {
    assert!(refused("src/parse/tree.rs", "/// See [`crate::vm`].").is_empty());
    assert!(refused("src/load.rs", "use crate::resolve::resolve;").is_empty());
}

#[test]
fn a_module_in_no_list_is_reported() {
    let problems = check_file(Path::new("src/unlisted/part.rs"), "");
    assert!(
        problems[0].contains("`unlisted` is in no list"),
        "{problems:?}"
    );
}

#[test]
fn every_listed_module_exists_and_the_library_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let apart: Vec<_> = APART.iter().map(|(name, _)| *name).collect();
    for module in [SHARED, STAGES, JOINING, &apart].concat() {
        let file = root.join("src").join(module);
        assert!(file.is_dir() || file.with_extension("rs").is_file());
    }
    assert_eq!(check(&root), Ok(Vec::new()));
}
