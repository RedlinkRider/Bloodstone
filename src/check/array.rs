//! Arrays: their elements and functions.

use super::tree::{ExpressionId, ExpressionKind};
use super::{Checker, Found};
use crate::array::{ArrayFunction, ArrayParameter};
use crate::parse::tree::{self as parsed, Argument};
use crate::source::Span;
use crate::types::{Field, LayoutId, Type};

pub(super) const NO_WHOLE_ARRAY: &str = "a whole array cannot be set yet, only its elements";

impl Checker<'_, '_> {
    /// Checks `array[index]`, which is the only field of the element.
    pub(super) fn element(
        &mut self,
        array: parsed::ExpressionId,
        index: parsed::ExpressionId,
        span: Span,
    ) -> Found {
        let (array, index) = (self.owner(array), self.value(index));
        let (Some(array), Some(index)) = (array, index) else {
            return Found::Neither;
        };
        let Some(found) = self.type_of(array) else {
            return Found::Neither;
        };
        let Type::Array(id) = found else {
            let message = format!("{} has no elements", self.described(found));
            self.errors.report(span, message);
            return Found::Neither;
        };
        if !self.type_of(index).is_some_and(Type::is_number) {
            let span = self.checked.expressions.get(index.0).map(|it| it.span);
            let message = "the index of an element has to be a number";
            self.errors.report(span.unwrap_or_default(), message);
            return Found::Neither;
        }
        self.convert(index, Type::Int);
        let Some(element) = self.program.index.arrays.element(id) else {
            return Found::Neither;
        };
        let field = Field {
            is_float: element.is_float,
            ..Field::whole(element.result)
        };
        match self.add(ExpressionKind::Element(array, index), None, span) {
            Found::Nothing(element) => self.field(Some(element), field, span),
            _ => Found::Neither,
        }
    }

    /// Checks a call such as `array.Push(3)`.
    pub(super) fn array_function(
        &mut self,
        function: ArrayFunction,
        array: ExpressionId,
        arguments: &[Argument<'_>],
        span: Span,
    ) -> Found {
        let parameters = function.parameters();
        let count = parameters.len();
        let values = self.plain_arguments(function.name(), count..=count, arguments, span);
        let element = match self.type_of(array) {
            Some(Type::Array(id)) => self.program.index.arrays.element(id),
            _ => None,
        };
        let (Some(mut values), Some(element)) = (values, element) else {
            return Found::Neither;
        };
        for (value, parameter) in values.iter_mut().zip(parameters) {
            match parameter {
                ArrayParameter::Element => {
                    self.convert(*value, element.result);
                    if element.is_float {
                        *value = self.rounded(*value);
                    }
                }
            }
        }
        values.insert(0, array);
        let kind = ExpressionKind::ArrayFunction(function, values);
        self.add(kind, function.has_result().then_some(Type::Int), span)
    }

    /// Gives a number the precision of a `float`.
    fn rounded(&mut self, value: ExpressionId) -> ExpressionId {
        let span = self.checked.expressions.get(value.0).map(|it| it.span);
        let kind = ExpressionKind::Rounded(value);
        match self.add(kind, Some(Type::Double), span.unwrap_or_default()) {
            Found::Value(rounded) => rounded,
            _ => value,
        }
    }

    /// Notes the arrays that the variable of a function has: itself, or those of a struct.
    pub(super) fn add_arrays(
        &mut self,
        local: usize,
        arrays: impl IntoIterator<Item = (u16, LayoutId)>,
    ) {
        let arrays = arrays
            .into_iter()
            .map(|(field, layout)| (local, field, layout));
        self.checked.arrays.extend(arrays);
    }
}
