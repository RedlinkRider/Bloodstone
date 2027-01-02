//! Which functions are virtual, and which of them each class has.

use std::sync::Arc;

use super::access::Access;
use super::{Function, Member, Resolved};
use crate::error::{Errors, quoted};
use crate::parse::tree::{self, Modifier, Name};
use crate::types::{ClassId, FunctionId, Type};

/// How many virtual functions the classes of a program can have together,
/// counting inherited ones. Each class has a table of its own, so without a
/// limit a short script could fill the memory.
const MAX_ENTRIES: usize = 1_000_000;

/// What the words before a function say about replacing it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Kind {
    /// Always the same function.
    Plain,
    Virtual,
    /// A virtual function without a body.
    Abstract,
    /// It replaces a virtual function of a parent.
    Override,
}

impl Kind {
    // QUIRK(final-does-not-prevent-an-override): so it is not looked at here.
    // Seen in UZDoom 5.0.4.
    pub(super) fn of(
        function: &tree::Function<'_>,
        in_abstract_class: bool,
        in_struct: bool,
        errors: &mut Errors,
    ) -> Self {
        let words = [
            (Modifier::Static, Self::Plain),
            (Modifier::Virtual, Self::Virtual),
            (Modifier::Abstract, Self::Abstract),
            (Modifier::Override, Self::Override),
        ];
        let mut found: Option<(Modifier, Self)> = None;
        for &(modifier, span) in &function.modifiers.0 {
            let Some(word) = words.iter().find(|it| it.0 == modifier) else {
                continue;
            };
            match found.filter(|it| it.0 != modifier) {
                Some((other, _)) => {
                    let (word, other) = (modifier.word(), other.word());
                    let message = format!("a function cannot be both `{other}` and `{word}`");
                    errors.report(span, message);
                }
                None => found = Some(*word),
            }
        }
        let kind = found.map_or(Self::Plain, |it| it.1);
        if let Some((modifier, _)) = found.filter(|it| in_struct && it.1 != Self::Plain) {
            let word = modifier.word();
            let message = format!("a function of a struct cannot be `{word}`");
            errors.report(function.name.span, message);
            return Self::Plain;
        }
        if kind == Self::Override && Access::of(&function.modifiers).is_some() {
            let message = "an `override` cannot be `private` or `protected` itself";
            errors.report(function.name.span, message);
        }
        if kind == Self::Abstract {
            let problem = if !in_abstract_class {
                Some("only an `abstract` class can have an `abstract` function")
            } else if function.body.is_some() {
                Some("an `abstract` function has no body")
            } else {
                None
            };
            if let Some(problem) = problem {
                errors.report(function.name.span, problem);
            }
        }
        kind
    }
}

