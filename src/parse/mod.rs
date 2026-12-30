//! The first stage: from text to a syntax tree.

mod declaration;
mod expression;
mod reader;
mod token;
mod tokenize;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the check stage will read the rest of the tree")
)]
pub(crate) mod tree;

use crate::error::Errors;
use reader::Reader;
use tree::Tree;

/// Reads the script of one package, whose spans start at `position`. What is
/// missing from the tree because of an error has been reported.
pub(crate) fn parse<'text>(text: &'text str, position: u32, errors: &mut Errors) -> Tree<'text> {
    Reader::new(text, position, errors).tree()
}

#[cfg(test)]
mod tests;
