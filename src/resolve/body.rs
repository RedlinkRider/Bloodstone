//! Names within a function.

use std::collections::BTreeMap;

use super::{Body, Index, Meaning, Unresolved, already_exists};
use crate::error::{Errors, quoted};
use crate::names::{NameId, Names};
use crate::parse::tree::{
    self, BinaryOperator, Block, ExpressionId, ExpressionKind, LogicalOperator, Name, Root,
    Statement, TypeName, UnaryOperator,
};
use crate::source::Span;
use crate::types::ClassId;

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
    class: ClassId,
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
    errors: &'all mut Errors,
}

pub(super) fn resolve_body<'text>(
    body: Unresolved<'text>,
    index: &Index,
    names: &mut Names,
    errors: &mut Errors,
) -> Body<'text> {
    let mut locals = BTreeMap::new();
    for (index, &name) in body.parameters.iter().enumerate() {
        // QUIRK: of two parameters with the same name, the first counts.
        // Seen in UZDoom 5.0.4.
        locals.entry(name).or_insert(Local { index, depth: 0 });
    }
    let expressions = body.tree.expressions.len();
    let mut scope = Scope {
        index,
        names,
        class: body.class,
        locals,
        hidden: Vec::new(),
        count: body.parameters.len(),
        depth: 0,
        tree: &body.tree,
        roles: vec![Role::Value; expressions],
        meanings: vec![Meaning::Unknown; expressions],
        errors,
    };
    scope.block(&body.tree.block);
    let meanings = scope.meanings;
    Body {
        tree: body.tree,
        meanings,
    }
}

impl<'text> Scope<'_, 'text> {
    fn block(&mut self, block: &Block<'_>) {
        let hidden = self.hidden.len();
        self.depth += 1;
        for statement in &block.statements {
            match statement {
                Statement::Block(block) => self.block(block),
                Statement::Locals(locals) => {
                    for local in locals {
                        // The value comes first: in `int x = x;` it is
                        // another `x`.
                        local.value.into_iter().for_each(|it| self.root(it));
                        if local.type_name == Some(TypeName::Bool) {
                            self.unsupported("the type `bool`", local.name.span);
                        }
                        self.declare(local.name);
                    }
                }
                Statement::If { arms, otherwise } => {
                    for arm in arms {
                        let condition = self.tree.expressions.get(arm.condition.id.0);
                        if let Some(condition) = condition {
                            self.unsupported("`if`", condition.span);
                        }
                        self.root(arm.condition);
                        self.block(&arm.then);
                    }
                    otherwise.iter().for_each(|it| self.block(it));
                }
                Statement::Return(_, None) => {}
                Statement::Return(_, Some(value)) | Statement::Evaluate(value) => self.root(*value),
            }
        }
        self.depth -= 1;
        for (name, before) in self.hidden.drain(hidden..).rev() {
            match before {
                Some(local) => self.locals.insert(name, local),
                None => self.locals.remove(&name),
            };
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
            Some(&ExpressionKind::Call(called, _)) if self.is_named(called) => {
                self.set_role(called, Role::Called);
            }
            Some(&ExpressionKind::Member(object, _)) => {
                if let Some(class) = self.class_named(object) {
                    self.set_role(object, Role::Settled);
                    self.set_meaning(object, Meaning::Class(class));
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
            (ExpressionKind::Call(called, _), _) => {
                if !self.is_named(*called) {
                    let message = "only a function can be called";
                    self.errors.report(expression.span, message);
                }
                Meaning::Value
            }
            (ExpressionKind::Truth(truth), _) => {
                self.unsupported(&format!("`{truth}`"), expression.span)
            }
            (ExpressionKind::Unary(UnaryOperator::LogicalNot, _), _) => {
                self.unsupported("`!`", expression.span)
            }
            (ExpressionKind::Logical(operator, ..), _) => {
                let sign = match operator {
                    LogicalOperator::And => "`&&`",
                    LogicalOperator::Or => "`||`",
                };
                self.unsupported(sign, expression.span)
            }
            (ExpressionKind::Conditional(..), _) => self.unsupported("`?`", expression.span),
            (ExpressionKind::Binary(operator, ..), _)
                if !matches!(operator, BinaryOperator::Add | BinaryOperator::Subtract) =>
            {
                self.unsupported("a comparison", expression.span)
            }
            (
                ExpressionKind::Integer { .. }
                | ExpressionKind::Binary(..)
                | ExpressionKind::Assign(..),
                _,
            ) => Meaning::Value,
        };
        self.set_meaning(id, meaning);
    }

    /// What the later stages have no meaning for yet.
    fn unsupported(&mut self, what: &str, span: Span) -> Meaning {
        let message = format!("{what} is not supported yet");
        self.errors.report(span, message);
        Meaning::Unknown
    }

    /// A name that stands for a value.
    fn value(&mut self, text: &str, span: Span) -> Meaning {
        let id = self.names.add(text);
        if let Some(local) = self.locals.get(&id) {
            return Meaning::Local(local.index);
        }
        let name = quoted(text);
        let message = if self.index.function(self.class, id).is_some() {
            format!("{name} is a function, not a value")
        } else if self.index.class(id).is_some() {
            format!("{name} is a class, not a value")
        } else {
            format!("unknown name {name}")
        };
        self.errors.report(span, message);
        Meaning::Unknown
    }

    /// A name that is called. It never means a variable: UZDoom 5.0.4 calls
    /// the function `F` even where a variable has the same name.
    fn function(&mut self, text: &str, span: Span) -> Meaning {
        let id = self.names.add(text);
        if let Some(function) = self.index.function(self.class, id) {
            return Meaning::Function(function);
        }
        let message = if self.index.class(id).is_some() {
            "a cast to a class is not supported yet".to_owned()
        } else {
            format!("unknown function {}", quoted(text))
        };
        self.errors.report(span, message);
        Meaning::Unknown
    }

    /// `object.name`, where only a class can be the object for now.
    fn member(&mut self, object: ExpressionId, name: Name<'text>, role: Role) -> Meaning {
        let message = match (self.meanings.get(object.0), role) {
            (Some(&Meaning::Class(class)), Role::Called) => {
                let id = self.names.add(name.text);
                match self.index.function(class, id) {
                    Some(function) => return Meaning::Function(function),
                    None => format!("this class has no function {}", quoted(name.text)),
                }
            }
            // The object has its own error, as a name that is no value.
            (Some(Meaning::Unknown), _) => return Meaning::Unknown,
            _ => "a member other than a function of a class is not supported yet".to_owned(),
        };
        self.errors.report(name.span, message);
        Meaning::Unknown
    }

    /// The class that an expression names. A variable or a function of the
    /// same class hides a class of that name, as in UZDoom 5.0.4.
    fn class_named(&mut self, id: ExpressionId) -> Option<ClassId> {
        let ExpressionKind::Name(text) = self.tree.expressions.get(id.0)?.kind else {
            return None;
        };
        let name = self.names.add(text);
        let is_hidden =
            self.locals.contains_key(&name) || self.index.function(self.class, name).is_some();
        self.index.class(name).filter(|_| !is_hidden)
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
