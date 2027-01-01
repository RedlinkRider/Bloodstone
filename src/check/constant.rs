//! Calculates expressions made of constants, with the same results as at run
//! time. A condition needs that to know what it rules out.

use super::Checker;
use super::tree::{ExpressionId, ExpressionKind};
use crate::double;
use crate::integer;
use crate::maths::{Extreme, direction};
use crate::names::NameValue;
use crate::parse::tree::{BinaryOperator, LogicalOperator, UnaryOperator};
use crate::types::{TextId, Type};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Constant {
    /// Also a `bool`, as 0 or 1.
    Int(i32),
    /// A number marked with `u`.
    Uint(u32),
    Double(f64),
    Text(TextId),
    Name(NameValue),
    Null,
}

impl Constant {
    pub(super) fn is_true(self) -> bool {
        match self {
            Self::Int(value) => value != 0,
            Self::Uint(value) => value != 0,
            Self::Double(value) => value != 0.0,
            // QUIRK(a-name-can-be-empty): and is true then. Seen in UZDoom 5.0.4.
            Self::Name(name) => name != NameValue::NONE,
            // QUIRK(a-constant-text-is-false): seen in UZDoom 5.0.4.
            Self::Text(_) | Self::Null => false,
        }
    }

    /// The type of the constant if nothing asks for another one.
    pub(super) const fn natural_type(self) -> Type {
        match self {
            Self::Int(_) | Self::Uint(_) => Type::Int,
            Self::Double(_) => Type::Double,
            Self::Text(_) => Type::String,
            Self::Name(_) => Type::Name,
            Self::Null => Type::Null,
        }
    }

    pub(super) fn int(self) -> i32 {
        match self {
            Self::Int(value) => value,
            Self::Uint(value) => value.cast_signed(),
            Self::Double(value) => double::to_int(value),
            Self::Text(_) | Self::Name(_) | Self::Null => 0,
        }
    }

    fn double(self) -> f64 {
        match self {
            Self::Int(value) => value.into(),
            Self::Uint(value) => value.into(),
            Self::Double(value) => value,
            Self::Text(_) | Self::Name(_) | Self::Null => 0.0,
        }
    }

    /// The constant as an expression of that type.
    pub(super) fn converted(self, needed: Type) -> ExpressionKind {
        match (needed, self) {
            (Type::Bool, _) => ExpressionKind::Truth(self.is_true()),
            // QUIRK(a-constant-remembers-how-it-was-written): so `int(4000000000u)`
            // still becomes the `double` 4000000000. Seen in UZDoom 5.0.4.
            (Type::Int | Type::Uint, Self::Uint(value)) => ExpressionKind::Unsigned(value),
            (Type::Int | Type::Uint, _) => ExpressionKind::Integer(self.int()),
            (Type::Double, _) => ExpressionKind::Double(self.double()),
            (Type::String, Self::Text(text)) => ExpressionKind::Text(text),
            (Type::Name, Self::Name(name)) => ExpressionKind::Name(name),
            // Only `null` fits any of these, as `renamed` comes first.
            _ => ExpressionKind::Null,
        }
    }
}

impl Checker<'_, '_> {
    /// The value of an expression that is a constant.
    pub(super) fn constant(&self, id: ExpressionId) -> Option<Constant> {
        match self.checked.expressions.get(id.0)?.kind {
            ExpressionKind::Truth(value) => Some(Constant::Int(value.into())),
            ExpressionKind::Integer(value) => Some(Constant::Int(value)),
            ExpressionKind::Unsigned(value) => Some(Constant::Uint(value)),
            ExpressionKind::Double(value) => Some(Constant::Double(value)),
            ExpressionKind::Text(text) => Some(Constant::Text(text)),
            ExpressionKind::Name(name) => Some(Constant::Name(name)),
            ExpressionKind::Null => Some(Constant::Null),
            _ => None,
        }
    }

