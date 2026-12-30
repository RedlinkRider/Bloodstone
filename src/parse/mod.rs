//! The first stage: from text to a syntax tree.

mod token;
mod tokenize;

pub(crate) use tokenize::Tokenizer;
