//! The values of constants with a name and of parameters.

use super::Checker;
use super::constant::Constant;
use crate::error::{Errors, quoted};
use crate::parse::tree::{ExpressionKind, Root};
use crate::resolve::{self, ConstantId, Meaning, Resolved};
use crate::types::Type;

#[derive(Clone, Copy, PartialEq)]
enum Progress {
    New,
    /// It waits for the constants that it is made of.
    Waiting,
    Done,
}

/// Finds the values of all constants. One is missing after an error.
///
/// A constant may be made of others that come later. Those that wait stand in a
/// list and not on the stack of the host, so that a script can have a long row
/// of them.
pub(super) fn constants(program: &Resolved<'_>, errors: &mut Errors) -> Vec<Option<Constant>> {
    let count = program.constants.len();
    let mut values = vec![None; count];
    let mut progress = vec![Progress::New; count];
    let mut waiting = Vec::new();
    for start in (0..count).map(ConstantId) {
        waiting.push(start);
        while let Some(&id) = waiting.last() {
            let (Some(constant), Some(state)) =
                (program.constants.get(id.0), progress.get_mut(id.0))
            else {
                waiting.pop();
                continue;
            };
            let body = program.values.get(constant.package);
            match *state {
                Progress::New => {
                    *state = Progress::Waiting;
                    for needed in body.into_iter().flat_map(|it| named_in(it, constant)) {
                        match progress.get(needed.0) {
                            Some(Progress::New) => waiting.push(needed),
                            // A constant never names itself.
                            Some(Progress::Waiting) => {
                                let name = quoted(constant.name.text);
                                let message = format!("the value of {name} depends on itself");
                                errors.report(constant.name.span, message);
                            }
                            _ => {}
                        }
                    }
                }
                Progress::Waiting => {
                    *state = Progress::Done;
                    waiting.pop();
                    let value = body.and_then(|body| {
                        Checker::new(program, &values, body, errors).named(constant)
                    });
                    if let Some(place) = values.get_mut(id.0) {
                        *place = value;
                    }
                }
                Progress::Done => {
                    waiting.pop();
                }
            }
        }
    }
    values
}

/// The constants that the value of a constant names.
fn named_in(
    body: &resolve::Body<'_>,
    constant: &resolve::Constant<'_>,
) -> impl Iterator<Item = ConstantId> {
    let meanings = constant.value.parts().map(|it| body.meanings.get(it.0));
    meanings.filter_map(|it| match it {
        Some(&Meaning::Constant(id)) => Some(id),
        _ => None,
    })
}

/// Finds the default values of the parameters of each function. One is missing
/// after an error.
// QUIRK(a-default-value-is-known-while-loading): seen in UZDoom 5.0.4.
pub(super) fn defaults(
    program: &Resolved<'_>,
    constants: &[Option<Constant>],
    errors: &mut Errors,
) -> Vec<Vec<Option<Constant>>> {
    let functions = program.functions.iter().map(|function| {
        let Some(body) = program.values.get(function.package) else {
            return Vec::new();
        };
        let values = function.defaults.iter().map(|value| {
            let mut checker = Checker::new(program, constants, body, errors);
            checker.known(*value).map(|(value, _)| value)
        });
        values.collect()
    });
    functions.collect()
}

impl Checker<'_, '_> {
    /// The value and type of an expression that has to be a constant.
    pub(super) fn known(&mut self, root: Root) -> Option<(Constant, Option<Type>)> {
        let checked = self.root(root)?;
        let value = self.constant(checked.id);
        if value.is_none() {
            let message = "this is not known while loading, so it cannot be a constant";
            self.errors.report(self.span(root.id), message);
        }
        Some((value?, self.type_of(checked.id)))
    }

    fn named(mut self, constant: &resolve::Constant<'_>) -> Option<Constant> {
        let (value, result) = self.known(constant.value)?;
        let expression = self.body.tree.expressions.get(constant.value.id.0);
        let is_sum = expression.is_some_and(|it| matches!(it.kind, ExpressionKind::Binary(..)));
        // QUIRK(a-constant-cannot-be-a-bool): but `1 < 2` is accepted, as 1. Seen
        // in UZDoom 5.0.4.
        if result == Some(Type::Bool) && !is_sum {
            let message = "a constant cannot be a `bool`; use 0 or 1";
            self.errors.report(self.span(constant.value.id), message);
            return None;
        }
        if constant.is_enumerator && matches!(value, Constant::Double(_)) {
            let message = "a name in an enumeration needs a whole number";
            self.errors.report(self.span(constant.value.id), message);
            return None;
        }
        Some(value)
    }
}
