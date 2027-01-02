//! Statements: what a function does, step by step.

use super::declaration::ARRAY;
use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{Arm, Block, Body, Local, Loop, Root, Statement};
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
            Some(TokenKind::Keyword(Keyword::If)) => return self.condition(body, depth),
            Some(TokenKind::Sign(Sign::LeftSquare)) => {
                let (span, targets) = self.targets(|it| it.expression(body))?;
                let value = self.expression(body)?;
                Statement::SetAll {
                    span,
                    targets,
                    value,
                }
            }
            Some(TokenKind::Keyword(Keyword::Let))
                if self.peek_second() == Some(TokenKind::Sign(Sign::LeftSquare)) =>
            {
                self.advance();
                let (span, names) = self.targets(|it| it.name("the name of the variable"))?;
                let value = self.expression(body)?;
                Statement::LetAll { span, names, value }
            }
            Some(_) if self.is_at_variable() => self.locals(body)?,
            Some(TokenKind::Keyword(Keyword::While | Keyword::Until)) => {
                return self.while_loop(body, depth);
            }
            Some(TokenKind::Keyword(Keyword::Do)) => return self.do_loop(body, depth),
            Some(TokenKind::Keyword(Keyword::For)) => return self.for_loop(body, depth),
            Some(TokenKind::Keyword(Keyword::Break)) => {
                self.advance();
                Statement::Break(span)
            }
            Some(TokenKind::Keyword(Keyword::Continue)) => {
                self.advance();
                Statement::Continue(span)
            }
            Some(TokenKind::Keyword(Keyword::Switch)) => return self.switch(body, depth),
            Some(TokenKind::Keyword(Keyword::Case)) => {
                self.advance();
                let value = self.expression(body)?;
                self.expect(Sign::Colon, "`:`")?;
                return Ok(Statement::Case(self.span_from(span), Some(value)));
            }
            // It can also be a name.
            Some(TokenKind::Keyword(Keyword::Default))
                if self.peek_second() == Some(TokenKind::Sign(Sign::Colon)) =>
            {
                self.advance();
                self.advance();
                return Ok(Statement::Case(self.span_from(span), None));
            }
            Some(TokenKind::Keyword(Keyword::Else)) => {
                return self.unexpected("a statement");
            }
            Some(TokenKind::Keyword(word)) if starts_statement(word) => {
                return self.unsupported();
            }
            Some(TokenKind::Sign(Sign::LeftCurly)) => {
                return self.block(body, depth + 1).map(Statement::Block);
            }
            Some(_) => Statement::Evaluate(self.expression(body)?),
        };
        self.expect(Sign::Semicolon, "`;`")?;
        Ok(statement)
    }

    /// Reads an `if` with everything that belongs to it.
    fn condition(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
        let (mut arms, mut otherwise) = (Vec::new(), None);
        // A long row of `else if` is a list and does not nest.
        while self.accept_keyword(Keyword::If) {
            let condition = self.in_brackets(body, "`(` after `if`")?;
            let then = self.branch(body, depth + 1)?;
            arms.push(Arm { condition, then });
            if !self.accept_keyword(Keyword::Else) {
                break;
            }
            if self.peek() != Some(TokenKind::Keyword(Keyword::If)) {
                otherwise = Some(self.branch(body, depth + 1)?);
                break;
            }
        }
        Ok(Statement::If { arms, otherwise })
    }

    fn switch(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
        let start = self.span();
        self.advance();
        let value = self.in_brackets(body, "`(` after `switch`")?;
        if !self.is_at(Sign::LeftCurly) {
            return self.unexpected("`{` after `switch`");
        }
        let body = self.block(body, depth + 1)?;
        Ok(Statement::Switch { start, value, body })
    }

    fn in_brackets(&mut self, body: &mut Body<'text>, start: &str) -> Parsed<Root> {
        self.expect(Sign::LeftRound, start)?;
        let condition = self.expression(body)?;
        self.expect(Sign::RightRound, "`)`")?;
        Ok(condition)
    }

    /// Reads `while` or `until` with its condition. Tells whether the loop goes
    /// on if that holds.
    fn loop_condition(&mut self, body: &mut Body<'text>) -> Parsed<(Root, bool)> {
        let (goes_on_if, start) = if self.accept_keyword(Keyword::While) {
            (true, "`(` after `while`")
        } else if self.accept_keyword(Keyword::Until) {
            (false, "`(` after `until`")
        } else {
            return self.unexpected("`while` or `until`");
        };
        Ok((self.in_brackets(body, start)?, goes_on_if))
    }

    fn while_loop(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
        let start = self.span();
        let (condition, goes_on_if) = self.loop_condition(body)?;
        Ok(Statement::Loop(Loop {
            start,
            condition: Some(condition),
            goes_on_if,
            checks_first: true,
            steps: Vec::new(),
            body: self.branch(body, depth + 1)?,
        }))
    }

    /// Reads a loop with its condition at the end. No semicolon follows.
    fn do_loop(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
        let start = self.span();
        self.advance();
        let round = self.branch(body, depth + 1)?;
        let (condition, goes_on_if) = self.loop_condition(body)?;
        Ok(Statement::Loop(Loop {
            start,
            condition: Some(condition),
            goes_on_if,
            checks_first: false,
            steps: Vec::new(),
            body: round,
        }))
    }

    fn for_loop(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Statement<'text>> {
        let start = self.span();
        self.advance();
        self.expect(Sign::LeftRound, "`(` after `for`")?;
        let mut statements = Vec::new();
        if self.is_at_variable() {
            statements.push(self.locals(body)?);
        } else if !self.is_at(Sign::Semicolon) {
            let first = self.expressions(body)?;
            statements.extend(first.into_iter().map(Statement::Evaluate));
        }
        self.expect(Sign::Semicolon, "`;`")?;
        let condition = if self.is_at(Sign::Semicolon) {
            None
        } else {
            Some(self.expression(body)?)
        };
        self.expect(Sign::Semicolon, "`;`")?;
        let steps = if self.is_at(Sign::RightRound) {
            Vec::new()
        } else {
            self.expressions(body)?
        };
        self.expect(Sign::RightRound, "`)`")?;
        statements.push(Statement::Loop(Loop {
            start,
            condition,
            goes_on_if: true,
            checks_first: true,
            steps,
            // The loop is nested in the block with its variables.
            body: self.branch(body, depth + 2)?,
        }));
        Ok(Statement::Block(Block {
            statements,
            start,
            end: self.span_from(start),
        }))
    }

    /// Reads expressions with commas between them.
    fn expressions(&mut self, body: &mut Body<'text>) -> Parsed<Vec<Root>> {
        let mut expressions = vec![self.expression(body)?];
        while self.accept(Sign::Comma) {
            expressions.push(self.expression(body)?);
        }
        Ok(expressions)
    }

    /// Reads a block or a single statement, which then counts as one.
    fn branch(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Block<'text>> {
        if self.is_at(Sign::LeftCurly) {
            return self.block(body, depth);
        }
        if depth > MAX_DEPTH {
            return self.fail("this statement is nested too deeply");
        }
        let start = self.span();
        let statements = if self.accept(Sign::Semicolon) {
            Vec::new()
        } else {
            vec![self.statement(body, depth)?]
        };
        let end = self.span_from(start);
        Ok(Block {
            statements,
            start,
            end,
        })
    }

    /// Reads what follows `return`, which stands at `span`.
    fn results(&mut self, body: &mut Body<'text>, span: Span) -> Parsed<Statement<'text>> {
        if self.is_at(Sign::Semicolon) {
            return Ok(Statement::Return(span, Vec::new()));
        }
        Ok(Statement::Return(span, self.expressions(body)?))
    }

    /// Reads what takes the results of a function: the brackets with something
    /// read by `next` in them, and `=`.
    fn targets<T>(
        &mut self,
        mut next: impl FnMut(&mut Self) -> Parsed<T>,
    ) -> Parsed<(Span, Vec<T>)> {
        let start = self.span();
        self.advance();
        let mut targets = vec![next(self)?];
        while self.accept(Sign::Comma) {
            targets.push(next(self)?);
        }
        if targets.len() == 1 && self.is_at(Sign::RightSquare) {
            return self.fail("only several variables stand in square brackets");
        }
        self.expect(Sign::RightSquare, "`,` or `]`")?;
        let span = self.span_from(start);
        self.expect(Sign::Assign, "`=`")?;
        Ok((span, targets))
    }

    /// Whether the declaration of a variable comes next.
    fn is_at_variable(&mut self) -> bool {
        match self.peek() {
            Some(TokenKind::Keyword(Keyword::Let)) => true,
            Some(TokenKind::Identifier(word)) => match self.peek_second() {
                Some(TokenKind::Identifier(_)) => true,
                Some(TokenKind::Sign(Sign::Less)) => word.eq_ignore_ascii_case(ARRAY),
                _ => false,
            },
            _ => false,
        }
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
            let sizes = self.sizes(body)?;
            let (mut value, mut list) = (None, Vec::new());
            if self.accept(Sign::Assign) {
                if self.accept(Sign::LeftCurly) {
                    list = self.expressions(body)?;
                    self.expect(Sign::RightCurly, "`,` or `}`")?;
                } else {
                    value = Some(self.expression(body)?);
                }
            }
            locals.push(Local {
                type_name,
                name,
                sizes,
                value,
                list,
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
