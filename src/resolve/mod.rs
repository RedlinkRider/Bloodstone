//! The second stage: what each name refers to.

mod access;
mod array;
mod body;
mod class;
mod mixin;
mod overriding;
mod structure;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use crate::bytecode::MAX_REGISTERS;
use crate::error::{Errors, quoted};
use crate::maths::BuiltIn;
use crate::names::{NameId, Names};
use crate::parse::tree::{self, Modifier, Name, Root, Sizes, Tree, TypeName};
use crate::quaternion::QuatFunction;
use crate::text::TextFunction;
use crate::types::{ClassId, Field, FunctionId, Parameter, Signature, Type};
use access::Access;
pub(crate) use array::ArrayTypes;
use body::{resolve_body, resolve_values};
use class::Class;
pub(crate) use class::{Member, ROOT};
use mixin::Mixins;
use overriding::Kind;
use structure::Declared;

/// All classes, functions and constants, in the order of the packages and their text.
#[derive(Debug, Default)]
pub(crate) struct Resolved<'text> {
    pub(crate) index: Index,
    pub(crate) functions: Vec<Function<'text>>,
    pub(crate) constants: Vec<Constant<'text>>,
    /// The values of the constants and parameters of each package, and behind
    /// them those of each use of a mixin.
    pub(crate) values: Vec<Body<'text>>,
}

#[derive(Debug)]
pub(crate) struct Constant<'text> {
    pub(crate) name: Name<'text>,
    /// Which values of the program contain `value`.
    pub(crate) values: usize,
    /// Missing for one outside of the classes.
    pub(crate) class: Option<ClassId>,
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
    /// The names of the mixins with their package.
    mixins: BTreeSet<(NameId, usize)>,
    /// The structs outside of the classes, seen like the constants.
    structs: BTreeMap<(NameId, usize), ClassId>,
    pub(crate) arrays: ArrayTypes,
}

/// Where a part of a class belongs.
#[derive(Clone, Copy, Debug)]
struct Home {
    class: ClassId,
    package: usize,
    /// Which values of the program are those of its constants and parameters.
    values: usize,
}

#[derive(Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) class: ClassId,
    /// Which values of the program contain its default values.
    pub(crate) values: usize,
    /// Starts with the object if it is a method.
    pub(crate) signature: Signature,
    /// Those in the brackets, without the object.
    pub(crate) parameters: Vec<Name<'text>>,
    /// The values of the last parameters, which a call may leave out.
    pub(crate) defaults: Vec<Root>,
    /// Missing if the host implements the function.
    pub(crate) body: Option<Body<'text>>,
    /// Whether it belongs to an object, as it is not `static`.
    pub(crate) is_method: bool,
    /// Missing if every class can use it.
    pub(crate) access: Option<Access>,
    kind: Kind,
    /// The place in the tables of the classes, if it is virtual.
    pub(crate) slot: Option<u16>,
    /// The function whose default values it has, if they are not its own.
    pub(crate) defaults_from: Option<FunctionId>,
}

