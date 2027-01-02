//! Expressions: everything that has a value.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{
    Argument, BinaryOperator, Body, Expression, ExpressionId, ExpressionKind, LogicalOperator,
    Root, Step, UnaryOperator,
};
use crate::source::Span;

/// How deeply brackets and arguments may be nested. Reading them uses the
/// stack of the host. UZDoom has no limit and reads 3,000 levels, but no
/// written script comes near this one.
const MAX_DEPTH: usize = 256;

/// How many parts a vector has at most.
const MAX_PARTS: usize = 4;

/// The operators between two values, with how tightly they bind. Those that
/// bind the same are read from the left.
// QUIRK(bits-bind-more-tightly-than-comparisons): `&`, `^` and `|`, which bind
// less tightly in C. Seen in UZDoom 5.0.4.
const BINARY_OPERATORS: &[(Sign, u8, BinaryOperator)] = &[
    (Sign::Equal, 5, BinaryOperator::Equal),
    (Sign::NotEqual, 5, BinaryOperator::NotEqual),
    (Sign::ApproximatelyEqual, 5, BinaryOperator::Like),
    (Sign::Less, 6, BinaryOperator::Less),
    (Sign::LessEqual, 6, BinaryOperator::LessEqual),
    (Sign::Greater, 6, BinaryOperator::Greater),
    (Sign::GreaterEqual, 6, BinaryOperator::GreaterEqual),
    (Sign::LessGreaterEqual, 6, BinaryOperator::Order),
    (Sign::LessEqualGreater, 6, BinaryOperator::Order),
    (Sign::DotDot, 7, BinaryOperator::Join),
    (Sign::Or, 8, BinaryOperator::BitOr),
    (Sign::Xor, 9, BinaryOperator::BitXor),
    (Sign::And, 10, BinaryOperator::BitAnd),
    (Sign::ShiftLeft, 11, BinaryOperator::ShiftLeft),
    (Sign::ShiftRight, 11, BinaryOperator::ShiftRight),
    (
        Sign::UnsignedShiftRight,
        11,
        BinaryOperator::ShiftRightUnsigned,
    ),
    (Sign::Plus, 12, BinaryOperator::Add),
    (Sign::Minus, 12, BinaryOperator::Subtract),
    (Sign::Times, 13, BinaryOperator::Multiply),
    (Sign::Divide, 13, BinaryOperator::Divide),
    (Sign::Modulo, 13, BinaryOperator::Remainder),
    // QUIRK(powers-are-read-from-the-left): so `2 ** 3 ** 2` is 64. They also
    // bind less tightly than a sign, so `-7 ** 2` is 49. Seen in UZDoom 5.0.4.
    (Sign::Power, 14, BinaryOperator::Power),
];

/// The operators that are words, in the same way.
const BINARY_WORDS: &[(Keyword, u8, BinaryOperator)] = &[
    (Keyword::Cross, 13, BinaryOperator::Cross),
    (Keyword::Dot, 13, BinaryOperator::Dot),
];

/// The signs that calculate with a variable and set it to the result.
const CHANGES: &[(Sign, BinaryOperator)] = &[
    (Sign::PlusAssign, BinaryOperator::Add),
    (Sign::MinusAssign, BinaryOperator::Subtract),
    (Sign::TimesAssign, BinaryOperator::Multiply),
    (Sign::DivideAssign, BinaryOperator::Divide),
    (Sign::ModuloAssign, BinaryOperator::Remainder),
    (Sign::ShiftLeftAssign, BinaryOperator::ShiftLeft),
    (Sign::ShiftRightAssign, BinaryOperator::ShiftRight),
    (
        Sign::UnsignedShiftRightAssign,
        BinaryOperator::ShiftRightUnsigned,
    ),
    (Sign::AndAssign, BinaryOperator::BitAnd),
    (Sign::OrAssign, BinaryOperator::BitOr),
    (Sign::XorAssign, BinaryOperator::BitXor),
];

/// The operators before a value, which bind more tightly than all others.
const UNARY_OPERATORS: &[(Sign, UnaryOperator)] = &[
    (Sign::LogicalNot, UnaryOperator::LogicalNot),
    (Sign::Minus, UnaryOperator::Negate),
    (Sign::Not, UnaryOperator::BitNot),
    (Sign::Plus, UnaryOperator::Plus),
];

