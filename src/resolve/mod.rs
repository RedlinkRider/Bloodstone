//! The second stage: what each name refers to.

mod body;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;

use crate::error::{Errors, quoted};
use crate::names::{NameId, Names};
use crate::parse::tree::{self, Name, Tree, TypeName};
use crate::types::{ClassId, FunctionId, Signature, Type};
use body::resolve_body;

/// All classes and functions, in the order of the packages and their text.
#[derive(Debug, Default)]
pub(crate) struct Resolved<'text> {
    pub(crate) index: Index,
    pub(crate) functions: Vec<Function<'text>>,
}

/// Finds classes and functions by name, also after loading.
#[derive(Debug, Default)]
pub(crate) struct Index {
    names: Names,
    classes: Vec<Class>,
    class_ids: BTreeMap<NameId, ClassId>,
}

#[derive(Debug)]
struct Class {
    name: Arc<str>,
    functions: BTreeMap<NameId, FunctionId>,
}

#[derive(Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) class: ClassId,
    pub(crate) signature: Signature,
    /// Missing if the host implements the function.
    pub(crate) body: Option<Body<'text>>,
}

/// The body of a function, with a meaning for each of its expressions.
#[derive(Debug)]
pub(crate) struct Body<'text> {
    pub(crate) tree: tree::Body<'text>,
    pub(crate) meanings: Vec<Meaning>,
}

/// What an expression refers to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Meaning {
    /// Nothing by name: it is a number, a sum or the result of a call.
    Value,
    /// A variable of the function. They are counted from 0 in the order of the
    /// text, the parameters first.
    Local(usize),
    /// The function that a call names. It is not a value.
    Function(FunctionId),
    /// The class before the name of a function. It is not a value.
    Class(ClassId),
    /// Nothing, which has been reported.
    Unknown,
}

/// Finds out what the names in all packages refer to.
pub(crate) fn resolve<'text>(trees: Vec<Tree<'text>>, errors: &mut Errors) -> Resolved<'text> {
    let mut resolved = Resolved::default();
    // Bodies wait until everything is declared, as they may refer to what
    // comes later.
    let mut bodies = Vec::new();
    for class in trees.into_iter().flat_map(|tree| tree.classes) {
        resolved.declare_class(class, &mut bodies, errors);
    }
    let mut names = std::mem::take(&mut resolved.index.names);
    let resolved_bodies: Vec<_> = bodies
        .into_iter()
        .map(|body| body.map(|body| resolve_body(body, &resolved.index, &mut names, errors)))
        .collect();
    resolved.index.names = names;
    for (function, body) in resolved.functions.iter_mut().zip(resolved_bodies) {
        function.body = body;
    }
    resolved
}

/// A body whose names are not resolved yet.
#[derive(Debug)]
struct Unresolved<'text> {
    class: ClassId,
    parameters: Vec<NameId>,
    tree: tree::Body<'text>,
}

impl<'text> Resolved<'text> {
    /// Adds a class and its functions, and one entry in `bodies` for each of
    /// them.
    fn declare_class(
        &mut self,
        class: tree::Class<'text>,
        bodies: &mut Vec<Option<Unresolved<'text>>>,
        errors: &mut Errors,
    ) {
        let id = ClassId(self.index.classes.len());
        let name = class.name;
        match self.index.class_ids.entry(self.index.names.add(name.text)) {
            Entry::Vacant(entry) => {
                entry.insert(id);
            }
            Entry::Occupied(_) => return already_exists("class", name, errors),
        }
        let mut functions = BTreeMap::new();
        for function in class.functions {
            let name = function.name;
            match functions.entry(self.index.names.add(name.text)) {
                Entry::Vacant(entry) => {
                    entry.insert(FunctionId::new(self.functions.len()));
                }
                Entry::Occupied(_) => {
                    already_exists("function", name, errors);
                    continue;
                }
            }
            if !function.is_static {
                errors.report(
                    name.span,
                    "a function without `static` is not supported yet",
                );
            }
            self.functions.push(Function {
                name,
                class: id,
                signature: signature(&function, errors),
                body: None,
            });
            // QUIRK: a native function may have a body, which is ignored. Seen
            // in the source of UZDoom b3a66d026a.
            let body = function.body.filter(|_| !function.is_native);
            if body.is_none() && !function.is_native {
                errors.report(name.span, "a function needs a body unless it is `native`");
            }
            let parameters = function.parameters.iter();
            let parameters = parameters
                .map(|it| self.index.names.add(it.name.text))
                .collect();
            bodies.push(body.map(|tree| Unresolved {
                class: id,
                parameters,
                tree,
            }));
        }
        self.index.classes.push(Class {
            name: name.text.into(),
            functions,
        });
    }
}

impl Index {
    /// The name of a class as its declaration spells it.
    pub(crate) fn class_name(&self, class: ClassId) -> Arc<str> {
        let class = self.classes.get(class.0);
        class.map(|it| it.name.clone()).unwrap_or_default()
    }

    pub(crate) fn find_class(&self, name: &str) -> Option<ClassId> {
        self.class(self.names.find(name)?)
    }

    fn class(&self, name: NameId) -> Option<ClassId> {
        self.class_ids.get(&name).copied()
    }

    pub(crate) fn find_function(&self, class: ClassId, name: &str) -> Option<FunctionId> {
        self.function(class, self.names.find(name)?)
    }

    fn function(&self, class: ClassId, name: NameId) -> Option<FunctionId> {
        self.classes.get(class.0)?.functions.get(&name).copied()
    }
}

fn already_exists(what: &str, name: Name<'_>, errors: &mut Errors) {
    let name_text = quoted(name.text);
    errors.report(name.span, format!("the {what} {name_text} already exists"));
}

impl TypeName {
    /// The type of a value, which `void` is not.
    pub(crate) const fn value(self) -> Option<Type> {
        match self {
            Self::Void => None,
            Self::Bool => Some(Type::Bool),
            Self::Int => Some(Type::Int),
            Self::Double => Some(Type::Double),
        }
    }
}

fn signature(function: &tree::Function<'_>, errors: &mut Errors) -> Signature {
    let mut parameters = Vec::new();
    let mut refuse = |type_name, span| {
        if type_name == TypeName::Double {
            errors.report(span, "the type `double` is not supported yet");
        }
    };
    refuse(function.result, function.name.span);
    for parameter in &function.parameters {
        refuse(parameter.type_name, parameter.name.span);
    }
    for parameter in &function.parameters {
        match parameter.type_name.value() {
            Some(value) => parameters.push(value),
            None => errors.report(parameter.name.span, "a parameter cannot be `void`"),
        }
    }
    Signature {
        parameters,
        result: function.result.value(),
    }
}

#[cfg(test)]
mod tests;
