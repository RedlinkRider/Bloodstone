//! Text: the constants of the program, and what scripts calculate with it.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::constant::Constant;
use super::tree::{ExpressionId, ExpressionKind, relation};
use super::{Checker, Found, Shared};
use crate::names::NameValue;
use crate::parse::tree::BinaryOperator;
use crate::source::Span;
use crate::text::{only_character, unescaped};
use crate::types::{TextId, Type};

/// The constant texts of a program, each only once. The first one is empty.
#[derive(Debug)]
pub(super) struct Pool {
    texts: Vec<Arc<[u8]>>,
    numbers: BTreeMap<Arc<[u8]>, TextId>,
    /// How many bytes were joined to constants.
    joined: usize,
}

impl Default for Pool {
    fn default() -> Self {
        let empty = Arc::<[u8]>::default();
        Self {
            texts: vec![empty.clone()],
            numbers: BTreeMap::from([(empty, TextId::EMPTY)]),
            joined: 0,
        }
    }
}

impl Pool {
    fn add(&mut self, text: Vec<u8>) -> TextId {
        if let Some(known) = self.numbers.get(&text[..]) {
            return *known;
        }
        let text = Arc::<[u8]>::from(text);
        // Each takes at least one byte of a script, which are fewer.
        let id = TextId(u32::try_from(self.texts.len()).unwrap_or(u32::MAX));
        self.texts.push(text.clone());
        self.numbers.insert(text, id);
        id
    }

    /// Adds the text that two others make together, unless it is too long.
    fn join(&mut self, left: TextId, right: TextId) -> Option<TextId> {
        let (left, right) = (self.get(left), self.get(right));
        let joined = self.joined + left.len() + right.len();
        if joined > MAX_JOINED {
            return None;
        }
        let text = [left, right].concat();
        self.joined = joined;
        Some(self.add(text))
    }

    fn get(&self, id: TextId) -> &[u8] {
        self.texts
            .get(id.index())
            .map(|it| &**it)
            .unwrap_or_default()
    }

    pub(super) fn into_texts(self) -> Arc<Vec<Arc<[u8]>>> {
        Arc::new(self.texts)
    }
}

/// How many bytes all constants can have that are joined from others. Otherwise a
/// few lines could fill the memory, each with the text before it twice.
const MAX_JOINED: usize = 16 * 1024 * 1024;

impl Checker<'_, '_> {
    /// A text in quotes, which can have several parts.
    pub(super) fn text(&mut self, parts: &[&str], span: Span) -> Found {
        let mut text = Vec::new();
        for part in parts {
            unescaped(part.as_bytes(), &mut text);
        }
        let id = self.shared.texts.add(text);
        self.add(ExpressionKind::Text(id), Some(Type::String), span)
    }

    /// Makes a number of a constant text with one character, and tells whether it is
    /// one.
    // QUIRK(a-text-with-one-character-is-a-number): seen in UZDoom 5.0.4.
    pub(super) fn becomes_character(&mut self, id: ExpressionId, needed: Type) -> bool {
        let Some(Constant::Text(text)) = self.constant(id) else {
            return false;
        };
        let character = only_character(self.shared.texts.get(text));
        let expression = self.checked.expressions.get_mut(id.0);
        let Some((character, expression)) = character.zip(expression) else {
            return false;
        };
        expression.kind = ExpressionKind::Integer(character);
        expression.result = Some(needed);
        true
    }

    /// Makes a constant text of a name if a text is needed, or the other way round. Any
    /// other constant stays as it is.
    pub(super) fn renamed(&mut self, constant: Constant, needed: Type) -> Constant {
        let Shared { texts, names, .. } = &mut *self.shared;
        match (constant, needed) {
            (Constant::Name(name), Type::String) => {
                Constant::Text(texts.add(names.spelling(name).to_vec()))
            }
            // QUIRK(a-name-can-be-empty): but not one that was a text. Seen in UZDoom
            // 5.0.4.
            (Constant::Text(TextId::EMPTY), Type::Name) => Constant::Name(NameValue::NONE),
            (Constant::Text(text), Type::Name) => Constant::Name(names.value(texts.get(text))),
            _ => constant,
        }
    }

    /// Checks an operator with at least one text.
    pub(super) fn with_text(
        &mut self,
        operator: BinaryOperator,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let (first, second) = (self.type_of(left)?, self.type_of(right)?);
        if relation(operator).is_none() {
            self.errors.report(span, NO_TEXT);
            return None;
        }
        if first == second {
            let are_known = self.constant(left).and(self.constant(right)).is_some();
            // QUIRK(a-constant-cannot-be-a-bool): as with numbers.
            let result = if are_known { Type::Int } else { Type::Bool };
            return Some((ExpressionKind::Binary(operator, left, right), result));
        }
        if second.is_number() && self.becomes_character(left, Type::Int)
            || first.is_number() && self.becomes_character(right, Type::Int)
        {
            return self.binary(operator, left, right, span);
        }
        let (first, second) = (self.described(first), self.described(second));
        let message = format!("{first} cannot be compared with {second}");
        self.errors.report(span, message);
        None
    }

    /// Checks `..`, which makes a text of any two values.
    pub(super) fn joined(
        &mut self,
        left: ExpressionId,
        right: ExpressionId,
        span: Span,
    ) -> Option<(ExpressionKind, Type)> {
        let constants = [left, right].map(|it| {
            let constant = self.constant(it)?;
            match self.renamed(constant, Type::String) {
                Constant::Text(text) => Some(text),
                _ => None,
            }
        });
        let [Some(first), Some(second)] = constants else {
            let kind = ExpressionKind::Binary(BinaryOperator::Join, left, right);
            return Some((kind, Type::String));
        };
        let Some(text) = self.shared.texts.join(first, second) else {
            let message = "the constant texts that are joined have more than 16 MiB together";
            self.errors.report(span, message);
            return None;
        };
        self.checked.expressions.truncate(left.0);
        Some((ExpressionKind::Text(text), Type::String))
    }

    /// Whether a comparison of two constant texts is true.
    pub(super) fn compared_texts(
        &self,
        operator: BinaryOperator,
        left: TextId,
        right: TextId,
    ) -> Option<bool> {
        let texts = &self.shared.texts;
        Some(relation(operator)?.holds(texts.get(left), texts.get(right)))
    }

    pub(super) fn is_text(&self, id: ExpressionId) -> bool {
        self.type_of(id) == Some(Type::String)
    }
}

pub(super) const NO_TEXT: &str = "this operator needs a number, not a text";
