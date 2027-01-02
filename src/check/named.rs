//! The values of constants with a name and of parameters.

use super::constant::Constant;
use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Shared};
use crate::error::{Errors, quoted};
use crate::parse::tree::Root;
use crate::resolve::{self, ConstantId, Meaning, Resolved};
use crate::types::{MAX_WIDTH, Type};

/// The default value of a parameter.
#[derive(Clone, Copy)]
pub(super) enum DefaultValue {
    Single(Constant),
    /// As many numbers as the vector of this type has, and then zeros.
    Vector(Type, [f64; MAX_WIDTH]),
}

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
pub(super) fn constants(
    program: &Resolved<'_>,
    shared: &mut Shared,
    errors: &mut Errors,
) -> Vec<Option<Constant>> {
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
            let body = program.values.get(constant.values);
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
                        Checker::new(program, &values, body, shared, errors).named(constant)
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
    shared: &mut Shared,
    errors: &mut Errors,
) -> Vec<Vec<Option<DefaultValue>>> {
    let functions = program.functions.iter().map(|function| {
        let body = program.values.get(function.values);
        let Some(body) = body.filter(|_| function.defaults_from.is_none()) else {
            return Vec::new();
        };
        let parameters = &function.signature.parameters;
        let first = parameters.len().saturating_sub(function.defaults.len());
        let needed = parameters.iter().skip(first).map(|it| it.needed);
        let values = function.defaults.iter().zip(needed).map(|(value, needed)| {
            let mut checker = Checker {
                class: Some(function.class),
                ..Checker::new(program, constants, body, shared, errors)
            };
            let (constant, found) = checker.default_value(*value, needed)?;
            if let Some(found) = found.filter(|it| !checker.fits(*it, needed)) {
                checker.mismatch(checker.span(value.id), found, needed);
                return None;
            }
            // QUIRK(a-default-value-is-known-while-loading): an `int` can have a
            // fraction there. Seen in UZDoom 5.0.4.
            let is_fraction = matches!(constant, DefaultValue::Single(Constant::Double(_)));
            if needed == Type::Uint && is_fraction {
                let message = "the default value of a `uint` has to be a whole number";
                checker.errors.report(checker.span(value.id), message);
            }
            Some(match constant {
                DefaultValue::Single(it) => DefaultValue::Single(checker.renamed(it, needed)),
                DefaultValue::Vector(..) => constant,
            })
        });
        values.collect()
    });
    let mut defaults: Vec<_> = functions.collect();
    for (index, function) in program.functions.iter().enumerate() {
        let from = function.defaults_from;
        let values = from.and_then(|it| defaults.get(it.index()).cloned());
        if let (Some(values), Some(place)) = (values, defaults.get_mut(index)) {
            *place = values;
        }
    }
    defaults
}

impl Checker<'_, '_> {
    /// The value and type of an expression that has to be a constant.
    fn known(&mut self, root: Root) -> Option<(Constant, Option<Type>)> {
        let checked = self.root(root)?;
        let Some(value) = self.constant(checked.id) else {
            return self.not_known(root);
        };
        Some((value, self.type_of(checked.id)))
    }

    /// The value of a `case`, if the value of its `switch` can be equal to it.
    pub(super) fn case(&mut self, root: Root, has_names: bool) -> Option<i32> {
        let checked = self.root(root)?;
        let value = match self.constant(checked.id) {
            Some(Constant::Name(name)) => name.0.cast_signed(),
            Some(_) if !self.expect(checked.id, Type::Int) => return None,
            Some(_) => self.constant(checked.id)?.int(),
            None => return self.not_known(root),
        };
        // No name and the number 0 are equal, other names and numbers never.
        let fits = has_names == self.is_name(checked.id) || value == 0;
        fits.then_some(value)
    }

    /// The value and type of an expression that is the default of a parameter.
    // QUIRK(a-default-value-is-known-while-loading): `(1, 2)` can be one, but
    // `(1, 2) * 2` or `-(1, 2)` cannot. Seen in UZDoom 5.0.4.
    fn default_value(&mut self, root: Root, needed: Type) -> Option<(DefaultValue, Option<Type>)> {
        let checked = self.root(root)?;
        if needed.is_whole() {
            self.becomes_character(checked.id, needed);
        }
        let result = self.type_of(checked.id);
        let value = match result.filter(|it| it.is_vector()) {
            Some(vector) => {
                let numbers = self.known_numbers(checked.id);
                numbers.map(|it| DefaultValue::Vector(vector, it))
            }
            None => self.constant(checked.id).map(DefaultValue::Single),
        };
        match value {
            Some(value) => Some((value, result)),
            None => self.not_known(root),
        }
    }

    /// The numbers of a vector that is written out, also as a vector in a vector.
    fn known_numbers(&self, vector: ExpressionId) -> Option<[f64; MAX_WIDTH]> {
        let mut numbers = [0.0; MAX_WIDTH];
        let mut places = numbers.iter_mut();
        for part in self.checked.start(vector).0..=vector.0 {
            match self.checked.expressions.get(part)?.kind {
                ExpressionKind::Vector(_) => {}
                ExpressionKind::Double(number) => *places.next()? = number,
                _ => return None,
            }
        }
        Some(numbers)
    }

    fn not_known<T>(&mut self, root: Root) -> Option<T> {
        let message = "this is not known while loading, so it cannot be a constant";
        self.errors.report(self.span(root.id), message);
        None
    }

    fn named(mut self, constant: &resolve::Constant<'_>) -> Option<Constant> {
        let (value, result) = self.known(constant.value)?;
        // QUIRK(a-constant-cannot-be-a-bool): but `1 < 2` is an `int`. Seen in
        // UZDoom 5.0.4.
        if result == Some(Type::Bool) {
            let message = "a constant cannot be a `bool`; use 0 or 1";
            self.errors.report(self.span(constant.value.id), message);
            return None;
        }
        if matches!(value, Constant::Null | Constant::Name(_)) {
            let message = "a constant has to be a number or text";
            self.errors.report(self.span(constant.value.id), message);
            return None;
        }
        if constant.is_enumerator && !matches!(value, Constant::Int(_) | Constant::Uint(_)) {
            let message = "a name in an enumeration needs a whole number";
            self.errors.report(self.span(constant.value.id), message);
            return None;
        }
        // QUIRK(a-constant-is-an-int-or-a-double): seen in UZDoom 5.0.4.
        Some(match value {
            Constant::Uint(_) => Constant::Int(value.int()),
            _ => value,
        })
    }
}