impl Resolved<'_> {
    /// Gives each class the table of its virtual functions. An override takes
    /// the place of the function that it replaces.
    pub(super) fn fill_tables(&mut self, names: &[(ClassId, Name<'_>)], errors: &mut Errors) {
        let mut declared = vec![Vec::new(); self.index.classes.len()];
        for (index, function) in self.functions.iter().enumerate() {
            if let Some(functions) = declared.get_mut(function.class.index()) {
                functions.push(FunctionId::new(index));
            }
        }
        let mut is_done = vec![false; declared.len()];
        let mut entries = 0;
        for &(start, name) in names {
            // A parent may come later in the scripts, but its table comes first.
            let mut row = Vec::new();
            let mut next = Some(start);
            while let Some(class) = next
                && let Some(is_done) = is_done.get_mut(class.index())
                && !*is_done
            {
                *is_done = true;
                row.push(class);
                next = self.index.parent(class);
            }
            for class in row.into_iter().rev() {
                let functions = declared.get_mut(class.index());
                let functions = functions.map(std::mem::take).unwrap_or_default();
                if !self.fill_table(class, &functions, &mut entries, errors) {
                    let message = format!(
                        "all classes together can have at most {MAX_ENTRIES} virtual functions, \
                         counting inherited ones"
                    );
                    return errors.report(name.span, message);
                }
            }
        }
        for &(class, name) in names {
            self.check_abstract(class, name, errors);
        }
    }

    /// Fills the table of a class whose parent has one. Tells whether there was
    /// room for it.
    fn fill_table(
        &mut self,
        class: ClassId,
        functions: &[FunctionId],
        entries: &mut usize,
        errors: &mut Errors,
    ) -> bool {
        let parent = self.index.parent(class);
        let parent = parent.and_then(|it| self.index.classes.get(it.index()));
        let mut without_body = parent.and_then(|it| it.without_body);
        let mut table = parent.map(|it| it.virtuals.clone()).unwrap_or_default();
        let is_virtual = |it: &FunctionId| {
            let function = self.functions.get(it.index());
            function.is_some_and(|it| it.kind != Kind::Plain)
        };
        // Otherwise it shares the table of the parent.
        let has_own = functions.iter().any(is_virtual);
        if has_own {
            *entries += table.len() + functions.len();
            if *entries > MAX_ENTRIES {
                return false;
            }
        }
        for function in functions {
            self.add_to_table(*function, &mut table, errors);
        }
        if has_own {
            let is_abstract = |it: &&FunctionId| {
                let function = self.functions.get(it.index());
                function.is_some_and(Function::is_abstract)
            };
            without_body = table.iter().find(is_abstract).copied();
        }
        if let Some(class) = self.index.classes.get_mut(class.index()) {
            class.virtuals = table;
            class.without_body = without_body;
        }
        true
    }

    fn add_to_table(
        &mut self,
        id: FunctionId,
        table: &mut Arc<Vec<FunctionId>>,
        errors: &mut Errors,
    ) {
        let Some(function) = self.functions.get(id.index()) else {
            return;
        };
        let (kind, has_defaults) = (function.kind, !function.defaults.is_empty());
        let (span, name) = (function.name.span, quoted(function.name.text));
        let problem = match (kind, self.replaced(function, table)) {
            (Kind::Plain, None) => return,
            (Kind::Virtual | Kind::Abstract, None) => {
                if let Ok(slot) = u16::try_from(table.len()) {
                    Arc::make_mut(table).push(id);
                    self.set_slot(id, slot, None);
                    return;
                }
                "a class can have at most 65536 virtual functions".to_owned()
            }
            (Kind::Override, Some(_)) if has_defaults => {
                "an `override` cannot have default values; it keeps those of the parent".to_owned()
            }
            (Kind::Override, Some((slot, replaced))) => {
                if let Some(place) = Arc::make_mut(table).get_mut(usize::from(slot)) {
                    *place = id;
                }
                self.set_slot(id, slot, Some(replaced));
                return;
            }
            (Kind::Override, None) => {
                format!("no parent has a virtual function {name} with the same types")
            }
            (_, Some(_)) => {
                format!("a parent has the virtual function {name}, so this needs `override`")
            }
        };
        errors.report(span, problem);
    }

    /// The virtual function that one of a class would replace, and its place in
    /// the table. It has the same name and types.
    // QUIRK(other-types-make-another-function): seen in UZDoom 5.0.4.
    fn replaced(&self, function: &Function<'_>, table: &[FunctionId]) -> Option<(u16, FunctionId)> {
        let name = self.index.names.find(function.name.text)?;
        let parent = self.index.parent(function.class)?;
        let mut members = self.index.members(parent, name);
        members.find_map(|member| {
            let Member::Function(id) = member else {
                return None;
            };
            let slot = self.functions.get(id.index())?.slot?;
            // Another one may have replaced it since.
            let id = *table.get(usize::from(slot))?;
            let last = self.functions.get(id.index())?;
            self.can_replace(function, last).then_some((slot, id))
        })
    }

    /// The parameters have to be the same, but a result can be an object of a
    /// class below that of the parent's result.
    fn can_replace(&self, new: &Function<'_>, old: &Function<'_>) -> bool {
        let is_fitting = |(new, old): (&Type, &Type)| match (*new, *old) {
            (Type::Object(new), Type::Object(old)) => self.index.is_kind_of(new, old),
            (new, old) => new == old,
        };
        let results = (&new.signature.results, &old.signature.results);
        new.parameter_types() == old.parameter_types()
            && new.signature.has_format == old.signature.has_format
            && results.0.len() == results.1.len()
            && results.0.iter().zip(results.1).all(is_fitting)
    }

    /// Notes the place of a virtual function in the tables. An override gets the
    /// default values of the one that it replaces, and is `protected` like it.
    // QUIRK(an-override-keeps-the-default-values): seen in UZDoom 5.0.4.
    fn set_slot(&mut self, id: FunctionId, slot: u16, replaced: Option<FunctionId>) {
        let replaced = replaced.and_then(|id| Some((id, self.functions.get(id.index())?)));
        // QUIRK(an-override-of-a-private-function-is-open): but one of a
        // `protected` function is `protected` too. Seen in UZDoom 5.0.4.
        let access = replaced.and_then(|(_, it)| it.access);
        let access = access.filter(|it| *it == Access::Protected);
        let defaults =
            replaced.map(|(id, it)| (it.defaults.clone(), it.defaults_from.unwrap_or(id)));
        if let Some(function) = self.functions.get_mut(id.index()) {
            function.slot = Some(slot);
            if let Some((defaults, from)) = defaults {
                function.defaults = defaults;
                function.defaults_from = Some(from);
                function.access = access;
            }
        }
    }

    /// Reports a class that can have objects, but not all bodies.
    fn check_abstract(&self, id: ClassId, name: Name<'_>, errors: &mut Errors) {
        let class = self.index.classes.get(id.index());
        let missing = class.filter(|it| !it.is_abstract);
        let missing = missing.and_then(|it| self.functions.get(it.without_body?.index()));
        // One of the class itself has been reported.
        if let Some(missing) = missing.filter(|it| it.class != id) {
            let function = quoted(missing.name.text);
            let message = format!("this class has to override the `abstract` function {function}");
            errors.report(name.span, message);
        }
    }
}
