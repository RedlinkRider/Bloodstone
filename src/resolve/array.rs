//! The types of arrays.

use std::collections::BTreeMap;

use super::Index;
use crate::error::Errors;
use crate::names::Names;
use crate::parse::tree::{Name, TypeName};
use crate::types::{ArrayLayout, ClassId, LayoutId, References, Type};

/// What the elements of an array are.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct Element {
    pub(crate) result: Type,
    /// Whether each is a `float`, which holds a `double` with 32 bits.
    pub(crate) is_float: bool,
}

/// All types of arrays in a program, each at the place that its [`LayoutId`] names.
#[derive(Debug, Default)]
pub(crate) struct ArrayTypes {
    elements: Vec<Element>,
    /// The same the other way round, for those that grow.
    growing: BTreeMap<Element, LayoutId>,
}

impl ArrayTypes {
    /// The type of an array that grows. Missing if there are too many types.
    pub(super) fn growing(&mut self, element: Element) -> Option<LayoutId> {
        if let Some(known) = self.growing.get(&element) {
            return Some(*known);
        }
        let id = LayoutId(u16::try_from(self.elements.len()).ok()?);
        self.elements.push(element);
        self.growing.insert(element, id);
        Some(id)
    }

    pub(crate) fn element(&self, id: LayoutId) -> Option<Element> {
        self.elements.get(id.index()).copied()
    }

    pub(crate) fn layouts(&self) -> Vec<ArrayLayout> {
        let layout = |element: &Element| ArrayLayout {
            width: element.result.width(),
            size: None,
            references: References::of(Some(element.result)),
        };
        self.elements.iter().map(layout).collect()
    }
}

impl Index {
    /// The type of `Array<element>`.
    pub(super) fn array_named(
        &self,
        element: Name<'_>,
        names: &Names,
        arrays: &mut ArrayTypes,
        class: Option<ClassId>,
        package: usize,
        errors: &mut Errors,
    ) -> Option<Type> {
        let type_name = TypeName::find(element.text).unwrap_or(TypeName::Named(element));
        let result = match type_name {
            TypeName::Void => None,
            _ => Some(self.type_named(type_name, names, arrays, class, package, errors)?),
        };
        let fits = |it: &Type| !it.is_vector() && !matches!(it, Type::Struct(_));
        let Some(result) = result.filter(fits) else {
            let message = "an `Array` can hold only numbers, text, names and objects";
            errors.report(element.span, message);
            return None;
        };
        let is_float = matches!(type_name, TypeName::Float);
        let id = arrays.growing(Element { result, is_float });
        if id.is_none() {
            let message = "the scripts have too many different types of arrays";
            errors.report(element.span, message);
        }
        id.map(Type::Array)
    }

    /// The arrays in a struct and in those within it, with their places.
    pub(crate) fn arrays_within(&self, id: ClassId) -> Vec<(u16, LayoutId)> {
        let mut found = Vec::new();
        let mut waiting = vec![(0_u16, id)];
        while let Some((first, id)) = waiting.pop() {
            for field in self.fields_of(id) {
                // Structs with too many fields have been reported.
                let place = first.saturating_add(field.index);
                match field.result {
                    Some(Type::Array(layout)) => found.push((place, layout)),
                    // Without this, a few empty structs could take for ever.
                    Some(Type::Struct(inner)) if self.has_arrays(inner) => {
                        waiting.push((place, inner));
                    }
                    _ => {}
                }
            }
        }
        found
    }
}
