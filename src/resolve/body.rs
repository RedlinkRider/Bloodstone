//! Names within a function.

use std::borrow::Cow;
use std::collections::BTreeMap;

use super::class::Member;
use super::{
    ArrayTypes, Body, ConstantId, Index, Meaning, NO_FIXED_SIZE, Resolved, Unresolved,
    already_exists,
};
use crate::error::{Errors, quoted};
use crate::maths::BuiltIn;
use crate::names::{NameId, Names};
use crate::parse::tree::{
    self, Argument, Block, ExpressionId, ExpressionKind, Name, Root, Sizes, Statement, TypeName,
};
use crate::quaternion::QuatFunction;
use crate::source::Span;
use crate::text::TextFunction;
use crate::types::{ClassId, Type};

/// What the expression around another one makes of it.
#[derive(Clone, Copy)]
enum Role {
    Value,
    Called,
    /// The expression around it has already given its meaning.
    Settled,
}

/// A name that stands for a variable.
#[derive(Clone, Copy)]
struct Local {
    index: usize,
    /// How many blocks its declaration stands in; 0 for a parameter.
    depth: usize,
}

struct Scope<'all, 'text> {
    index: &'all Index,
    names: &'all mut Names,
    arrays: &'all mut ArrayTypes,
    package: usize,
    /// Missing outside of the classes.
    class: Option<ClassId>,
    /// Whether the function has an object, which is its first variable.
    is_method: bool,
    /// The constant whose value this is.
    defined: Option<ConstantId>,
    /// The variables that can be used at this place.
    locals: BTreeMap<NameId, Local>,
    /// What each name of an open block stood for before it.
    hidden: Vec<(NameId, Option<Local>)>,
    /// How many variables were declared so far.
    count: usize,
    /// How many blocks are open.
    depth: usize,
    tree: &'all tree::Body<'text>,
    roles: Vec<Role>,
    meanings: Vec<Meaning>,
    types: Vec<Option<Type>>,
    errors: &'all mut Errors,
}

pub(super) fn resolve_body<'text>(
    body: Unresolved<'text>,
    index: &Index,
    names: &mut Names,
    arrays: &mut ArrayTypes,
    errors: &mut Errors,
) -> Body<'text> {
    let mut locals = BTreeMap::new();
    for (index, &name) in body.parameters.iter().enumerate() {
        // QUIRK(of-two-equal-parameters-the-first-counts): also counting `self`.
        // Seen in UZDoom 5.0.4.
        locals.entry(name).or_insert(Local { index, depth: 0 });
    }
    let mut scope = Scope::new(&body.tree, body.package, index, names, arrays, errors);
    scope.class = Some(body.class);
    scope.is_method = body.is_method;
    scope.locals = locals;
    scope.count = body.parameters.len();
    scope.block(&body.tree.block);
    let (meanings, types) = (scope.meanings, scope.types);
    Body {
        tree: body.tree,
        meanings,
        types,
    }
}

/// Resolves the values of all constants and parameters. Each group comes with its
/// package.
pub(super) fn resolve_values<'text>(
    values: Vec<(usize, tree::Body<'text>)>,
    program: &Resolved<'text>,
    names: &mut Names,
    arrays: &mut ArrayTypes,
    errors: &mut Errors,
) -> Vec<Body<'text>> {
    let mut constants = vec![Vec::new(); values.len()];
    for (index, constant) in program.constants.iter().enumerate() {
        if let Some(group) = constants.get_mut(constant.values) {
            group.push((ConstantId(index), constant));
        }
    }
    let mut functions = vec![Vec::new(); values.len()];
    for function in &program.functions {
        if let Some(group) = functions.get_mut(function.values) {
            group.push(function);
        }
    }
    let groups = values.into_iter().zip(constants).zip(functions);
    let values = groups.map(|(((package, tree), constants), functions)| {
        let mut scope = Scope::new(&tree, package, &program.index, names, arrays, errors);
        for (id, constant) in constants {
            scope.defined = Some(id);
            scope.class = constant.class;
            scope.root(constant.value);
        }
        scope.defined = None;
        for function in functions {
            scope.class = Some(function.class);
            let defaults = function.defaults.iter();
            defaults.for_each(|value| scope.root(*value));
        }
        let (meanings, types) = (scope.meanings, scope.types);
        Body {
            tree,
            meanings,
            types,
        }
    });
    values.collect()
}