    /// The value of an expression whose parts make it a constant, and the first
    /// of those parts, which are not needed any more.
    pub(super) fn calculated(&self, kind: &ExpressionKind) -> Option<(Constant, ExpressionId)> {
        match *kind {
            ExpressionKind::Unary(operator, value) => {
                let mut constant = self.constant(value)?;
                if let (UnaryOperator::Negate, Constant::Uint(_)) = (operator, constant)
                    && !self.is_unsigned(value)
                {
                    constant = Constant::Int(constant.int());
                }
                Some((unary(operator, constant), value))
            }
            ExpressionKind::Extreme(which, ref values) => {
                let first = *values.first()?;
                let mut values = values.iter().map(|it| self.constant(*it));
                let start = values.next()??;
                let found = values.try_fold(start, |best, it| Some(extreme(which, best, it?)));
                Some((found?, first))
            }
            ExpressionKind::Clamp {
                value, low, high, ..
            } => {
                let lowest = extreme(Extreme::Max, self.constant(value)?, self.constant(low)?);
                Some((extreme(Extreme::Min, lowest, self.constant(high)?), value))
            }
            ExpressionKind::Abs(value) => {
                let found = match self.constant(value)? {
                    Constant::Uint(it) => {
                        Constant::Uint(it.cast_signed().wrapping_abs().cast_unsigned())
                    }
                    it => Constant::Int(it.int().wrapping_abs()),
                };
                Some((found, value))
            }
            ExpressionKind::Direction { y, x } => {
                let result = direction(self.constant(y)?.double(), self.constant(x)?.double());
                Some((Constant::Double(result), y))
            }
            ExpressionKind::Maths(function, value) => {
                let result = function.of(self.constant(value)?.double());
                Some((Constant::Double(result), value))
            }
            ExpressionKind::Binary(operator, left, right) => {
                // QUIRK(constants-calculate-with-a-sign): but this one looks at
                // the type. Seen in UZDoom 5.0.4.
                let operator = match operator {
                    BinaryOperator::ShiftRight if self.is_unsigned(left) => {
                        BinaryOperator::ShiftRightUnsigned
                    }
                    _ => operator,
                };
                let (first, second) = (self.constant(left)?, self.constant(right)?);
                let result = match (first, second) {
                    // QUIRK(only-two-texts-join-to-a-constant): and the check of `..`
                    // has joined those. Seen in UZDoom 5.0.4.
                    _ if operator == BinaryOperator::Join => None,
                    (Constant::Text(first), Constant::Text(second)) => {
                        let is_so = self.compared_texts(operator, first, second);
                        is_so.map(|it| Constant::Int(it.into()))
                    }
                    (Constant::Name(first), Constant::Name(second)) => {
                        let is_so = (first == second) == (operator == BinaryOperator::Equal);
                        Some(Constant::Int(is_so.into()))
                    }
                    _ => binary(operator, first, second),
                };
                Some((result?, left))
            }
            ExpressionKind::Logical(operator, left, right) => {
                let settles = operator == LogicalOperator::Or;
                let values = [self.constant(left), self.constant(right)];
                let is_settled =
                    |value: &Option<Constant>| value.is_some_and(|it| it.is_true() == settles);
                // QUIRK(constants-can-remove-a-call): `F() || true` is a
                // constant too, and so does not even call the function. Seen in UZDoom 5.0.4.
                if values.iter().any(is_settled) {
                    Some((Constant::Int(settles.into()), self.checked.start(left)))
                } else if values.iter().all(Option::is_some) {
                    Some((Constant::Int((!settles).into()), left))
                } else {
                    None
                }
            }
            ExpressionKind::Conditional(condition, then, otherwise) => {
                let is_so = self.constant(condition)?.is_true();
                let chosen = if is_so { then } else { otherwise };
                Some((self.constant(chosen)?, condition))
            }
            _ => None,
        }
    }
}

/// The smaller or larger constant, written like `best`.
// QUIRK(constants-calculate-with-a-sign): so 1 is smaller than `4000000000u` only
// without the `u`. Seen in UZDoom 5.0.4.
pub(super) fn extreme(which: Extreme, best: Constant, other: Constant) -> Constant {
    match (best, other) {
        (Constant::Double(_), _) | (_, Constant::Double(_)) => {
            Constant::Double(which.of(other.double(), best.double()))
        }
        (Constant::Uint(_), _) => Constant::Uint(which.of(other.int(), best.int()).cast_unsigned()),
        _ => Constant::Int(which.of(other.int(), best.int())),
    }
}

