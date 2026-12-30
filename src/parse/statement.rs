//! Statements: what a function does, step by step.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{Block, Body, ExpressionKind, Statement};
use crate::source::Span;

/// How deeply statements may be nested, as each level uses the stack of the
/// host. No written script comes near this.
const MAX_DEPTH: usize = 128;

impl<'text> Reader<'text, '_> {
    /// Reads the body of a function, which starts with a curly bracket.
    pub(super) fn body(&mut self) -> Parsed<Body<'text>> {
        let mut body = Body::default();
        body.block = self.block(&mut body, 0)?;
        Ok(body)
    }

    /// `depth` counts the statements that this block is nested in.
    fn block(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Block> {
        if depth > MAX_DEPTH {
            return self.fail("this block is nested too deeply");
        }
        let mut block = Block {
            start: self.span(),
            ..Block::default()
        };
        self.advance();
        loop {
            block.end = self.span();
            if self.accept(Sign::RightCurly) {
                return Ok(block);
            }
            if !self.accept(Sign::Semicolon) {
                let statement = self.statement(body, depth)?;
                block.statements.push(statement);
            }
        }
    }

    fn statement(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement> {
        let span = self.span();
        let statement = match self.peek() {
            None => return self.unexpected("`}` at the end of the function"),
            Some(TokenKind::Keyword(Keyword::Return)) => {
                self.advance();
                self.results(body, span)?
            }
            Some(TokenKind::Keyword(Keyword::Static)) => {
                return self.fail("`static` cannot stand in a function yet");
            }
            Some(TokenKind::Keyword(word)) if starts_statement(word) => {
                return self.unsupported();
            }
            Some(TokenKind::Sign(Sign::LeftCurly)) => {
                return self.block(body, depth + 1).map(Statement::Block);
            }
            Some(_) => self.evaluate(body)?,
        };
        self.expect(Sign::Semicolon, "`;`")?;
        Ok(statement)
    }

    /// Reads what follows `return`, which stands at `span`.
    fn results(&mut self, body: &mut Body<'text>, span: Span) -> Parsed<Statement> {
        if self.is_at(Sign::Semicolon) {
            return Ok(Statement::Return(span, None));
        }
        let value = self.expression(body)?;
        if self.is_at(Sign::Comma) {
            return self.fail("several results are not supported yet");
        }
        Ok(Statement::Return(span, Some(value)))
    }

    fn evaluate(&mut self, body: &mut Body<'text>) -> Parsed<Statement> {
        let value = self.expression(body)?;
        let last = body.expressions.last().map(|it| &it.kind);
        // Two names in a row, such as `int damage`.
        if let (Some(ExpressionKind::Name(_)), Some(TokenKind::Identifier(_))) = (last, self.peek())
        {
            return self.fail("a local variable is not supported yet");
        }
        Ok(Statement::Evaluate(value))
    }
}

/// Whether a keyword starts a statement, and so has no place outside of a
/// function.
pub(super) const fn starts_statement(word: Keyword) -> bool {
    matches!(
        word,
        Keyword::Break
            | Keyword::Case
            | Keyword::Continue
            | Keyword::Do
            | Keyword::Else
            | Keyword::For
            | Keyword::ForEach
            | Keyword::Goto
            | Keyword::If
            | Keyword::Let
            | Keyword::Return
            | Keyword::Switch
            | Keyword::Until
            | Keyword::While
    )
}