impl<'all, 'text> Scope<'all, 'text> {
    fn new(
        tree: &'all tree::Body<'text>,
        package: usize,
        index: &'all Index,
        names: &'all mut Names,
        arrays: &'all mut ArrayTypes,
        errors: &'all mut Errors,
    ) -> Self {
        let expressions = tree.expressions.len();
        Self {
            index,
            names,
            arrays,
            package,
            class: None,
            is_method: false,
            defined: None,
            locals: BTreeMap::new(),
            hidden: Vec::new(),
            count: 0,
            depth: 0,
            tree,
            roles: vec![Role::Value; expressions],
            meanings: vec![Meaning::Unknown; expressions],
            types: Vec::new(),
            errors,
        }
    }

    fn block(&mut self, block: &Block<'_>) {
        let hidden = self.hidden.len();
        self.depth += 1;
        self.statements(block);
        self.depth -= 1;
        for (name, before) in self.hidden.drain(hidden..).rev() {
            match before {
                Some(local) => self.locals.insert(name, local),
                None => self.locals.remove(&name),
            };
        }
    }

    fn statements(&mut self, block: &Block<'_>) {
        for statement in &block.statements {
            match statement {
                Statement::Block(block) => self.block(block),
                Statement::Locals(locals) => {
                    for local in locals {
                        if !matches!(local.sizes, Sizes::One) {
                            self.errors.report(local.name.span, NO_FIXED_SIZE);
                        } else if !local.list.is_empty() {
                            let message = "values in `{}` are not supported yet";
                            self.errors.report(local.name.span, message);
                        }
                        // The value comes first: in `int x = x;` it is
                        // another `x`.
                        local.value.into_iter().for_each(|it| self.root(it));
                        self.declare(local.name);
                        self.add_type(local);
                    }
                }
                Statement::SetAll { targets, value, .. } => {
                    targets.iter().for_each(|it| self.root(*it));
                    self.root(*value);
                }
                Statement::LetAll { names, value, .. } => {
                    self.root(*value);
                    for name in names {
                        self.declare(*name);
                        self.types.push(None);
                    }
                }
                Statement::If { arms, otherwise } => {
                    for arm in arms {
                        self.root(arm.condition);
                        self.block(&arm.then);
                    }
                    otherwise.iter().for_each(|it| self.block(it));
                }
                Statement::Loop(it) => {
                    let conditions = it.condition.iter().chain(&it.steps);
                    conditions.for_each(|root| self.root(*root));
                    self.block(&it.body);
                }
                Statement::Switch { value, body, .. } => {
                    self.root(*value);
                    // QUIRK(variables-of-a-switch-live-on): they belong to the
                    // block around it. Seen in UZDoom 5.0.4.
                    self.statements(body);
                }
                Statement::Return(_, values) => values.iter().for_each(|it| self.root(*it)),
                Statement::Case(_, None) | Statement::Break(_) | Statement::Continue(_) => {}
                Statement::Case(_, Some(value)) | Statement::Evaluate(value) => self.root(*value),
            }
        }
    }

    /// Adds a variable to the block that is open. It hides a variable of the
    /// same name outside of it, also a parameter.
    fn declare(&mut self, name: Name<'_>) {
        let id = self.names.add(name.text);
        let local = Local {
            index: self.count,
            depth: self.depth,
        };
        self.count += 1;
        let before = self.locals.insert(id, local);
        if before.is_some_and(|it| it.depth == self.depth) {
            already_exists("variable", name, self.errors);
        }
        self.hidden.push((id, before));
    }

