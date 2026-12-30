//! Checks the links, heading anchors, file names and line breaks in the
//! Markdown documents.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Component, Path, PathBuf};

/// Folders whose documents are checked and whose files a document may name,
/// besides the workspace root's own files.
const ROOTS: &[&str] = &[
    "dev-docs", "examples", "public", "samples", "src", "tests", "xtask",
];

/// Extensions of the files a code span may name.
const NAMED_FILES: &[&str] = &["md", "rs", "sh", "toml", "yml"];

/// Tags that start a block of HTML, which goes on until a blank line.
const HTML_BLOCKS: &[&str] = &[
    "blockquote",
    "center",
    "details",
    "div",
    "dl",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "ol",
    "p",
    "summary",
    "table",
    "ul",
];

/// Documents whose file names are those of the time they describe.
const HISTORY: &[&str] = &["CHANGELOG.md"];

/// File names that documents give on purpose although no such file exists.
const NAMES_ELSEWHERE: &[(&str, &[&str])] = &[
    // Examples of how to name, and not to name, a module's files.
    (
        "dev-docs/engineering-standards.md",
        &[
            "check/check.rs",
            "check/mod.rs",
            "check/types.rs",
            "check.rs",
            "mod.rs",
            "name/tests.rs",
            "tests/",
        ],
    ),
];

struct Document {
    anchors: BTreeSet<String>,
    references: Vec<Reference>,
    /// Lines that go on with the text of the line above.
    continued: Vec<usize>,
}

struct Reference {
    line: usize,
    target: Target,
}

#[derive(Debug, PartialEq)]
enum Target {
    Link(String),
    File(String),
}

/// Checks every document under `root` and returns the problems found, each
/// with its file and line.
pub(crate) fn check(root: &Path) -> Result<Vec<String>, String> {
    let files = workspace_files(root)?;
    let mut documents = BTreeMap::new();
    for file in files.iter().filter(|file| has_extension(file, &["md"])) {
        let text = fs::read_to_string(root.join(file))
            .map_err(|error| format!("could not read {}: {error}", file.display()))?;
        documents.insert(file.clone(), parse(&text));
    }
    let mut problems = Vec::new();
    for (file, document) in &documents {
        for line in &document.continued {
            problems.push(format!(
                "{}:{line}: continues the line above; write a paragraph or list item as one line",
                file.display()
            ));
        }
        for Reference { line, target } in &document.references {
            let problem = match target {
                Target::Link(link) => check_link(root, file, link, &documents),
                Target::File(name) => check_name(root, file, name, &files),
            };
            if let Some(problem) = problem {
                problems.push(format!("{}:{line}: {problem}", file.display()));
            }
        }
    }
    Ok(problems)
}