impl Function<'_> {
    /// Whether it has no body, so that a class below has to override it.
    pub(crate) fn is_abstract(&self) -> bool {
        self.kind == Kind::Abstract
    }

    /// The types of the parameters in the brackets.
    pub(crate) fn parameter_types(&self) -> &[Parameter] {
        let first = usize::from(self.is_method);
        self.signature.parameters.get(first..).unwrap_or_default()
    }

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
    /// A function of the language itself. It is not a value.
    BuiltIn(BuiltIn),
    /// A function that belongs to the type `Quat`. It is not a value.
    QuatFunction(QuatFunction),
    /// One that belongs to the type `String`. It is not a value.
    TextFunction(TextFunction),
    /// The type before a value in brackets that is converted to it, or `Quat` or
    /// `String` before the name of a function.
    Cast(Type),
    Constant(ConstantId),
    /// The class before the name of a function or constant. It is not a value.
    Class(ClassId),
    /// A name behind an object, whose type tells what it means.
    Member,
    /// The same if it is called.
    Method,
    /// A field of the object that the function belongs to.
    Field(Field),
    /// A call of `new`, which creates an object of the class.
    New(ClassId),
    /// The class in `object is class`. No object is one without it.
    Is(Option<ClassId>),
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
    // The types of members need all classes, and those of functions also the
    // enumerations.
    let mut declared = Vec::new();
    let mut parts = Vec::new();
    let mut globals = Vec::new();
    let mut mixins = Mixins::default();
    let packages = trees.len();
    let mut taken = Vec::new();
    for (package, tree) in trees.into_iter().enumerate() {
        for name in &tree.enumerations {
            let id = resolved.index.names.add(name.text);
            if !resolved.index.enumerations.insert((id, package)) {
                already_exists("name", *name, errors);
            }
        }
        mixins.start_package(tree.mixins, package, &mut resolved.index, errors);
        let mut classes = Vec::new();
        for class in tree.classes {
            if class.is_struct {
                let id = resolved.index.declare_struct(&class, package, None, errors);
                classes.push((id, class));
            } else if let Some(id) = resolved.index.declare_class(&class, package, errors) {
                declared.push((id, class.name, class.parent));
                classes.push((id, class));
            }
        }
        for part in tree.extensions {
            if let Some(id) = resolved.index.extended_class(&part, package) {
                classes.push((id, part));
            }
        }
        for (class, part) in classes {
            let home = Home {
                class,
                package,
                values: package,
            };
            for &name in &part.mixins {
                // Those of all packages come first.
                let first = packages;
                let index = &resolved.index;
                parts.extend(mixins.take(name, home, first, &mut taken, index, errors));
            }
            parts.push((home, part));
        }
        globals.push(tree.constants);
        values.push((package, tree.values));
    }
    values.append(&mut taken);
    for part in 0..parts.len() {
        let Some((home, class)) = parts.get_mut(part) else {
            break;
        };
        let home = *home;
        for inner in std::mem::take(&mut class.structs) {
            let outer = Some(home.class);
            let index = &mut resolved.index;
            let class = index.declare_struct(&inner, home.package, outer, errors);
            parts.push((Home { class, ..home }, inner));
        }
    }
    resolved.index.link_parents(&declared, errors);
    for (home, part) in &parts {
        for name in &part.enumerations {
            let member = Member::Enumeration;
            resolved.index.add_member(home.class, *name, member, errors);
        }
    }
    let class_names: Vec<_> = declared.iter().map(|it| (it.0, it.1)).collect();
    let mut fields = Vec::new();
    for (home, part) in parts {
        fields.push(resolved.declare_members(home, part, &mut bodies, errors));
    }
    let own_fields = fields.iter().flat_map(|part| {
        let names = part.fields.iter().map(|it| it.0.name);
        names.map(|it| (part.home.class, it))
    });
    let own_fields: Vec<_> = own_fields.collect();
    resolved.index.lay_out(&fields, errors);
    for (package, constants) in globals.into_iter().enumerate() {
        for constant in constants {
            resolved.declare_constant(constant, package, errors);
        }
    }
    for (class, name) in own_fields {
        resolved.index.check_field(class, name, errors);
    }
    let index = &resolved.index;
    index.check_field_counts(class_names.iter(), errors);
    let mut names = std::mem::take(&mut resolved.index.names);
    let mut arrays = std::mem::take(&mut resolved.index.arrays);
    resolved.values = resolve_values(values, &resolved, &mut names, &mut arrays, errors);
    let resolved_bodies: Vec<_> = bodies
        .into_iter()
        .map(|body| {
            let body = body?;
            let index = &resolved.index;
            Some(resolve_body(body, index, &mut names, &mut arrays, errors))
        })
        .collect();
    (resolved.index.names, resolved.index.arrays) = (names, arrays);
    for (function, body) in resolved.functions.iter_mut().zip(resolved_bodies) {
        function.body = body;
    }
    resolved.fill_tables(&class_names, errors);
    resolved
}