    /// Notes the type of a variable.
    fn add_type(&mut self, local: &tree::Local<'_>) {
        let declared = match local.type_name {
            None => None,
            Some(TypeName::Void) => {
                let message = "a variable cannot be `void`";
                self.errors.report(local.name.span, message);
                None
            }
            Some(it) => {
                let (class, package, arrays) = (self.class, self.package, &mut *self.arrays);
                self.index
                    .type_named(it, self.names, arrays, class, package, self.errors)
            }
        };
        self.types.push(declared);
    }

    fn root(&mut self, root: Root) {
        // From the end, where each expression comes before its parts.
        for id in root.parts().rev() {
            self.give_roles(id);
        }
        for id in root.parts() {
            self.expression(id);
        }
    }

    /// Tells the parts of an expression what it makes of them.
    fn give_roles(&mut self, id: ExpressionId) {
        let tree = self.tree;
        match tree.expressions.get(id.0).map(|it| &it.kind) {
            Some(ExpressionKind::Call(called, arguments)) if self.creates(*called) => {
                self.set_role(*called, Role::Settled);
                for argument in arguments {
                    if self.quoted_at(argument.value.id).is_some() {
                        self.set_role(argument.value.id, Role::Settled);
                    }
                }
            }
            Some(&ExpressionKind::Call(called, _)) if self.is_named(called) => {
                self.set_role(called, Role::Called);
            }
            Some(&ExpressionKind::Is(_, class)) if self.quoted_at(class).is_some() => {
                self.set_role(class, Role::Settled);
            }
            Some(&ExpressionKind::Member(object, _)) if self.is_super(object) => {
                self.set_role(object, Role::Settled);
            }
            Some(&ExpressionKind::Member(object, _)) => {
                if let Some(class) = self.class_named(object) {
                    self.set_role(object, Role::Settled);
                    self.set_meaning(object, Meaning::Class(class));
                } else if let Some(named) = self.type_with_functions(object) {
                    self.set_role(object, Role::Settled);
                    self.set_meaning(object, Meaning::Cast(named));
                }
            }
            _ => {}
        }
    }

    fn expression(&mut self, id: ExpressionId) {
        let tree = self.tree;
        let (Some(expression), Some(&role)) = (tree.expressions.get(id.0), self.roles.get(id.0))
        else {
            return;
        };
        let meaning = match (&expression.kind, role) {
            (_, Role::Settled) => return,
            (ExpressionKind::Name(text), Role::Called) => self.function(text, expression.span),
            (ExpressionKind::Name(text), Role::Value) => self.value(text, expression.span),
            (ExpressionKind::Member(object, name), _) => self.member(*object, *name, role),
            (ExpressionKind::Call(called, arguments), _) if self.creates(*called) => {
                self.created(arguments, expression.span)
            }
            (ExpressionKind::Call(called, _), _) => {
                if !self.is_named(*called) {
                    let message = "only a function can be called";
                    self.errors.report(expression.span, message);
                }
                Meaning::Value
            }
            (ExpressionKind::Super, _) => {
                let message = "`super` has to stand before a function, as in `Super.F()`";
                self.errors.report(expression.span, message);
                Meaning::Unknown
            }
            (ExpressionKind::Index(..), _) => {
                let message = "arrays are not supported yet";
                self.errors.report(expression.span, message);
                Meaning::Unknown
            }
            (&ExpressionKind::Is(_, class), _) => self.asked(class),
            (
                ExpressionKind::Integer { .. }
                | ExpressionKind::Double(_)
                | ExpressionKind::Truth(_)
                | ExpressionKind::Null
                | ExpressionKind::Text(_)
                | ExpressionKind::QuotedName(_)
                | ExpressionKind::Vector(_)
                | ExpressionKind::Unary(..)
                | ExpressionKind::Binary(..)
                | ExpressionKind::Logical(..)
                | ExpressionKind::Conditional(..)
                | ExpressionKind::Assign(..)
                | ExpressionKind::Change(..)
                | ExpressionKind::Step(..),
                _,
            ) => Meaning::Value,
        };
        self.set_meaning(id, meaning);
    }