/// The files at the workspace root and in [`ROOTS`], relative to `root`.
fn workspace_files(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut folders = vec![PathBuf::new()];
    while let Some(folder) = folders.pop() {
        let path = root.join(&folder);
        let failed = |error| format!("could not read {}: {error}", path.display());
        for entry in fs::read_dir(&path).map_err(failed)? {
            let entry = entry.map_err(failed)?;
            let name = folder.join(entry.file_name());
            let kind = entry.file_type().map_err(failed)?;
            if kind.is_file() {
                files.push(name);
            } else if kind.is_dir()
                && (folder != Path::new("") || ROOTS.iter().any(|root| name == Path::new(root)))
            {
                folders.push(name);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn has_extension(file: &Path, extensions: &[&str]) -> bool {
    file.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extensions.contains(&extension))
}

fn parse(text: &str) -> Document {
    let mut anchors = BTreeSet::new();
    let mut headings: BTreeMap<String, usize> = BTreeMap::new();
    let mut references = Vec::new();
    let mut continued = Vec::new();
    let mut fence = None;
    let mut paragraph = (1, String::new());
    let mut in_html = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let marker = ["```", "~~~"]
            .into_iter()
            .find(|marker| trimmed.starts_with(marker))
            // Metadata at the top of a file is skipped like a code block.
            .or((line == "---" && (index == 0 || fence == Some("---"))).then_some("---"));
        if marker.is_some() && (fence.is_none() || fence == marker) {
            fence = if fence.is_some() { None } else { marker };
        } else if fence.is_none() {
            if let Some(heading) = heading(line) {
                let slug = slug(heading);
                let repeats = headings.entry(slug.clone()).or_default();
                anchors.insert(match *repeats {
                    0 => slug,
                    count => format!("{slug}-{count}"),
                });
                *repeats += 1;
            }
            if !trimmed.is_empty() {
                in_html |= starts_html(trimmed);
                let above = paragraph.1.lines().next_back();
                if !in_html && above.is_some_and(|above| continues(above, line)) {
                    continued.push(index + 1);
                }
                paragraph.1.push_str(line);
                paragraph.1.push('\n');
                continue;
            }
        }
        references_in(&paragraph.1, paragraph.0, &mut references);
        paragraph = (index + 2, String::new());
        in_html = false;
    }
    references_in(&paragraph.1, paragraph.0, &mut references);
    Document {
        anchors,
        references,
        continued,
    }
}

/// Whether `line` goes on with the text of the line `above`, instead of
/// starting a block of its own or following a deliberate line break.
fn continues(above: &str, line: &str) -> bool {
    let (above, line) = (unquoted(above), unquoted(line));
    let ended = above.is_empty()
        || above.ends_with("  ")
        || above.ends_with('\\')
        || above.starts_with('|')
        // The first line of a GitHub note, such as `[!NOTE]`.
        || (above.starts_with("[!") && above.trim_end().ends_with(']'))
        || is_rule(above)
        || heading(above).is_some();
    !ended && !starts_block(line)
}

/// Whether `line` starts a comment or one of the [`HTML_BLOCKS`].
fn starts_html(line: &str) -> bool {
    let Some(tag) = line.strip_prefix('<') else {
        return false;
    };
    let name = tag
        .trim_start_matches('/')
        .split(|character: char| !character.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default();
    tag.starts_with("!--") || HTML_BLOCKS.contains(&name)
}

/// `line` without its indentation and the marks of a block quote.
fn unquoted(line: &str) -> &str {
    line.trim_start_matches([' ', '\t', '>'])
}

fn starts_block(line: &str) -> bool {
    let after_number = line.trim_start_matches(|character: char| character.is_ascii_digit());
    let numbered = after_number.len() < line.len()
        && [". ", ") "]
            .iter()
            .any(|mark| after_number.starts_with(mark));
    line.is_empty()
        || numbered
        || ["- ", "* ", "+ ", "|"]
            .iter()
            .any(|mark| line.starts_with(mark))
        || heading(line).is_some()
        || is_rule(line)
}

/// Whether `line` is a horizontal rule or underlines a heading.
fn is_rule(line: &str) -> bool {
    let line = line.trim_end();
    line.len() >= 3
        && ["-", "=", "*", "_"]
            .iter()
            .any(|mark| line.trim_start_matches(mark).is_empty())
}

pub(crate) fn heading(line: &str) -> Option<&str> {
    let text = line.trim_start_matches('#');
    let level = line.len() - text.len();
    ((1..=6).contains(&level) && text.starts_with(' ')).then(|| text.trim())
}

/// The anchor GitHub gives a heading: the shown text in lower case, spaces as
/// hyphens, and no other punctuation than hyphens and underscores.
pub(crate) fn slug(heading: &str) -> String {
    let mut shown = String::new();
    let mut rest = heading;
    while let Some((before, after)) = rest.split_once("](") {
        shown.push_str(before);
        rest = after.split_once(')').map_or("", |(_, after)| after);
    }
    shown.push_str(rest);
    shown
        .chars()
        .filter_map(|character| match character {
            ' ' => Some('-'),
            '-' | '_' => Some(character),
            _ => character.is_alphanumeric().then_some(character),
        })
        .flat_map(char::to_lowercase)
        .collect()
}

/// Collects the links and named files of one paragraph that starts at `line`.
fn references_in(paragraph: &str, line: usize, found: &mut Vec<Reference>) {
    let mut line = line;
    let mut rest = paragraph;
    while !rest.is_empty() {
        let (prose, after) = match rest.find('`') {
            Some(start) => rest.split_at(start),
            None => (rest, ""),
        };
        links_in(prose, line, found);
        line += prose.matches('\n').count();
        let inside = after.trim_start_matches('`');
        let ticks = &"`".repeat(after.len() - inside.len());
        let (span, after) = match inside.split_once(ticks.as_str()) {
            Some(parts) if !ticks.is_empty() => parts,
            _ => ("", inside),
        };
        if let Some(name) = named_file(span) {
            found.push(Reference {
                line,
                target: Target::File(name),
            });
        }
        line += span.matches('\n').count();
        rest = after;
    }
}

fn links_in(prose: &str, line: usize, found: &mut Vec<Reference>) {
    let mut line = line;
    for (index, part) in prose.split("](").enumerate() {
        if index > 0 {
            let target = part
                .trim_start()
                .split([')', ' ', '\n'])
                .next()
                .unwrap_or_default();
            found.push(Reference {
                line,
                target: Target::Link(target.to_owned()),
            });
        }
        line += part.matches('\n').count();
    }
}

/// The file or folder a code span names, without a line number.
fn named_file(span: &str) -> Option<String> {
    let name = match span.split_once(':') {
        Some((name, line)) if line.parse::<u32>().is_ok() => name,
        _ => span,
    };
    let plain = |character: char| character.is_ascii_alphanumeric() || "._-/".contains(character);
    if name.is_empty() || !name.chars().all(plain) || name.starts_with('.') {
        return None;
    }
    let in_workspace = name
        .split_once('/')
        .is_some_and(|(folder, _)| ROOTS.contains(&folder));
    (in_workspace || has_extension(Path::new(name), NAMED_FILES)).then(|| name.to_owned())
}

fn check_link(
    root: &Path,
    file: &Path,
    link: &str,
    documents: &BTreeMap<PathBuf, Document>,
) -> Option<String> {
    if link.contains("://") || link.starts_with("mailto:") {
        return None;
    }
    let (path, anchor) = link.split_once('#').unwrap_or((link, ""));
    let target = if path.is_empty() {
        file.to_path_buf()
    } else {
        let folder = file.parent().unwrap_or(Path::new(""));
        let target = match path.strip_prefix('/') {
            Some(path) => normalized(Path::new(path)),
            None => normalized(&folder.join(path)),
        };
        match target {
            Some(target) if root.join(&target).exists() => target,
            _ => return Some(format!("link to a missing file: {link}")),
        }
    };
    let known = anchor.is_empty()
        || documents
            .get(&target)
            .is_none_or(|document| document.anchors.contains(anchor));
    (!known).then(|| format!("link to a missing heading: {link}"))
}

/// `path` without `.` and `..`; `None` outside the workspace.
fn normalized(path: &Path) -> Option<PathBuf> {
    let mut result = PathBuf::new();
    for part in path.components() {
        match part {
            Component::Normal(name) => result.push(name),
            Component::CurDir => {}
            Component::ParentDir if result.pop() => {}
            _ => return None,
        }
    }
    Some(result)
}

/// Documents may shorten a path to its end, such as `check/types.rs`.
fn check_name(root: &Path, file: &Path, name: &str, files: &[PathBuf]) -> Option<String> {
    let elsewhere = NAMES_ELSEWHERE
        .iter()
        .any(|(document, names)| file == Path::new(document) && names.contains(&name));
    let path = name.trim_start_matches('/');
    let known = elsewhere
        || HISTORY.iter().any(|history| file == Path::new(history))
        || files.iter().any(|file| file.ends_with(path))
        || root.join(path).exists();
    (!known).then(|| format!("no file with this name: {name}"))
}

#[cfg(test)]
mod tests;
