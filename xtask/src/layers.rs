//! Checks that no stage of the library uses a later one, which the compiler
//! does not enforce between modules of one crate.

use std::fs;
use std::path::{Path, PathBuf};

/// Modules that every stage may use. They use no stage themselves.
const SHARED: &[&str] = &[
    "array",
    "bytecode",
    "double",
    "error",
    "escape",
    "format",
    "integer",
    "maths",
    "names",
    "quaternion",
    "source",
    "text",
    "types",
];

/// The stages in their order. Each may use those before it.
const STAGES: &[&str] = &["parse", "resolve", "check", "compile", "vm"];

/// Modules that no stage and no shared module may use, each with the only ones
/// that it may use itself.
const APART: &[(&str, &[&str])] = &[("excerpt", &["escape"])];

/// Files that join the stages, and so may use anything.
const JOINING: &[&str] = &["lib", "load", "main"];

/// Checks the library in the workspace at `root` and returns the problems
/// found, each with its file and line.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for (file, text) in library_files(root)? {
        problems.extend(check_file(&file, &text));
    }
    Ok(problems)
}

/// The library's Rust files in order, named from the workspace root, with
/// their text.
pub(crate) fn library_files(root: &Path) -> Result<Vec<(PathBuf, String)>, String> {
    let mut files = Vec::new();
    let mut folders = vec![root.join("src")];
    while let Some(folder) = folders.pop() {
        let failed = |error| format!("could not read {}: {error}", folder.display());
        for entry in fs::read_dir(&folder).map_err(failed)? {
            let path = entry.map_err(failed)?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|it| it == "rs") {
                let text = fs::read_to_string(&path)
                    .map_err(|error| format!("could not read {}: {error}", path.display()))?;
                files.push((path.strip_prefix(root).unwrap_or(&path).to_owned(), text));
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Checks one file, named from the workspace root.
fn check_file(file: &Path, text: &str) -> Vec<String> {
    let modules = module_path(file);
    let shown = file.display();
    let Some(module) = modules.first().map(String::as_str) else {
        return vec![format!("{shown}: this file belongs to no module")];
    };
    if JOINING.contains(&module) {
        return Vec::new();
    }
    let Some(allowed) = usable_by(module) else {
        return vec![format!(
            "{shown}: `{module}` is in no list; add it to xtask/src/layers.rs"
        )];
    };
    let words = words(text);
    let mut problems = Vec::new();
    for index in 0..words.len() {
        let rest = words.get(index..).unwrap_or_default();
        let problem = match rest {
            // Visibility, as in `pub(crate)`.
            [(_, "crate"), (_, ")"), ..] => None,
            [(_, "crate"), (_, ":"), (_, ":"), (_, name), ..] => (!allowed.contains(name))
                .then(|| format!("`{module}` must not use `crate::{name}`")),
            [(_, "crate"), ..] => Some("name the module after `crate`".to_owned()),
            [(_, "super"), ..] if leaves(rest, modules.len()) => {
                Some("write `crate::` instead of leaving the module with `super`".to_owned())
            }
            _ => None,
        };
        if let (Some(problem), Some((line, _))) = (problem, rest.first()) {
            problems.push(format!("{shown}:{line}: {problem}"));
        }
    }
    problems
}

/// The modules that a file stands for: `parse` and `tree` for
/// `src/parse/tree.rs`.
fn module_path(file: &Path) -> Vec<String> {
    let path = file.with_extension("");
    let parts = path.iter().skip(1).filter(|part| *part != "mod");
    parts
        .map(|part| part.to_string_lossy().into_owned())
        .collect()
}

/// The modules that `module` may use, or nothing if it is in no list.
fn usable_by(module: &str) -> Option<Vec<&'static str>> {
    if let Some((own, others)) = APART.iter().find(|(name, _)| *name == module) {
        return Some([&[*own], *others].concat());
    }
    let mut usable = SHARED.to_vec();
    if !SHARED.contains(&module) {
        let own = STAGES.iter().position(|stage| *stage == module)?;
        usable.extend(STAGES.iter().take(own + 1));
    }
    Some(usable)
}

/// Whether a path that starts with `super` reaches the root of the crate from
/// a module that is `depth` levels below it.
fn leaves(path: &[(usize, &str)], depth: usize) -> bool {
    let mut levels = 0;
    let mut rest = path;
    loop {
        match rest {
            [(_, "super"), (_, ":"), (_, ":"), after @ ..] => {
                levels += 1;
                rest = after;
            }
            [(_, "super"), ..] => return levels + 1 >= depth,
            // `super::{super::name}` goes up further inside the braces.
            [(_, "{"), group @ ..] => {
                let mut group = group.iter().take_while(|(_, word)| *word != ";");
                return levels >= depth || group.any(|(_, word)| *word == "super");
            }
            _ => return levels >= depth,
        }
    }
}

/// The words and signs of Rust code with their lines, without the lines that
/// are only a comment.
fn words(text: &str) -> Vec<(usize, &str)> {
    let mut words = Vec::new();
    for (number, line) in (1..).zip(text.lines()) {
        if line.trim_start().starts_with("//") {
            continue;
        }
        let is_sign = |character: char| !character.is_alphanumeric() && character != '_';
        for piece in line.split_inclusive(is_sign) {
            let word = piece.trim_end_matches(is_sign);
            let sign = piece.get(word.len()..).unwrap_or_default().trim();
            let found = [word, sign].into_iter().filter(|part| !part.is_empty());
            words.extend(found.map(|part| (number, part)));
        }
    }
    words
}

#[cfg(test)]
mod tests;
