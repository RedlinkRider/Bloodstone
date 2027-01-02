//! Taking one token after the other, and going on after an error.

use super::token::{Keyword, Sign, Token, TokenKind};
use super::tokenize::Tokenizer;
use super::tree::Name;
use crate::error::{Errors, quoted};
use crate::source::Span;

/// Something could not be read, and the error has been reported.
#[derive(Debug)]
pub(super) struct Failed;

pub(super) type Parsed<T> = Result<T, Failed>;

#[derive(Debug)]
pub(super) struct Reader<'text, 'errors> {
    text: &'text str,
    /// The position of `text`, as in a [`Span`].
    position: u32,
    tokens: Tokenizer<'text, 'errors>,
    next: Option<Token<'text>>,
    /// The token after the next one, if it was looked at.
    second: Option<Option<Token<'text>>>,
    /// Where the last token taken ends.
    taken: u32,
    /// How many curly brackets are open.
    pub(super) braces: usize,
    has_failed: bool,
}

impl<'text, 'errors> Reader<'text, 'errors> {
    pub(super) fn new(text: &'text str, position: u32, errors: &'errors mut Errors) -> Self {
        let mut tokens = Tokenizer::new(text, position, errors);
        let next = tokens.next();
        Self {
            text,
            position,
            tokens,
            next,
            second: None,
            taken: position,
            braces: 0,
            has_failed: false,
        }
    }

    pub(super) fn peek(&self) -> Option<TokenKind<'text>> {
        self.next.map(|token| token.kind)
    }

    /// The token after the next one.
    pub(super) fn peek_second(&mut self) -> Option<TokenKind<'text>> {
        let second = self.second.get_or_insert_with(|| self.tokens.next());
        second.map(|token| token.kind)
    }

    pub(super) fn is_at(&self, sign: Sign) -> bool {
        self.peek() == Some(TokenKind::Sign(sign))
    }

    /// The span of the next token, or of the end of the text.
    pub(super) fn span(&self) -> Span {
        self.next.map_or_else(|| self.tokens.end(), |it| it.span)
    }

    pub(super) fn advance(&mut self) {
        if self.is_at(Sign::LeftCurly) {
            self.braces += 1;
        } else if self.is_at(Sign::RightCurly) {
            self.braces = self.braces.saturating_sub(1);
        }
        if let Some(token) = self.next {
            self.taken = token.span.end;
        }
        self.next = self.second.take().unwrap_or_else(|| self.tokens.next());
    }

    /// From the start of `first` to the last token taken.
    pub(super) const fn span_from(&self, first: Span) -> Span {
        Span {
            start: first.start,
            end: self.taken,
        }
    }

    fn accept_kind(&mut self, kind: TokenKind<'_>) -> bool {
        let found = self.peek() == Some(kind);
        if found {
            self.advance();
        }
        found
    }

    /// Takes the next token if it is this sign.
    pub(super) fn accept(&mut self, sign: Sign) -> bool {
        self.accept_kind(TokenKind::Sign(sign))
    }

    /// Takes the next token if it is this keyword.
    pub(super) fn accept_keyword(&mut self, keyword: Keyword) -> bool {
        self.accept_kind(TokenKind::Keyword(keyword))
    }

    pub(super) fn expect(&mut self, sign: Sign, expected: &str) -> Parsed<()> {
        if self.accept(sign) {
            Ok(())
        } else {
            self.unexpected(expected)
        }
    }

    /// The next token if it can be a name. `default` can: UZDoom 5.0.4 accepts
    /// it for functions and parameters.
    pub(super) fn peek_name(&self) -> Option<&'text str> {
        match self.peek()? {
            TokenKind::Identifier(text) => Some(text),
            TokenKind::Keyword(Keyword::Default) => Some(self.next_text()),
            _ => None,
        }
    }

    pub(super) fn name(&mut self, expected: &str) -> Parsed<Name<'text>> {
        let Some(text) = self.peek_name() else {
            return self.unexpected(expected);
        };
        let span = self.span();
        self.advance();
        Ok(Name { text, span })
    }

    /// Fails because the language allows something else here.
    pub(super) fn unexpected<T>(&mut self, expected: &str) -> Parsed<T> {
        if self.next.is_some() {
            let found = quoted(self.next_text());
            self.fail(&format!("expected {expected}, found {found}"))
        } else if self.has_failed {
            // The first error is the likely reason that something is missing.
            Err(Failed)
        } else {
            self.fail(&format!("expected {expected}, found the end of the script"))
        }
    }

    /// Fails because Bloodstone cannot read this part of the language yet.
    pub(super) fn unsupported<T>(&mut self) -> Parsed<T> {
        let found = quoted(self.next_text());
        self.fail(&format!("{found} is not supported yet"))
    }

    /// Fails at the next token, unless it is an error already reported.
    pub(super) fn fail<T>(&mut self, message: &str) -> Parsed<T> {
        self.has_failed = true;
        if self.peek() != Some(TokenKind::Unreadable) {
            let span = self.span();
            self.tokens.report(span, message);
        }
        Err(Failed)
    }

    /// Fails at a place that was read already.
    pub(super) fn report<T>(&mut self, span: Span, message: &str) -> Parsed<T> {
        self.has_failed = true;
        self.tokens.report(span, message);
        Err(Failed)
    }

    pub(super) fn next_text(&self) -> &'text str {
        let index = |position: u32| usize::try_from(position.saturating_sub(self.position)).ok();
        let span = self.span();
        let range = index(span.start).zip(index(span.end));
        range
            .and_then(|(start, end)| self.text.get(start..end))
            .unwrap_or_default()
    }

    /// Goes on behind the declaration that failed: after the semicolon or
    /// closing bracket that ends it, or before the bracket that closes what it
    /// is in. `braces` tells how many brackets that has open.
    pub(super) fn skip_declaration(&mut self, braces: usize) {
        while self.next.is_some() {
            let closes = self.is_at(Sign::RightCurly);
            if closes && braces > 0 && self.braces <= braces {
                return;
            }
            let ends = closes || self.is_at(Sign::Semicolon);
            self.advance();
            if ends && self.braces <= braces {
                return;
            }
        }
    }
}