const NO_FIXED_SIZE: &str = "arrays with a fixed size are not supported yet";

fn unsupported(modifier: Modifier) -> String {
    format!("`{}` is not supported yet", modifier.word())
}

/// Reports what can be read but not understood yet.
fn refuse_unsupported(class: &tree::Class<'_>, errors: &mut Errors) {
    for &(modifier, span) in class.fields.iter().flat_map(|it| &it.modifiers.0) {
        match modifier {
            Modifier::Private | Modifier::Protected => {}
            Modifier::Native => errors.report(span, unsupported(modifier)),
            _ => {
                let word = modifier.word();
                let message = format!("a variable of a class cannot be `{word}`");
                errors.report(span, message);
            }
        }
    }
    for function in &class.functions {
        for &(modifier, span) in &function.modifiers.0 {
            if modifier == Modifier::Const {
                errors.report(span, unsupported(modifier));
            }
        }
    }
}

/// A body whose names are not resolved yet.
#[derive(Debug)]
struct Unresolved<'text> {
    package: usize,
    class: ClassId,
    /// Starts with `self` if it is a method.
    parameters: Vec<NameId>,
    is_method: bool,
    tree: tree::Body<'text>,
}

impl<'text> Resolved<'text> {
    /// Adds the members of a class but its fields, which it returns, and one entry
    /// in `bodies` for each of its functions.
    fn declare_members(
        &mut self,
        home: Home,
        class: tree::Class<'text>,
        bodies: &mut Vec<Option<Unresolved<'text>>>,
        errors: &mut Errors,
    ) -> Declared<'text> {
        refuse_unsupported(&class, errors);
        // Away from the index, which the types are looked up in meanwhile.
        let mut arrays = std::mem::take(&mut self.index.arrays);
        let Home {
            class: id,
            package,
            values,
        } = home;
        for function in class.functions {
            let name = function.name;
            let member = Member::Function(FunctionId::new(self.functions.len()));
            if !self.index.add_member(id, name, member, errors) {
                continue;
            }
            let is_struct = self.index.is_struct(id);
            let is_abstract = self.index.is_abstract(id);
            let kind = Kind::of(&function, is_abstract, is_struct, errors);
            let is_method = !function.modifiers.has(Modifier::Static);
            if is_method && is_struct && function.modifiers.has(Modifier::Native) {
                let message = "a `native` function of a struct has to be `static`; \
                               others are not supported yet";
                errors.report(name.span, message);
            }
            let mut signature = self
                .index
                .signature(&function, id, package, &mut arrays, errors);
            if is_method {
                let own = if is_struct {
                    Type::Struct(id)
                } else {
                    Type::Object(id)
                };
                signature.parameters.insert(0, Parameter::of(own));
            }
            self.functions.push(Function {
                name,
                class: id,
                values,
                defaults: defaults(&function, errors),
                signature,
                parameters: function.parameters.iter().map(|it| it.name).collect(),
                body: None,
                is_method,
                access: Access::of(&function.modifiers),
                kind,
                slot: None,
                defaults_from: None,
            });
            // QUIRK(a-native-function-may-have-a-body): it is ignored. Seen in
            // the source of UZDoom b3a66d026a.
            let is_native = function.modifiers.has(Modifier::Native);
            let body = function.body.filter(|_| !is_native);
            if body.is_none() && !is_native && kind != Kind::Abstract {
                let message = "a function needs a body unless it is `native` or `abstract`";
                errors.report(name.span, message);
            }
            let own = is_method.then_some("self").into_iter();
            let parameters = own.chain(function.parameters.iter().map(|it| it.name.text));
            let parameters = parameters.map(|it| self.index.names.add(it)).collect();
            bodies.push(body.map(|tree| Unresolved {
                package,
                class: id,
                parameters,
                is_method,
                tree,
            }));
        }
        for constant in class.constants {
            let member = Member::Constant(ConstantId(self.constants.len()));
            if self.index.add_member(id, constant.name, member, errors) {
                self.constants.push(Constant {
                    name: constant.name,
                    values,
                    class: Some(id),
                    value: constant.value,
                    is_enumerator: constant.is_enumerator,
                });
            }
        }
        let index = &self.index;
        let fields = class.fields.into_iter().map(|field| {
            if !matches!(field.sizes, Sizes::One) {
                errors.report(field.name.span, NO_FIXED_SIZE);
            }
            let (name, class) = (field.type_name, Some(id));
            let names = &index.names;
            let result = index.type_named(name, names, &mut arrays, class, package, errors);
            if matches!(result, Some(Type::Array(_))) {
                errors.report(field.name.span, "an array cannot be a field yet");
            }
            (field, result)
        });
        let fields = fields.collect();
        self.index.arrays = arrays;
        Declared { home, fields }
    }

    /// Adds a constant that stands outside of the classes.
    fn declare_constant(
        &mut self,
        constant: tree::Constant<'text>,
        package: usize,
        errors: &mut Errors,
    ) {
        let name = self.index.names.add(constant.name.text);
        let is_taken = self.index.is_taken(name, package);
        match self.index.constants.entry((name, package)) {
            Entry::Vacant(entry) if !is_taken => {
                entry.insert(ConstantId(self.constants.len()));
            }
            _ => return already_exists("name", constant.name, errors),
        }
        self.constants.push(Constant {
            name: constant.name,
            values: package,
            class: None,
            value: constant.value,
            is_enumerator: constant.is_enumerator,
        });
    }
}