fn unary(operator: UnaryOperator, value: Constant) -> Constant {
    match (operator, value) {
        (UnaryOperator::LogicalNot, _) => Constant::Int((!value.is_true()).into()),
        (UnaryOperator::Negate, Constant::Int(value)) => Constant::Int(value.wrapping_neg()),
        (UnaryOperator::Negate, Constant::Uint(value)) => Constant::Uint(value.wrapping_neg()),
        // Not the negative 0 that a variable gives.
        (UnaryOperator::Negate, Constant::Double(value)) => Constant::Double(0.0 - value),
        (UnaryOperator::BitNot, Constant::Int(_) | Constant::Uint(_)) => {
            Constant::Int(!value.int())
        }
        // Bits of a `double` have been refused, and so has `-null`.
        (UnaryOperator::Plus | UnaryOperator::BitNot | UnaryOperator::Negate, _) => value,
    }
}

/// Division by 0 has no result.
fn binary(operator: BinaryOperator, left: Constant, right: Constant) -> Option<Constant> {
    let is_double = |it| matches!(it, Constant::Double(_));
    // The order compares them as they were written.
    if !is_double(left) && !is_double(right) && operator != BinaryOperator::Order {
        // QUIRK(constants-calculate-with-a-sign): so `5u > -1` is true, but not
        // `five > -1` with a variable. Seen in UZDoom 5.0.4.
        return integers(operator, left.int(), right.int()).map(Constant::Int);
    }
    let (left, right) = (left.double(), right.double());
    let result = match operator {
        BinaryOperator::Add => left + right,
        BinaryOperator::Subtract => left - right,
        BinaryOperator::Multiply => left * right,
        BinaryOperator::Divide => return double::divide(left, right).map(Constant::Double),
        // QUIRK(remainders-of-fractions-round-down): `-7.5 % 2` is -1.5 for
        // constants, but 0.5 if one of them is a variable. Seen in UZDoom 5.0.4.
        BinaryOperator::Remainder if right != 0.0 => left % right,
        BinaryOperator::Power => double::power(left, right),
        BinaryOperator::Order => return Some(Constant::Int(double::order(left, right))),
        _ => return compare(operator, left, right).map(|is_so| Constant::Int(is_so.into())),
    };
    Some(Constant::Double(result))
}

#[expect(clippy::float_cmp, reason = "this is what `==` means")]
fn compare(operator: BinaryOperator, left: f64, right: f64) -> Option<bool> {
    Some(match operator {
        BinaryOperator::Equal => left == right,
        BinaryOperator::NotEqual => left != right,
        BinaryOperator::Like => double::is_like(left, right),
        BinaryOperator::Less => left < right,
        BinaryOperator::LessEqual => left <= right,
        BinaryOperator::Greater => left > right,
        BinaryOperator::GreaterEqual => left >= right,
        _ => return None,
    })
}

/// Division by 0 has no result.
const fn integers(operator: BinaryOperator, left: i32, right: i32) -> Option<i32> {
    Some(match operator {
        BinaryOperator::Add => left.wrapping_add(right),
        BinaryOperator::Subtract => left.wrapping_sub(right),
        BinaryOperator::Multiply => left.wrapping_mul(right),
        BinaryOperator::Divide => return integer::divide(left, right),
        BinaryOperator::Remainder => return integer::remainder(left, right),
        BinaryOperator::ShiftLeft => integer::shift_left(left, right),
        BinaryOperator::ShiftRight => integer::shift_right(left, right),
        BinaryOperator::ShiftRightUnsigned => integer::shift_right_unsigned(left, right),
        BinaryOperator::BitAnd => left & right,
        BinaryOperator::BitOr => left | right,
        BinaryOperator::BitXor => left ^ right,
        // Only the first two come here.
        BinaryOperator::Equal
        | BinaryOperator::Like
        | BinaryOperator::Power
        | BinaryOperator::Dot
        | BinaryOperator::Cross
        | BinaryOperator::Join
        | BinaryOperator::Order => (left == right) as i32,
        BinaryOperator::NotEqual => (left != right) as i32,
        BinaryOperator::Less => (left < right) as i32,
        BinaryOperator::LessEqual => (left <= right) as i32,
        BinaryOperator::Greater => (left > right) as i32,
        BinaryOperator::GreaterEqual => (left >= right) as i32,
    })
}
