//! `min`, `max` and `clamp`, which compare their numbers in pairs.

use super::expression::Use;
use super::{Compiled, Compiler};
use crate::bytecode::{Instruction, Register};
use crate::check::tree::{ExpressionId, ExpressionKind};
use crate::maths::Extreme;
use crate::source::Span;
use crate::types::Type;

/// What a number is compared with once it is there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Compared {
    which: Extreme,
    /// The number before it, whose register has the best one so far.
    before: ExpressionId,
    /// The type of both.
    from: Type,
    /// The type that the better one needs.
    to: Type,
}

impl Compiler<'_> {
    /// Tells the parts of `min`, `max` and `clamp` what they are compared with.
    pub(super) fn compare_parts(&mut self, id: ExpressionId, kind: &ExpressionKind) {
        let result = self.type_of(id).unwrap_or(Type::Int);
        match *kind {
            ExpressionKind::Extreme(which, ref values) => {
                for (before, value) in values.iter().zip(values.iter().skip(1)) {
                    let compared = Compared {
                        which,
                        before: *before,
                        from: result,
                        to: result,
                    };
                    self.set_use(*value, Use::Compared(compared));
                }
            }
            ExpressionKind::Clamp {
                value,
                low,
                high,
                inner,
            } => {
                let lowest = Compared {
                    which: Extreme::Max,
                    before: value,
                    from: inner,
                    to: result,
                };
                self.set_use(low, Use::Compared(lowest));
                let highest = Compared {
                    which: Extreme::Min,
                    before: low,
                    from: result,
                    to: result,
                };
                self.set_use(high, Use::Compared(highest));
            }
            _ => {}
        }
    }

    /// Compares a number with the one before it. The better one takes the place of
    /// both.
    // QUIRK(variables-are-read-late): but only up to here, so in
    // `max(x, x++, x++)` the first `x` has changed once. Seen in UZDoom 5.0.4.
    pub(super) fn compared(
        &mut self,
        id: ExpressionId,
        value: Register,
        compared: Compared,
        span: Span,
    ) -> Compiled<Register> {
        let Compared {
            which, from, to, ..
        } = compared;
        let before = self.place(compared.before);
        // QUIRK(the-smaller-of-a-number-and-none): a constant stands first. Seen
        // in UZDoom 5.0.4.
        let (left, right) = if self.is_constant(id) {
            (value, before)
        } else {
            (before, value)
        };
        self.release(value);
        self.release(before);
        let best = self.take()?;
        let instruction = match from {
            Type::Double => Instruction::ExtremeDouble {
                to: best,
                left,
                right,
                which,
            },
            Type::Uint => Instruction::ExtremeUint {
                to: best,
                left,
                right,
                which,
            },
            _ => Instruction::ExtremeInt {
                to: best,
                left,
                right,
                which,
            },
        };
        self.add(instruction, span);
        self.convert(best, from, to, span)
    }

    fn is_constant(&self, id: ExpressionId) -> bool {
        let kind = self.body.expressions.get(id.0).map(|it| &it.kind);
        matches!(
            kind,
            Some(
                ExpressionKind::Truth(_)
                    | ExpressionKind::Integer(_)
                    | ExpressionKind::Unsigned(_)
                    | ExpressionKind::Double(_)
            )
        )
    }
}
