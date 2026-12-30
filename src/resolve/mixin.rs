//! Members that are written once and stand in several classes.

use std::collections::BTreeMap;

use super::{Home, Index, already_exists};
use crate::error::{Errors, quoted};
use crate::names::NameId;
use crate::parse::tree::{self, Name};

/// How much text all mixins together can add, in bytes. Each class gets a copy,
/// so without a limit a short script could fill the memory.
const MAX_ADDED: usize = 4 * 1024 * 1024;

/// Puts the members of mixins into the classes that name them.
#[derive(Default)]
pub(super) struct Mixins<'text> {
    /// Those of the current package. No other can use them.
    found: BTreeMap<NameId, tree::Mixin<'text>>,
    added: usize,
}

impl<'text> Mixins<'text> {
    // QUIRK(an-unused-mixin-is-not-checked): so its members are forgotten with
    // it. Seen in UZDoom 5.0.4.
    pub(super) fn start_package(
        &mut self,
        mixins: Vec<tree::Mixin<'text>>,
        package: usize,
        index: &mut Index,
        errors: &mut Errors,
    ) {
        self.found.clear();
        for mixin in mixins {
            let name = mixin.class.name;
            let id = index.names.add(name.text);
            if index.enumerations.contains(&(id, package)) || !index.mixins.insert((id, package)) {
                already_exists("name", name, errors);
            }
            self.found.entry(id).or_insert(mixin);
        }
    }

    /// The members that `mixin name;` brings into a class. Their values, with
    /// the package, join `values`, of which there are `first` others before.
    pub(super) fn take(
        &mut self,
        name: Name<'_>,
        class: Home,
        first: usize,
        values: &mut Vec<(usize, tree::Body<'text>)>,
        index: &Index,
        errors: &mut Errors,
    ) -> Option<(Home, tree::Class<'text>)> {
        let id = index.names.find(name.text);
        let Some(mixin) = id.and_then(|it| self.found.get(&it)) else {
            let message = format!("unknown mixin {}", quoted(name.text));
            errors.report(name.span, message);
            return None;
        };
        let before = self.added;
        self.added = before.saturating_add(mixin.length);
        if self.added > MAX_ADDED {
            if before <= MAX_ADDED {
                let message = "the mixins add too much text to the classes";
                errors.report(name.span, message);
            }
            return None;
        }
        let home = Home {
            values: first + values.len(),
            ..class
        };
        values.push((class.package, mixin.values.clone()));
        Some((home, mixin.class.clone()))
    }
}