    /// A name that stands for a value.
    fn value(&mut self, text: &str, span: Span) -> Meaning {
        let id = self.names.add(text);
        if let Some(local) = self.locals.get(&id) {
            return Meaning::Local(local.index);
        }
        // QUIRK(a-constant-can-extend-an-outer-one): in its own value, its name
        // means another one, as in `const A = A + 1;`. Seen in UZDoom 5.0.4.
        let class = self.class;
        let member = class.and_then(|it| self.index.member_except(it, id, self.defined));
        match member {
            Some(Member::Constant(constant)) => return Meaning::Constant(constant),
            Some(Member::Field(field)) if self.is_method => return Meaning::Field(field),
            _ => {}
        }
        let name = quoted(text);
        let message = if let Some(Member::Function(_)) = member {
            format!("{name} is a function, not a value")
        } else if let Some(constant) = self.index.global_constant(self.package, id, self.defined) {
            return Meaning::Constant(constant);
        } else if matches!(member, Some(Member::Field(_))) {
            format!("{name} belongs to an object, and there is none here")
        } else if let Some(found) = self.visible_class(id) {
            format!("{name} is a {}, not a value", self.index.kind_of(found))
        } else if self.index.is_type(self.class, self.package, id) {
            format!("{name} is a type, not a value")
        } else if text.eq_ignore_ascii_case("self") {
            "there is no `self` here; only a function without `static` has it".to_owned()
        } else {
            format!("unknown name {name}")
        };
        self.errors.report(span, message);
        Meaning::Unknown
    }

    /// A name that is called.
    // QUIRK(calls-ignore-variables): UZDoom 5.0.4 calls the function `F` even
    // where a variable has the same name.
    fn function(&mut self, text: &str, span: Span) -> Meaning {
        let id = self.names.add(text);
        let member = self.class.and_then(|it| self.index.member(it, id));
        if let Some(Member::Function(function)) = member {
            return Meaning::Function(function);
        }
        let needed = TypeName::find(text).and_then(TypeName::value);
        if let Some(needed) =
            needed.filter(|it| it.is_number() || matches!(it, Type::Quat | Type::Name))
        {
            return Meaning::Cast(needed);
        }
        if let Some(found) = BuiltIn::find(text) {
            return Meaning::BuiltIn(found);
        }
        if let Some(class) = self.index.class(id) {
            return Meaning::Cast(Type::Object(class));
        }
        let message = format!("unknown function {}", quoted(text));
        self.errors.report(span, message);
        Meaning::Unknown
    }

    /// Whether a call of that is `new`, and not a function with this name.
    fn creates(&self, called: ExpressionId) -> bool {
        let called = self.tree.expressions.get(called.0).map(|it| &it.kind);
        let is_new =
            matches!(called, Some(ExpressionKind::Name(it)) if it.eq_ignore_ascii_case("new"));
        is_new && {
            let id = self.names.find("new");
            let member = self.class.zip(id);
            let member = member.and_then(|(class, id)| self.index.member(class, id));
            !matches!(member, Some(Member::Function(_)))
        }
    }

