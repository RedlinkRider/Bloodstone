//! Compares the quirks marked in the library with those described in the
//! documents, so that neither goes missing.

use std::fs;
use std::path::{Path, PathBuf};

use crate::docs::{heading, slug};
use crate::layers::library_files;

const DOCUMENT: &str = "dev-docs/quirks.md";

/// The section whose entries all need a mark in the code.
const COPIED: &str = "Copied";

/// An entry of the document.
struct Entry {
    line: usize,
    name: String,
    is_copied: bool,
}

/// Checks the library in the workspace at `root` and returns the problems
/// found, each with its file and line.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, String> {
    let document = fs::read_to_string(root.join(DOCUMENT))
        .map_err(|error| format!("could not read {DOCUMENT}: {error}"))?;
    Ok(compare(&document, &library_files(root)?))
}

fn compare(document: &str, files: &[(PathBuf, String)]) -> Vec<String> {
    let entries = entries(document);
    let mut marked = Vec::new();
    let mut problems = Vec::new();
    for (file, text) in files {
        for (line, mark) in (1..).zip(text.lines()) {
            let Some((_, mark)) = mark.split_once("// QUIRK") else {
                continue;
            };
            let name = mark
                .strip_prefix('(')
                .and_then(|rest| rest.split_once(')'))
                .map(|(name, _)| name);
            let problem = match name {
                Some(name) if entries.iter().any(|entry| entry.name == name) => {
                    marked.push(name);
                    continue;
                }
                Some(name) => format!("no entry `{name}` in {DOCUMENT}"),
                None => format!("name the entry of {DOCUMENT}, as in `QUIRK(name): ...`"),
            };
            problems.push(format!("{}:{line}: {problem}", file.display()));
        }
    }
    let missing = entries
        .iter()
        .filter(|entry| entry.is_copied && !marked.contains(&entry.name.as_str()));
    problems.extend(missing.map(|Entry { line, name, .. }| {
        format!("{DOCUMENT}:{line}: no code is marked with `QUIRK({name})`")
    }));
    problems
}

/// The headings of the third level, outside of examples.
fn entries(document: &str) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut is_copied = false;
    let mut in_example = false;
    for (line, text) in (1..).zip(document.lines()) {
        in_example ^= text.starts_with("```");
        let Some(title) = heading(text).filter(|_| !in_example) else {
            continue;
        };
        if text.starts_with("### ") {
            let name = slug(title);
            entries.push(Entry {
                line,
                name,
                is_copied,
            });
        } else {
            is_copied = title == COPIED;
        }
    }
    entries
}

#[cfg(test)]
mod tests;
