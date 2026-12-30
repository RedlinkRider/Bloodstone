//! Expressions: everything that has a value.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{BinaryOperator, Body, Expression, ExpressionId, ExpressionKind, Root};
use crate::source::Span;

/// How deeply brackets and arguments may be nested. Reading them uses the
/// stack of the host. UZDoom has no limit and reads 3,000 levels, but no
/// written script comes near this one.
const MAX_DEPTH: usize = 256;

/// The operators between two values, with how tightly they bind. Those that
/// bind the same are read from the left.
const BINARY_OPERATORS: &[(Sign, u8, BinaryOperator)] = &[
    (Sign::Plus, 12, BinaryOperator::Add),
    (Sign::Minus, 12, BinaryOperator::Subtract),
];

/// An operator between two values.
#[derive(Clone, Copy)]
enum Infix {
    /// Binds the least, and is read from the right.
    Assign,
    Binary(BinaryOperator, u8),
}

impl Infix {
    /// Whether this operator applies before `next`, which stands behind it.
    const fn comes_before(self, next: Self) -> bool {
        match (self, next) {
            (Self::Assign, _) => false,
            (Self::Binary(..), Self::Assign) => true,
            (Self::Binary(_, level), Self::Binary(_, next)) => level >= next,
        }
    }
}

impl<'text> Reader<'text, '_> {
    /// Reads an expression into `body`.
    pub(super) fn expression(&mut self, body: &mut Body<'text>) -> Parsed<Root> {
        let first = ExpressionId(body.expressions.len());
        let id = self.operators(body, 0)?;
        Ok(Root { id, first })
    }

    /// Reads operators and the values between them. `depth` counts the
    /// expressions that this one is nested in.
    ///
    /// Operators wait until the next one shows whether it binds less tightly.
    /// They wait in a list and not on the stack of the host, so that a long
    /// expression without brackets has no limit.
    fn operators(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<ExpressionId> {
        if depth > MAX_DEPTH {
            return self.fail("this expression is nested too deeply");
        }
        let mut waiting: Vec<(Infix, ExpressionId, Span)> = Vec::new();
        loop {
            let mut start = self.span();
            let mut value = self.operand(body, depth)?;
            let next = self.infix()?;
            while let Some((infix, left, left_start)) =
                waiting.pop_if(|(before, ..)| next.is_none_or(|next| before.comes_before(next)))
            {
                let kind = match infix {
                    Infix::Assign => ExpressionKind::Assign(left, value),
                    Infix::Binary(operator, _) => ExpressionKind::Binary(operator, left, value),
                };
                start = left_start;
                value = add(body, kind, self.span_from(start));
            }
            let Some(infix) = next else {
                return Ok(value);
            };
            waiting.push((infix, value, start));
            self.advance();
        }
    }

    /// The operator that comes next, if any.
    fn infix(&mut self) -> Parsed<Option<Infix>> {
        match self.peek() {
            Some(TokenKind::Sign(Sign::Assign)) => Ok(Some(Infix::Assign)),
            Some(TokenKind::Sign(sign)) => match BINARY_OPERATORS.iter().find(|it| it.0 == sign) {
                Some(&(_, level, operator)) => Ok(Some(Infix::Binary(operator, level))),
                None if can_follow_expression(sign) => Ok(None),
                None => self.unsupported(),
            },
            Some(TokenKind::Keyword(Keyword::Cross | Keyword::Dot | Keyword::Is)) => {
                self.unsupported()
            }
            _ => Ok(None),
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
                let inner = self.operators(body, depth + 1)?;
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
            arguments.push(self.operators(body, depth + 1)?);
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