/// An operator between two values.
#[derive(Clone, Copy)]
enum Infix {
    Assign,
    Change(BinaryOperator),
    /// `? value :`, which stands between the condition and the last value.
    Conditional(ExpressionId),
    Logical(LogicalOperator),
    Binary(BinaryOperator, u8),
    Is,
}

/// An operator before a value.
enum Prefix {
    Unary(UnaryOperator),
    Step(Step),
}

impl Infix {
    /// Whether this operator applies before `next`, which stands behind it.
    const fn comes_before(self, next: Self) -> bool {
        // Assignments and conditions are read from the right.
        let is_from_left = !matches!(self.level(), 1 | 2);
        self.level() > next.level() || self.level() == next.level() && is_from_left
    }

    /// How tightly the operator binds.
    const fn level(self) -> u8 {
        match self {
            Self::Assign | Self::Change(_) => 1,
            Self::Conditional(_) => 2,
            Self::Logical(LogicalOperator::Or) => 3,
            Self::Logical(LogicalOperator::And) => 4,
            Self::Binary(_, level) => level,
            Self::Is => 6,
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
            let mut next = self.infix()?;
            while let Some((infix, left, left_start)) =
                waiting.pop_if(|(before, ..)| next.is_none_or(|next| before.comes_before(next)))
            {
                let kind = match infix {
                    Infix::Assign => ExpressionKind::Assign(left, value),
                    Infix::Change(operator) => ExpressionKind::Change(operator, left, value),
                    Infix::Conditional(then) => ExpressionKind::Conditional(left, then, value),
                    Infix::Logical(operator) => ExpressionKind::Logical(operator, left, value),
                    Infix::Binary(operator, _) => ExpressionKind::Binary(operator, left, value),
                    Infix::Is => ExpressionKind::Is(left, value),
                };
                start = left_start;
                value = add(body, kind, self.span_from(start));
            }
            let Some(infix) = &mut next else {
                return Ok(value);
            };
            self.advance();
            if let Infix::Conditional(then) = infix {
                *then = self.operators(body, depth + 1)?;
                self.expect(Sign::Colon, "`:`")?;
            }
            waiting.push((*infix, value, start));
        }
    }

    /// The operator that comes next, if any.
    fn infix(&mut self) -> Parsed<Option<Infix>> {
        match self.peek() {
            Some(TokenKind::Sign(Sign::Assign)) => Ok(Some(Infix::Assign)),
            // The value in the middle is not read yet.
            Some(TokenKind::Sign(Sign::Question)) => Ok(Some(Infix::Conditional(ExpressionId(0)))),
            Some(TokenKind::Sign(Sign::LogicalAnd)) => {
                Ok(Some(Infix::Logical(LogicalOperator::And)))
            }
            Some(TokenKind::Sign(Sign::LogicalOr)) => Ok(Some(Infix::Logical(LogicalOperator::Or))),
            Some(TokenKind::Sign(sign)) => {
                if let Some(&(_, level, operator)) = BINARY_OPERATORS.iter().find(|it| it.0 == sign)
                {
                    Ok(Some(Infix::Binary(operator, level)))
                } else if let Some(&(_, operator)) = CHANGES.iter().find(|it| it.0 == sign) {
                    Ok(Some(Infix::Change(operator)))
                } else if can_follow_expression(sign) {
                    Ok(None)
                } else {
                    self.unsupported()
                }
            }
            Some(TokenKind::Keyword(Keyword::Is)) => Ok(Some(Infix::Is)),
            Some(TokenKind::Keyword(word)) => {
                let found = BINARY_WORDS.iter().find(|it| it.0 == word);
                Ok(found.map(|&(_, level, operator)| Infix::Binary(operator, level)))
            }
            _ => Ok(None),
        }
    }