    /// The text of an expression that is only text or a name in quotes.
    fn quoted_at(&self, id: ExpressionId) -> Option<Cow<'text, str>> {
        match &self.tree.expressions.get(id.0)?.kind {
            ExpressionKind::QuotedName(text) => Some(Cow::Borrowed(text)),
            ExpressionKind::Text(parts) => Some(match parts[..] {
                [text] => Cow::Borrowed(text),
                _ => Cow::Owned(parts.concat()),
            }),
            _ => None,
        }
    }

    /// The class of the object that `new` creates.
    fn created(&mut self, arguments: &[Argument<'text>], span: Span) -> Meaning {
        let id = match arguments {
            [] if self.class.is_some_and(|it| !self.index.is_struct(it)) => self.class,
            [Argument { name: None, value }] => self.class_quoted(value.id, "new"),
            _ => {
                let message = "`new` takes the name of one class, as in `new(\"Object\")`";
                self.errors.report(span, message);
                None
            }
        };
        let class = id.and_then(|it| self.index.classes.get(it.index()));
        if let Some(class) = class.filter(|it| it.is_abstract) {
            let name = quoted(&class.name);
            let message = format!("the class {name} is `abstract`, so it has no objects itself");
            self.errors.report(span, message);
        }
        id.map_or(Meaning::Unknown, Meaning::New)
    }

    /// The class behind `is`.
    // QUIRK(nothing-is-of-the-class-none): seen in UZDoom 5.0.4.
    fn asked(&mut self, class: ExpressionId) -> Meaning {
        let text = self.quoted_at(class);
        if text.is_some_and(|it| it.is_empty() || it.eq_ignore_ascii_case("None")) {
            return Meaning::Is(None);
        }
        let class = self.class_quoted(class, "is");
        class.map_or(Meaning::Unknown, |it| Meaning::Is(Some(it)))
    }

    /// The class whose name stands in quotes behind `word`.
    fn class_quoted(&mut self, id: ExpressionId, word: &str) -> Option<ClassId> {
        let message = if let Some(text) = self.quoted_at(id) {
            let class = self.names.find(&*text).and_then(|it| self.index.class(it));
            if class.is_some() {
                return class;
            }
            format!("unknown class {}", quoted(&text))
        } else if self.meanings.get(id.0) == Some(&Meaning::Unknown) {
            // It has its own error.
            return None;
        } else {
            format!("`{word}` needs a name in quotes; others are not supported yet")
        };
        self.errors.report(self.span(id), message);
        None
    }

    fn span(&self, id: ExpressionId) -> Span {
        let expression = self.tree.expressions.get(id.0);
        expression.map(|it| it.span).unwrap_or_default()
    }

    /// `object.name`, where the object can also be a class.
    fn member(&mut self, object: ExpressionId, name: Name<'text>, role: Role) -> Meaning {
        let message = match (self.meanings.get(object.0), role) {
            _ if self.is_super(object) => return self.inherited(name, role),
            (Some(&Meaning::Class(class)), Role::Called) => {
                let id = self.names.add(name.text);
                let what = self.index.kind_of(class);
                match self.index.member(class, id) {
                    Some(Member::Function(function)) => return Meaning::Function(function),
                    _ => format!("this {what} has no function {}", quoted(name.text)),
                }
            }
            (Some(&Meaning::Class(class)), _) => {
                let id = self.names.add(name.text);
                let member = self.index.member(class, id);
                let (name, what) = (quoted(name.text), self.index.kind_of(class));
                match member {
                    Some(Member::Constant(constant)) => return Meaning::Constant(constant),
                    Some(Member::Function(_)) => format!("{name} is a function, not a value"),
                    Some(Member::Field(_)) => {
                        format!("{name} belongs to an object, not to the {what}")
                    }
                    _ => format!("this {what} has no constant {name}"),
                }
            }
            (Some(&Meaning::Cast(Type::String)), _) => {
                match (TextFunction::find(name.text), role) {
                    (Some(function), Role::Called) if function.is_static() => {
                        return Meaning::TextFunction(function);
                    }
                    (Some(_), Role::Called) => {
                        format!("{} needs a text, as it is not `static`", quoted(name.text))
                    }
                    (Some(_), _) => format!("{} is a function, not a value", quoted(name.text)),
                    (None, _) => format!("`String` has no function {}", quoted(name.text)),
                }
            }
            (Some(&Meaning::Cast(_)), _) => match (QuatFunction::find(name.text), role) {
                (Some(function), Role::Called) => return Meaning::QuatFunction(function),
                (Some(_), _) => format!("{} is a function, not a value", quoted(name.text)),
                (None, _) => format!("`Quat` has no function {}", quoted(name.text)),
            },
            // The object has its own error, as a name that is no value.
            (Some(Meaning::Unknown), _) => return Meaning::Unknown,
            // The objects in a constant are never known.
            _ if self.defined.is_some() => {
                "this is not known while loading, so it cannot be a constant".to_owned()
            }
            (_, Role::Called) => return Meaning::Method,
            _ => return Meaning::Member,
        };
        self.errors.report(name.span, message);
        Meaning::Unknown
    }

    fn is_super(&self, id: ExpressionId) -> bool {
        let kind = self.tree.expressions.get(id.0).map(|it| &it.kind);
        matches!(kind, Some(ExpressionKind::Super))
    }

    /// `super.name`, which has to be a function of a parent.
    fn inherited(&mut self, name: Name<'text>, role: Role) -> Meaning {
        let parent = self.class.and_then(|it| self.index.parent(it));
        let member = parent.zip(self.names.find(name.text));
        let member = member.and_then(|(class, id)| self.index.member(class, id));
        let message = match (member, role) {
            _ if !self.is_method => {
                "there is no `super` here; only a function without `static` has it".to_owned()
            }
            (Some(Member::Function(function)), Role::Called) => return Meaning::Function(function),
            (_, Role::Called) => {
                format!(
                    "no parent of this class has a function {}",
                    quoted(name.text)
                )
            }
            _ => "`super` has to stand before a function, as in `Super.F()`".to_owned(),
        };
        self.errors.report(name.span, message);
        Meaning::Unknown
    }

    /// The class that an expression names. A variable, or a member of the class
    /// that the script is in, hides a class of that name, as in UZDoom 5.0.4.
    fn class_named(&mut self, id: ExpressionId) -> Option<ClassId> {
        let ExpressionKind::Name(text) = self.tree.expressions.get(id.0)?.kind else {
            return None;
        };
        let name = self.names.add(text);
        let member = self.class.and_then(|it| self.index.member(it, name));
        let member = member.filter(|it| !matches!(it, Member::Struct(_)));
        let is_hidden = self.locals.contains_key(&name) || member.is_some();
        self.visible_class(name).filter(|_| !is_hidden)
    }

    /// The type `Quat` or `String` if an expression names it. A variable or a member
    /// of the class hides it too.
    fn type_with_functions(&mut self, id: ExpressionId) -> Option<Type> {
        let kind = self.tree.expressions.get(id.0).map(|it| &it.kind);
        let Some(&ExpressionKind::Name(text)) = kind else {
            return None;
        };
        let name = self.names.add(text);
        let member = self.class.and_then(|it| self.index.member(it, name));
        if self.locals.contains_key(&name) || member.is_some() {
            return None;
        }
        let named = TypeName::find(text).and_then(TypeName::value);
        named.filter(|it| matches!(it, Type::Quat | Type::String))
    }

    /// The struct or class with that name.
    fn visible_class(&self, name: NameId) -> Option<ClassId> {
        let found = self.index.struct_named(self.class, self.package, name);
        found.or_else(|| self.index.class(name))
    }

    /// Whether an expression is a name, alone or behind a dot.
    fn is_named(&self, id: ExpressionId) -> bool {
        let kind = self.tree.expressions.get(id.0).map(|it| &it.kind);
        matches!(
            kind,
            Some(ExpressionKind::Name(_) | ExpressionKind::Member(..))
        )
    }

    fn set_role(&mut self, id: ExpressionId, role: Role) {
        if let Some(place) = self.roles.get_mut(id.0) {
            *place = role;
        }
    }

    fn set_meaning(&mut self, id: ExpressionId, meaning: Meaning) {
        if let Some(place) = self.meanings.get_mut(id.0) {
            *place = meaning;
        }
    }
}
