//! Expressions: everything that has a value.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{BinaryOperator, Body, Expression, ExpressionId, ExpressionKind, Root};
use crate::source::Span;

/// How deeply brackets and arguments may be nested. Reading them uses the
/// stack of the host. UZDoom has no limit and reads 3,000 levels, but no
/// written script comes near this one.
const MAX_DEPTH: usize = 256;

impl<'text> Reader<'text, '_> {
    /// Reads an expression into `body`.
    pub(super) fn expression(&mut self, body: &mut Body<'text>) -> Parsed<Root> {
        let first = ExpressionId(body.expressions.len());
        let id = self.sum(body, 0)?;
        Ok(Root { id, first })
    }

    /// `depth` counts the expressions that this one is nested in.
    fn sum(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<ExpressionId> {
        if depth > MAX_DEPTH {
            return self.fail("this expression is nested too deeply");
        }
        let start = self.span();
        let mut left = self.operand(body, depth)?;
        loop {
            let operator = match self.peek() {
                Some(TokenKind::Sign(Sign::Plus)) => BinaryOperator::Add,
                Some(TokenKind::Sign(Sign::Minus)) => BinaryOperator::Subtract,
                Some(TokenKind::Sign(sign)) if !can_follow_expression(sign) => {
                    return self.unsupported();
                }
                Some(TokenKind::Keyword(Keyword::Cross | Keyword::Dot | Keyword::Is)) => {
                    return self.unsupported();
                }
                _ => return Ok(left),
            };
            self.advance();
            let right = self.operand(body, depth)?;
            let kind = ExpressionKind::Binary(operator, left, right);
            left = add(body, kind, self.span_from(start));
        }
    }

    /// Reads a value with the calls and members behind it.
    fn operand(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<ExpressionId> {
        let start = self.span();
        let kind = match self.peek() {
            Some(TokenKind::Integer { value, unsigned }) => {
                ExpressionKind::Integer { value, unsigned }
            }
            Some(TokenKind::Sign(Sign::LeftRound)) => {
                self.advance();
                let inner = self.sum(body, depth + 1)?;
                if self.is_at(Sign::Comma) {
                    return self.fail("a vector is not supported yet");
                }
                self.expect(Sign::RightRound, "`)`")?;
                return self.calls_and_members(body, depth, start, inner);
            }
            Some(TokenKind::Keyword(word)) if can_start_expression(word) => {
                return self.unsupported();
            }
            Some(TokenKind::Sign(sign)) if !can_follow_expression(sign) => {
                return self.unsupported();
            }
            _ => match self.peek_name() {
                Some(name) => ExpressionKind::Name(name),
                None => return self.unexpected("a value"),
            },
        };
        self.advance();
        let value = add(body, kind, start);
        self.calls_and_members(body, depth, start, value)
    }

    fn calls_and_members(
        &mut self,
        body: &mut Body<'text>,
        depth: usize,
        start: Span,
        mut value: ExpressionId,
    ) -> Parsed<ExpressionId> {
        loop {
            let kind = if self.accept(Sign::Dot) {
                ExpressionKind::Member(value, self.name("a name after `.`")?)
            } else if self.accept(Sign::LeftRound) {
                ExpressionKind::Call(value, self.arguments(body, depth)?)
            } else {
                return Ok(value);
            };
            value = add(body, kind, self.span_from(start));
        }
    }

    /// Reads arguments up to the closing bracket.
    fn arguments(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Vec<ExpressionId>> {
        let mut arguments = Vec::new();
        if self.accept(Sign::RightRound) {
            return Ok(arguments);
        }
        loop {
            if self.is_at(Sign::Comma) || self.is_at(Sign::RightRound) {
                return self.fail("leaving out an argument is not supported yet");
            }
            arguments.push(self.sum(body, depth + 1)?);
            if !self.accept(Sign::Comma) {
                self.expect(Sign::RightRound, "`,` or `)`")?;
                return Ok(arguments);
            }
        }
    }
}

fn add<'text>(body: &mut Body<'text>, kind: ExpressionKind<'text>, span: Span) -> ExpressionId {
    let id = ExpressionId(body.expressions.len());
    body.expressions.push(Expression { kind, span });
    id
}

/// Whether a sign ends an expression. All others are operators.
const fn can_follow_expression(sign: Sign) -> bool {
    matches!(
        sign,
        Sign::RightRound
            | Sign::RightSquare
            | Sign::LeftCurly
            | Sign::RightCurly
            | Sign::Comma
            | Sign::Semicolon
            | Sign::Hash
            | Sign::At
            | Sign::Ellipsis
    )
}

/// Whether a keyword is a value, or an operator that stands before one.
const fn can_start_expression(word: Keyword) -> bool {
    matches!(
        word,
        Keyword::AlignOf
            | Keyword::Class
            | Keyword::False
            | Keyword::Function
            | Keyword::Null
            | Keyword::NullPtr
            | Keyword::SizeOf
            | Keyword::Super
            | Keyword::True
    )
}