    /// Reads a value with the operators before it.
    fn operand(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<ExpressionId> {
        let mut before = Vec::new();
        while let Some(TokenKind::Sign(sign)) = self.peek() {
            let prefix = if let Some(adds) = step(sign) {
                let is_before = true;
                Prefix::Step(Step { adds, is_before })
            } else if let Some(&(_, operator)) = UNARY_OPERATORS.iter().find(|it| it.0 == sign) {
                Prefix::Unary(operator)
            } else {
                break;
            };
            before.push((prefix, self.span()));
            self.advance();
        }
        let mut value = self.value(body, depth)?;
        for (prefix, start) in before.into_iter().rev() {
            let kind = match prefix {
                Prefix::Unary(operator) => ExpressionKind::Unary(operator, value),
                Prefix::Step(step) => ExpressionKind::Step(step, value),
            };
            value = add(body, kind, self.span_from(start));
        }
        Ok(value)
    }

    /// Reads a value with the calls, members, indexes, `++` and `--` behind it.
    fn value(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<ExpressionId> {
        let start = self.span();
        let kind = match self.peek() {
            Some(TokenKind::Integer { value, unsigned }) => {
                ExpressionKind::Integer { value, unsigned }
            }
            Some(TokenKind::Double(value)) => ExpressionKind::Double(value),
            Some(TokenKind::Keyword(Keyword::True)) => ExpressionKind::Truth(true),
            Some(TokenKind::Keyword(Keyword::False)) => ExpressionKind::Truth(false),
            Some(TokenKind::Keyword(Keyword::Null | Keyword::NullPtr)) => ExpressionKind::Null,
            Some(TokenKind::Keyword(Keyword::Super)) => ExpressionKind::Super,
            Some(TokenKind::Text(first)) => {
                let mut parts = vec![first];
                while let Some(TokenKind::Text(next)) = self.peek_second() {
                    self.advance();
                    parts.push(next);
                }
                ExpressionKind::Text(parts)
            }
            Some(TokenKind::QuotedName(name)) => ExpressionKind::QuotedName(name),
            Some(TokenKind::Sign(Sign::LeftRound)) => {
                self.advance();
                let inner = self.operators(body, depth + 1)?;
                let mut parts = vec![inner];
                while parts.len() < MAX_PARTS && self.accept(Sign::Comma) {
                    parts.push(self.operators(body, depth + 1)?);
                }
                self.expect(Sign::RightRound, "`)`")?;
                let value = if parts.len() == 1 {
                    inner
                } else {
                    add(body, ExpressionKind::Vector(parts), self.span_from(start))
                };
                return self.calls_and_members(body, depth, start, value);
            }
            Some(TokenKind::Keyword(word)) if can_start_expression(word) => {
                return self.unsupported();
            }
            _ => match self.peek_name() {
                Some(name) => ExpressionKind::Name(name),
                None => return self.unexpected("a value"),
            },
        };
        self.advance();
        let value = add(body, kind, self.span_from(start));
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
            } else if self.accept(Sign::LeftSquare) {
                let index = self.operators(body, depth + 1)?;
                self.expect(Sign::RightSquare, "`]`")?;
                ExpressionKind::Index(value, index)
            } else if self.accept(Sign::LeftRound) {
                ExpressionKind::Call(value, self.arguments(body, depth)?)
            } else if let Some(TokenKind::Sign(sign)) = self.peek()
                && let Some(adds) = step(sign)
            {
                self.advance();
                let is_before = false;
                ExpressionKind::Step(Step { adds, is_before }, value)
            } else {
                return Ok(value);
            };
            value = add(body, kind, self.span_from(start));
        }
    }

    /// Reads arguments up to the closing bracket.
    fn arguments(&mut self, body: &mut Body<'text>, depth: usize) -> Parsed<Vec<Argument<'text>>> {
        let mut arguments = Vec::new();
        if self.accept(Sign::RightRound) {
            return Ok(arguments);
        }
        loop {
            let has_name = self.peek_name().is_some()
                && self.peek_second() == Some(TokenKind::Sign(Sign::Colon));
            let name = if has_name {
                let name = self.name("the name of a parameter")?;
                self.advance();
                Some(name)
            } else {
                None
            };
            let first = ExpressionId(body.expressions.len());
            let id = self.operators(body, depth + 1)?;
            let value = Root { id, first };
            arguments.push(Argument { name, value });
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

/// Whether a sign adds 1 or subtracts it, if it does either.
const fn step(sign: Sign) -> Option<bool> {
    match sign {
        Sign::Increment => Some(true),
        Sign::Decrement => Some(false),
        _ => None,
    }
}

/// Whether a sign ends an expression. All others are operators.
const fn can_follow_expression(sign: Sign) -> bool {
    matches!(
        sign,
        Sign::RightRound
            | Sign::RightSquare
            | Sign::LeftCurly
            | Sign::RightCurly
            | Sign::Colon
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
        Keyword::AlignOf | Keyword::Class | Keyword::Function | Keyword::SizeOf
    )
}