impl Index {
    /// The numbers of all classes in their order.
    pub(crate) fn classes(&self) -> impl Iterator<Item = ClassId> {
        (0..self.classes.len()).map(ClassId::new)
    }

    /// The name of a class as its declaration spells it.
    pub(crate) fn class_name(&self, class: ClassId) -> Arc<str> {
        let class = self.classes.get(class.index());
        class.map(|it| it.name.clone()).unwrap_or_default()
    }

    /// What it is, in a word for a message.
    fn kind_of(&self, id: ClassId) -> &'static str {
        if self.is_struct(id) {
            "struct"
        } else {
            "class"
        }
    }

    pub(crate) fn find_class(&self, name: &str) -> Option<ClassId> {
        self.class(self.names.find(name)?)
    }

    fn class(&self, name: NameId) -> Option<ClassId> {
        self.class_ids.get(&name).copied()
    }

    /// A function of a class or of its parents.
    pub(crate) fn find_function(&self, class: ClassId, name: &str) -> Option<FunctionId> {
        match self.member_named(class, name)? {
            Member::Function(function) => Some(function),
            _ => None,
        }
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
    /// Whether a name means an enumeration in a class, or outside of all.
    fn is_type(&self, class: Option<ClassId>, package: usize, name: NameId) -> bool {
        let mut visible = self.enumerations.range((name, 0)..=(name, package));
        let member = class.and_then(|it| self.member(it, name));
        member == Some(Member::Enumeration) || visible.next().is_some()
    }

    /// The type that a name means in a class. `void` has none, and neither has
    /// an unknown one, which is reported.
    fn type_named(
        &self,
        type_name: TypeName<'_>,
        names: &Names,
        arrays: &mut ArrayTypes,
        class: Option<ClassId>,
        package: usize,
        errors: &mut Errors,
    ) -> Option<Type> {
        let name = match type_name {
            TypeName::Named(name) => name,
            TypeName::Array(element) => {
                return self.array_named(element, names, arrays, class, package, errors);
            }
            _ => return type_name.value(),
        };
        let id = names.find(name.text);
        if id.is_some_and(|it| self.is_type(class, package, it)) {
            // QUIRK(an-enumeration-is-an-int): even `enum E : uint`. Seen in
            // UZDoom 5.0.4.
            return Some(Type::Int);
        }
        let found = id.and_then(|it| self.struct_named(class, package, it));
        if let Some(found) = found {
            return Some(Type::Struct(found));
        }
        let class = id.and_then(|it| self.class(it));
        if class.is_none() {
            let message = format!("unknown type {}", quoted(name.text));
            errors.report(name.span, message);
        }
        class.map(Type::Object)
    }

    fn signature(
        &self,
        function: &tree::Function<'_>,
        class: ClassId,
        package: usize,
        arrays: &mut ArrayTypes,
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
            let (name, class) = (parameter.type_name, Some(class));
            let found = self.type_named(name, &self.names, arrays, class, package, errors);
            if matches!(found, Some(Type::Array(_))) {
                let message = "an array cannot be a parameter yet";
                errors.report(parameter.name.span, message);
            }
            let is_native = function.modifiers.has(Modifier::Native);
            if is_native && matches!(found, Some(Type::Struct(_))) {
                let message = "a `native` function cannot take a struct yet";
                errors.report(parameter.name.span, message);
            }
            if parameter.is_out && parameter.default.is_some() {
                let message = "an `out` parameter cannot have a default value";
                errors.report(parameter.name.span, message);
            }
            let is_out = parameter.is_out;
            parameters.extend(found.map(|needed| Parameter { needed, is_out }));
        }
        let is_void = |it: &TypeName<'_>| matches!(it, TypeName::Void);
        if function.results.len() > 1 && function.results.iter().any(is_void) {
            let message = "`void` cannot be one of several results";
            errors.report(function.name.span, message);
        }
        let (names, in_class) = (&self.names, Some(class));
        let results = function.results.iter();
        let results = results
            .filter_map(|it| self.type_named(*it, names, arrays, in_class, package, errors))
            .collect();
        let results: Vec<_> = results;
        if results.iter().any(|it| matches!(it, Type::Array(_))) {
            let message = "a function cannot give an array, but it can fill one that it gets";
            errors.report(function.name.span, message);
        }
        if function.modifiers.has(Modifier::Native)
            && results.iter().any(|it| matches!(it, Type::Struct(_)))
        {
            let message = "a `native` function cannot give a struct yet";
            errors.report(function.name.span, message);
        }
        check_further(function, &parameters, errors);
        Signature {
            parameters,
            results,
            has_format: function.further.is_some(),
        }
    }
}

