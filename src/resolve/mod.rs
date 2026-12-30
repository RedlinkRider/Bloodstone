//! The second stage: what each name refers to.

mod body;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::bytecode::MAX_REGISTERS;
use crate::error::{Errors, quoted};
use crate::names::{NameId, Names};
use crate::parse::tree::{self, Modifier, Name, Root, Tree, TypeName};
use crate::types::{ClassId, FunctionId, Signature, Type};
use body::{resolve_body, resolve_values};

/// All classes, functions and constants, in the order of the packages and their text.
#[derive(Debug, Default)]
pub(crate) struct Resolved<'text> {
    pub(crate) index: Index,
    pub(crate) functions: Vec<Function<'text>>,
    pub(crate) constants: Vec<Constant<'text>>,
    /// The values of the constants and parameters of each package.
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
    pub(crate) is_enumerator: bool,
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
    /// The same for enumerations.
    enumerations: BTreeSet<(NameId, usize)>,
}

#[derive(Debug)]
struct Class {
    name: Arc<str>,
    functions: BTreeMap<NameId, FunctionId>,
    constants: BTreeMap<NameId, ConstantId>,
    enumerations: BTreeSet<NameId>,
    package: usize,
}

#[derive(Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) class: ClassId,
    pub(crate) package: usize,
    pub(crate) signature: Signature,
    pub(crate) parameters: Vec<Name<'text>>,
    /// The values of the last parameters, which a call may leave out. They are
    /// among those of the package.
    pub(crate) defaults: Vec<Root>,
    /// Missing if the host implements the function.
    pub(crate) body: Option<Body<'text>>,
}

impl Function<'_> {
    /// How many parameters have no default value. They come first.
    pub(crate) fn required(&self) -> usize {
        self.parameters.len().saturating_sub(self.defaults.len())
    }
}

/// The body of a function, with a meaning for each of its expressions.
#[derive(Debug)]
pub(crate) struct Body<'text> {
    pub(crate) tree: tree::Body<'text>,
    pub(crate) meanings: Vec<Meaning>,
    /// The types of the variables that are no parameters. One is missing if it
    /// is that of the value.
    pub(crate) types: Vec<Option<Type>>,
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
        // Functions need the enumerations for their types.
        for name in &tree.enumerations {
            let id = resolved.index.names.add(name.text);
            if !resolved.index.enumerations.insert((id, package)) {
                already_exists("name", *name, errors);
            }
        }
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

