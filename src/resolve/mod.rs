//! The second stage: what each name refers to.

mod body;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;

use crate::error::{Errors, quoted};
use crate::names::{NameId, Names};
use crate::parse::tree::{self, Name, Root, Tree, TypeName};
use crate::types::{ClassId, FunctionId, Signature, Type};
use body::{resolve_body, resolve_values};

/// All classes, functions and constants, in the order of the packages and their text.
#[derive(Debug, Default)]
pub(crate) struct Resolved<'text> {
    pub(crate) index: Index,
    pub(crate) functions: Vec<Function<'text>>,
    pub(crate) constants: Vec<Constant<'text>>,
    /// The values of the constants of each package.
    pub(crate) values: Vec<Body<'text>>,
}

#[derive(Debug)]
pub(crate) struct Constant<'text> {
    pub(crate) name: Name<'text>,
    /// The package, whose values contain `value`.
    pub(crate) package: usize,
    /// Missing for one outside of the classes.
    class: Option<ClassId>,
    pub(crate) value: Root,
}

/// The place of a constant among all constants of the program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ConstantId(pub(crate) usize);

/// Finds classes and functions by name, also after loading.
#[derive(Debug, Default)]
pub(crate) struct Index {
    names: Names,
    classes: Vec<Class>,
    class_ids: BTreeMap<NameId, ClassId>,
    /// Those outside of the classes, with their package. A package sees its own
    /// and those of earlier ones, of which the last counts.
    constants: BTreeMap<(NameId, usize), ConstantId>,
}

#[derive(Debug)]
struct Class {
    name: Arc<str>,
    functions: BTreeMap<NameId, FunctionId>,
    constants: BTreeMap<NameId, ConstantId>,
    package: usize,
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
    /// The type before a value in brackets that is converted to it.
    Cast(Type),
    Constant(ConstantId),
    /// The class before the name of a function or constant. It is not a value.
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
    let mut values = Vec::new();
    for (package, tree) in trees.into_iter().enumerate() {
        for class in tree.classes {
            resolved.declare_class(class, package, &mut bodies, errors);
        }
        for constant in tree.constants {
            resolved.declare_constant(constant, package, errors);
        }
        values.push(tree.values);
    }
    let mut names = std::mem::take(&mut resolved.index.names);
    resolved.values = resolve_values(values, &resolved, &mut names, errors);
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
    package: usize,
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
        package: usize,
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
            // QUIRK(a-native-function-may-have-a-body): it is ignored. Seen in
            // the source of UZDoom b3a66d026a.
            let body = function.body.filter(|_| !function.is_native);
            if body.is_none() && !function.is_native {
                errors.report(name.span, "a function needs a body unless it is `native`");
            }
            let parameters = function.parameters.iter();
            let parameters = parameters
                .map(|it| self.index.names.add(it.name.text))
                .collect();
            bodies.push(body.map(|tree| Unresolved {
                package,
                class: id,
                parameters,
                tree,
            }));
        }
        let mut constants = BTreeMap::new();
        for constant in class.constants {
            let name = self.index.names.add(constant.name.text);
            let place = constants.entry(name);
            match place {
                Entry::Vacant(entry) if !functions.contains_key(&name) => {
                    entry.insert(ConstantId(self.constants.len()));
                }
                _ => {
                    already_exists("name", constant.name, errors);
                    continue;
                }
            }
            self.constants.push(Constant {
                name: constant.name,
                package,
                class: Some(id),
                value: constant.value,
            });
        }
        self.index.classes.push(Class {
            name: name.text.into(),
            functions,
            constants,
            package,
        });
    }

    /// Adds a constant that stands outside of the classes.
    fn declare_constant(
        &mut self,
        constant: tree::Constant<'text>,
        package: usize,
        errors: &mut Errors,
    ) {
        let name = self.index.names.add(constant.name.text);
        let class = self.index.class(name);
        let class = class.and_then(|it| self.index.classes.get(it.0));
        let is_class = class.is_some_and(|it| it.package == package);
        match self.index.constants.entry((name, package)) {
            Entry::Vacant(entry) if !is_class => {
                entry.insert(ConstantId(self.constants.len()));
            }
            _ => return already_exists("name", constant.name, errors),
        }
        self.constants.push(Constant {
            name: constant.name,
            package,
            class: None,
            value: constant.value,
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

    /// A constant of a class.
    fn class_constant(&self, class: ClassId, name: NameId) -> Option<ConstantId> {
        self.classes.get(class.0)?.constants.get(&name).copied()
    }

    /// A constant outside of the classes that a package can use, but not the
    /// one that is `defined` there.
    fn global_constant(
        &self,
        package: usize,
        name: NameId,
        defined: Option<ConstantId>,
    ) -> Option<ConstantId> {
        let visible = self.constants.range((name, 0)..=(name, package));
        let mut visible = visible.rev().map(|(_, constant)| *constant);
        visible.find(|it| Some(*it) != defined)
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