/// Checks `vararg` and the `...` behind the parameters.
fn check_further(function: &tree::Function<'_>, parameters: &[Parameter], errors: &mut Errors) {
    let modifiers = &function.modifiers;
    let variable = modifiers.0.iter().find(|it| it.0 == Modifier::VarArg);
    if let Some((_, span)) = variable
        && !modifiers.has(Modifier::Native)
    {
        errors.report(*span, "a `vararg` function has to be `native`");
    }
    let Some(further) = function.further else {
        return;
    };
    let last = parameters
        .last()
        .is_some_and(|it| *it == Parameter::of(Type::String));
    if variable.is_none() {
        errors.report(further, "a function with `...` has to be `native vararg`");
    } else if !last && parameters.len() == function.parameters.len() {
        let message = "further values are supported only for a format yet, \
                       so there has to be a `string` before `...`";
        errors.report(further, message);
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
            Self::Void | Self::Array(_) | Self::Named(_) => None,
            Self::Bool => Some(Type::Bool),
            Self::Int => Some(Type::Int),
            Self::Uint => Some(Type::Uint),
            Self::Vector2 => Some(Type::Vector2),
            Self::Vector3 => Some(Type::Vector3),
            Self::Vector4 => Some(Type::Vector4),
            Self::Quat => Some(Type::Quat),
            Self::String => Some(Type::String),
            Self::Name => Some(Type::Name),
            // QUIRK(float-is-double): seen in UZDoom 5.0.4.
            Self::Double | Self::Float => Some(Type::Double),
        }
    }
}

#[cfg(test)]
mod tests;
