//! Who can use a member of a class.

use std::iter::successors;

use super::Index;
use crate::error::quoted;
use crate::parse::tree::{Modifier, Modifiers};
use crate::types::ClassId;

/// How a member is kept from other classes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Access {
    /// Only its own class can use it.
    Private,
    /// So can the classes below that.
    Protected,
}

impl Access {
    /// What the words before a member say. It is missing if everyone can use it.
    /// With both words, `private` counts, as in UZDoom 5.0.4.
    pub(super) fn of(modifiers: &Modifiers) -> Option<Self> {
        if modifiers.has(Modifier::Private) {
            Some(Self::Private)
        } else if modifiers.has(Modifier::Protected) {
            Some(Self::Protected)
        } else {
            None
        }
    }
}

impl Index {
    /// Why a script in the class `user` cannot use a member that the class
    /// `owner` declares. Nothing is wrong if it is missing.
    pub(crate) fn refusal(
        &self,
        access: Option<Access>,
        owner: ClassId,
        name: &str,
        user: Option<ClassId>,
    ) -> Option<String> {
        let (word, others) = match access? {
            Access::Private if user == Some(owner) => return None,
            // QUIRK(protected-shuts-a-struct): not even the struct itself. Seen
            // in UZDoom 5.0.4.
            Access::Protected if self.is_struct(owner) => {
                let name = quoted(name);
                let message = format!("{name} is `protected`, so nothing can use it in a struct");
                return Some(message);
            }
            Access::Protected if user.is_some_and(|it| self.is_kind_of(it, owner)) => return None,
            Access::Private => ("private", ""),
            Access::Protected => ("protected", " and those below it"),
        };
        let (name, class) = (quoted(name), self.class_name(owner));
        let class = quoted(&class);
        let what = self.kind_of(owner);
        Some(format!(
            "{name} is `{word}`, so only the {what} {class}{others} can use it"
        ))
    }

    /// The same for a field, which `class` can also have from a parent.
    pub(crate) fn field_refusal(
        &self,
        class: ClassId,
        name: &str,
        user: Option<ClassId>,
    ) -> Option<String> {
        let id = self.names.find(name)?;
        let mut row = successors(Some(class), |it| self.parent(*it));
        let owner = row.find(|it| self.has_member(*it, id))?;
        let access = self.classes.get(owner.index())?.restricted.get(&id);
        self.refusal(access.copied(), owner, name, user)
    }
}