/// Reports what can be read but not understood yet.
fn refuse_unsupported(class: &tree::Class<'_>, errors: &mut Errors) {
    if let Some(parent) = class.parent {
        errors.report(parent.span, "a parent class is not supported yet");
    }
    for field in &class.fields {
        let message = "a variable in a class is not supported yet";
        errors.report(field.name.span, message);
    }
    let mut modifiers = class.modifiers.0.clone();
    for function in &class.functions {
        modifiers.extend(&function.modifiers.0);
        if !function.modifiers.has(Modifier::Static) {
            let message = "a function without `static` is not supported yet";
            errors.report(function.name.span, message);
        }
    }
    for (modifier, span) in modifiers {
        if !matches!(modifier, Modifier::Static | Modifier::Native) {
            errors.report(span, format!("`{}` is not supported yet", modifier.word()));
        }
    }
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
        if self
            .index
            .enumerations
            .contains(&(self.index.names.add(name.text), package))
        {
            already_exists("name", name, errors);
        }
        refuse_unsupported(&class, errors);
        self.index.classes.push(Class {
            name: name.text.into(),
            functions: BTreeMap::new(),
            constants: BTreeMap::new(),
            enumerations: BTreeSet::new(),
            package,
        });
        for name in class.enumerations {
            let id = self.index.names.add(name.text);
            let class = self.index.classes.last_mut();
            if class.is_some_and(|it| !it.enumerations.insert(id)) {
                already_exists("name", name, errors);
            }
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
            let class = Some(id);
            let name_id = self.index.names.add(name.text);
            if self.index.is_enumeration(class, name_id) {
                already_exists("name", name, errors);
            }
            self.functions.push(Function {
                name,
                class: id,
                package,
                defaults: defaults(&function, errors),
                signature: self.index.signature(&function, id, package, errors),
                parameters: function.parameters.iter().map(|it| it.name).collect(),
                body: None,
            });
            // QUIRK(a-native-function-may-have-a-body): it is ignored. Seen in
            // the source of UZDoom b3a66d026a.
            let is_native = function.modifiers.has(Modifier::Native);
            let body = function.body.filter(|_| !is_native);
            if body.is_none() && !is_native {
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
                Entry::Vacant(entry)
                    if !functions.contains_key(&name)
                        && !self.index.is_enumeration(Some(id), name) =>
                {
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
                is_enumerator: constant.is_enumerator,
            });
        }
        if let Some(class) = self.index.classes.last_mut() {
            (class.functions, class.constants) = (functions, constants);
        }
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
            Entry::Vacant(entry)
                if !is_class && !self.index.enumerations.contains(&(name, package)) =>
            {
                entry.insert(ConstantId(self.constants.len()));
            }
            _ => return already_exists("name", constant.name, errors),
        }
        self.constants.push(Constant {
            name: constant.name,
            package,
            class: None,
            value: constant.value,
            is_enumerator: constant.is_enumerator,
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

impl Index {
    /// Whether a class has an enumeration of that name.
    fn is_enumeration(&self, class: Option<ClassId>, name: NameId) -> bool {
        let class = class.and_then(|it| self.classes.get(it.0));
        class.is_some_and(|it| it.enumerations.contains(&name))
    }

    /// Whether a name means an enumeration in a class, or outside of all.
    fn is_type(&self, class: Option<ClassId>, package: usize, name: NameId) -> bool {
        let mut visible = self.enumerations.range((name, 0)..=(name, package));
        self.is_enumeration(class, name) || visible.next().is_some()
    }

    /// The type that a name means in a class. `void` has none, and neither has
    /// an unknown one, which is reported.
    fn type_named(
        &self,
        type_name: TypeName<'_>,
        names: &Names,
        class: Option<ClassId>,
        package: usize,
        errors: &mut Errors,
    ) -> Option<Type> {
        let TypeName::Named(name) = type_name else {
            return type_name.value();
        };
        let id = names.find(name.text);
        if id.is_some_and(|it| self.is_type(class, package, it)) {
            // QUIRK(an-enumeration-is-an-int): even `enum E : uint`. Seen in
            // UZDoom 5.0.4.
            return Some(Type::Int);
        }
        let text = quoted(name.text);
        let message = if id.and_then(|it| self.class(it)).is_some() {
            format!("the class {text} is not supported as a type yet")
        } else {
            format!("unknown type {text}")
        };
        errors.report(name.span, message);
        None
    }

    fn signature(
        &self,
        function: &tree::Function<'_>,
        class: ClassId,
        package: usize,
        errors: &mut Errors,
    ) -> Signature {
        // Every call adds the default values it leaves out, so without a limit
        // a short script could fill the memory while loading.
        if let Some(parameter) = function.parameters.get(MAX_REGISTERS) {
            let message = format!("a function can have at most {MAX_REGISTERS} parameters");
            errors.report(parameter.name.span, message);
        }
        let mut parameters = Vec::new();
        for parameter in &function.parameters {
            if matches!(parameter.type_name, TypeName::Void) {
                errors.report(parameter.name.span, "a parameter cannot be `void`");
            }
            parameters.extend(self.type_named(
                parameter.type_name,
                &self.names,
                Some(class),
                package,
                errors,
            ));
        }
        let is_void = |it: &TypeName<'_>| matches!(it, TypeName::Void);
        if function.results.len() > 1 && function.results.iter().any(is_void) {
            let message = "`void` cannot be one of several results";
            errors.report(function.name.span, message);
        }
        let results = function.results.iter();
        let results = results
            .filter_map(|it| self.type_named(*it, &self.names, Some(class), package, errors))
            .collect();
        Signature {
            parameters,
            results,
        }
    }
}

/// The default values of a function.
fn defaults(function: &tree::Function<'_>, errors: &mut Errors) -> Vec<Root> {
    let is_optional = |it: &&tree::Parameter<'_>| it.default.is_some();
    let optional = function.parameters.iter().skip_while(|it| !is_optional(it));
    for parameter in optional.clone().filter(|it| !is_optional(it)) {
        let message = "a parameter after one with a default value needs one too";
        errors.report(parameter.name.span, message);
    }
    optional.filter_map(|it| it.default).collect()
}

fn already_exists(what: &str, name: Name<'_>, errors: &mut Errors) {
    let name_text = quoted(name.text);
    errors.report(name.span, format!("the {what} {name_text} already exists"));
}

impl TypeName<'_> {
    /// The type of a value if ZScript has it by itself. `void` has none.
    const fn value(self) -> Option<Type> {
        match self {
            Self::Void | Self::Named(_) => None,
            Self::Bool => Some(Type::Bool),
            Self::Int => Some(Type::Int),
            Self::Uint => Some(Type::Uint),
            Self::Double => Some(Type::Double),
        }
    }
}

#[cfg(test)]
mod tests;
