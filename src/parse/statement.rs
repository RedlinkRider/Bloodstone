//! Statements: what a function does, step by step.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{Block, Body, Local, Statement};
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
    fn block(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Block<'text>> {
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

    fn statement(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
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
            Some(TokenKind::Keyword(Keyword::Let)) => self.locals(body)?,
            Some(TokenKind::Keyword(word)) if starts_statement(word) => {
                return self.unsupported();
            }
            Some(TokenKind::Sign(Sign::LeftCurly)) => {
                return self.block(body, depth + 1).map(Statement::Block);
            }
            Some(TokenKind::Identifier(_))
                if matches!(self.peek_second(), Some(TokenKind::Identifier(_))) =>
            {
                self.locals(body)?
            }
            Some(_) => Statement::Evaluate(self.expression(body)?),
        };
        self.expect(Sign::Semicolon, "`;`")?;
        Ok(statement)
    }

    /// Reads what follows `return`, which stands at `span`.
    fn results(&mut self, body: &mut Body<'text>, span: Span) -> Parsed<Statement<'text>> {
        if self.is_at(Sign::Semicolon) {
            return Ok(Statement::Return(span, None));
        }
        let value = self.expression(body)?;
        if self.is_at(Sign::Comma) {
            return self.fail("several results are not supported yet");
        }
        Ok(Statement::Return(span, Some(value)))
    }

    /// Reads variables, from their type on.
    fn locals(&mut self, body: &mut Body<'text>) -> Parsed<Statement<'text>> {
        let type_name = if self.accept_keyword(Keyword::Let) {
            None
        } else {
            Some(self.type_name("a type")?)
        };
        let mut locals = Vec::new();
        loop {
            let name = self.name("the name of the variable")?;
            if self.is_at(Sign::LeftSquare) {
                return self.unsupported();
            }
            let value = if self.accept(Sign::Assign) {
                Some(self.expression(body)?)
            } else {
                None
            };
            locals.push(Local {
                type_name,
                name,
                value,
            });
            if !self.accept(Sign::Comma) {
                return Ok(Statement::Locals(locals));
            }
        }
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
