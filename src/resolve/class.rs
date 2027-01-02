//! Classes, their parents and the names in them.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::iter::successors;
use std::sync::Arc;

use super::access::Access;
use super::{ConstantId, Index, already_exists};
use crate::error::{Errors, quoted};
use crate::names::NameId;
use crate::parse::tree::{self, Modifier, Name, TypeName};
use crate::types::{ClassId, Field, FunctionId, References, Type};

/// How many classes a class can have above it. A name is searched in all of
/// them, so without a limit a script could keep the search busy for hours.
const MAX_PARENTS: usize = 128;

/// How many fields an object can have, since an instruction has two bytes for
/// the number of one.
pub(super) const MAX_FIELDS: usize = 1 << u16::BITS;

/// The class that every class without a parent has as its parent.
pub(crate) const ROOT: &str = "Object";

/// A class or a struct, which has neither parents nor objects.
#[derive(Debug)]
pub(super) struct Class {
    pub(super) name: Arc<str>,
    pub(super) package: usize,
    pub(super) is_struct: bool,
    /// Missing only for the class above all others.
    parent: Option<ClassId>,
    /// Whether it cannot be a parent.
    is_final: bool,
    /// Whether it has no objects of its own.
    pub(super) is_abstract: bool,
    members: BTreeMap<NameId, Member>,
    /// The fields that not everyone can use.
    pub(super) restricted: BTreeMap<NameId, Access>,
    /// How many fields it has, without those of its parents. A struct within it
    /// counts with all of its own.
    pub(super) fields: usize,
    /// Which of them hold objects, texts or arrays.
    pub(super) references: References,
    /// Its virtual functions with those of its parents, each at its place.
    pub(super) virtuals: Arc<Vec<FunctionId>>,
    /// The first of them that has no body.
    pub(super) without_body: Option<FunctionId>,
}

/// What a name means in a class.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Member {
    Function(FunctionId),
    /// Also one of the names in an enumeration.
    Constant(ConstantId),
    /// The name of an enumeration, which is a type.
    Enumeration,
    Field(Field),
    Struct(ClassId),
}

impl Index {
    /// Adds a class without its parent and members.
    pub(super) fn declare_class(
        &mut self,
        class: &tree::Class<'_>,
        package: usize,
        errors: &mut Errors,
    ) -> Option<ClassId> {
        let name = self.names.add(class.name.text);
        if self.class_ids.contains_key(&name) {
            already_exists("class", class.name, errors);
            return None;
        }
        if self.is_taken(name, package) {
            already_exists("name", class.name, errors);
        }
        let id = self.add_class(class, package);
        self.class_ids.insert(name, id);
        Some(id)
    }

    /// Adds a class or struct that has no name yet.
    pub(super) fn add_class(&mut self, class: &tree::Class<'_>, package: usize) -> ClassId {
        let id = ClassId::new(self.classes.len());
        self.classes.push(Class {
            name: class.name.text.into(),
            package,
            is_struct: class.is_struct,
            parent: None,
            is_final: class.modifiers.has(Modifier::Final),
            is_abstract: class.modifiers.has(Modifier::Abstract),
            members: BTreeMap::new(),
            restricted: BTreeMap::new(),
            fields: 0,
            references: References::default(),
            virtuals: Arc::default(),
            without_body: None,
        });
        id
    }

    /// Whether a package uses a name already outside of the classes, for
    /// something other than a constant.
    pub(super) fn is_taken(&self, name: NameId, package: usize) -> bool {
        let (class, name) = (self.class(name), (name, package));
        let class = class.and_then(|it| self.classes.get(it.index()));
        class.is_some_and(|it| it.package == package)
            || self.enumerations.contains(&name)
            || self.mixins.contains(&name)
            || self.structs.contains_key(&name)
    }

    /// The class or struct that an extension adds to.
    // QUIRK(an-extension-of-nothing-is-ignored): also of a class in another
    // package. Seen in UZDoom 5.0.4.
    pub(super) fn extended_class(&self, part: &tree::Class<'_>, package: usize) -> Option<ClassId> {
        if part.is_struct {
            let name = self.names.find(part.name.text)?;
            return self.structs.get(&(name, package)).copied();
        }
        let id = self.find_class(part.name.text)?;
        let class = self.classes.get(id.index())?;
        (class.package == package).then_some(id)
    }

    pub(super) fn is_abstract(&self, class: ClassId) -> bool {
        let class = self.classes.get(class.index());
        class.is_some_and(|it| it.is_abstract)
    }

    /// Finds the parents of all classes. Afterwards no row of parents is too
    /// long or leads back to its start.
    pub(super) fn link_parents(
        &mut self,
        declared: &[(ClassId, Name<'_>, Option<Name<'_>>)],
        errors: &mut Errors,
    ) {
        let root = self.find_class(ROOT);
        let mut parents = vec![None; self.classes.len()];
        for &(id, _, parent) in declared {
            let parent = match parent {
                None => root.filter(|it| *it != id),
                Some(name) => self.parent_named(name, errors),
            };
            if let Some(place) = parents.get_mut(id.index()) {
                *place = parent;
            }
        }
        // How many parents each class has, once that is known.
        let mut depths: Vec<Option<usize>> = vec![None; parents.len()];
        for &(start, name, _) in declared {
            let mut row = vec![start];
            // One more than the longest row that is allowed.
            while let Some(last) = row.last()
                && row.len() <= MAX_PARENTS + 1
                && depths.get(last.index()).copied().flatten().is_none()
                && let Some(parent) = parents.get(last.index()).copied().flatten()
            {
                row.push(parent);
            }
            let last = row.pop();
            let known = last.and_then(|it| depths.get(it.index()).copied().flatten());
            let depth = known.unwrap_or(0) + row.len();
            if depth > MAX_PARENTS {
                let message = if row.iter().skip(1).any(|it| *it == start) {
                    "this class is its own parent".to_owned()
                } else if last.is_some_and(|it| row.contains(&it)) {
                    // Only classes above it are, which get the error.
                    continue;
                } else {
                    format!("a class can have at most {MAX_PARENTS} classes above it")
                };
                errors.report(name.span, message);
                // This opens the circle, and spares the classes below it the error.
                if let Some(place) = parents.get_mut(start.index()) {
                    *place = None;
                }
                continue;
            }
            for (above, id) in row.iter().enumerate() {
                if let Some(place) = depths.get_mut(id.index()) {
                    *place = Some(depth - above);
                }
            }
        }
        for (class, parent) in self.classes.iter_mut().zip(parents) {
            class.parent = parent;
        }
    }

    fn parent_named(&self, name: Name<'_>, errors: &mut Errors) -> Option<ClassId> {
        let id = self.find_class(name.text);
        let text = quoted(name.text);
        match id.and_then(|it| self.classes.get(it.index())) {
            None => errors.report(name.span, format!("unknown class {text}")),
            Some(class) if class.is_final => {
                let message = format!("the class {text} is `final`, so it cannot be a parent");
                errors.report(name.span, message);
            }
            Some(_) => {}
        }
        id
    }

    /// Adds a name to a class, or reports that the class has it already.
    pub(super) fn add_member(
        &mut self,
        class: ClassId,
        name: Name<'_>,
        member: Member,
        errors: &mut Errors,
    ) -> bool {
        let id = self.names.add(name.text);
        let Some(class) = self.classes.get_mut(class.index()) else {
            return false;
        };
        match class.members.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert(member);
                true
            }
            Entry::Occupied(entry) => {
                let are_functions = matches!(
                    (entry.get(), member),
                    (Member::Function(_), Member::Function(_))
                );
                let what = if are_functions { "function" } else { "name" };
                already_exists(what, name, errors);
                false
            }
        }
    }

    /// Adds a field behind the others of the class. Its place does not count
    /// those of the parents yet, which may come later in the scripts. Gives the
    /// number of objects and texts that it holds.
    pub(super) fn add_field(
        &mut self,
        class: ClassId,
        field: &tree::Field<'_>,
        result: Option<Type>,
        errors: &mut Errors,
    ) -> usize {
        let index = self.classes.get(class.index()).map_or(0, |it| it.fields);
        let (size, inner) = match result {
            Some(Type::Struct(inner)) => self
                .classes
                .get(inner.index())
                .map(|it| (it.fields, it.references.clone()))
                .unwrap_or_default(),
            other => (other.map_or(1, Type::width), References::of(other)),
        };
        let member = Member::Field(Field {
            // Too many of them are reported later.
            index: u16::try_from(index).unwrap_or(u16::MAX),
            result,
            is_float: matches!(field.type_name, TypeName::Float),
        });
        if self.add_member(class, field.name, member, errors)
            && let Some(class) = self.classes.get_mut(class.index())
        {
            class.fields = class.fields.saturating_add(size);
            class.references.add(&inner, index);
            if let Some(access) = Access::of(&field.modifiers)
                && let Some(name) = self.names.find(field.name.text)
            {
                class.restricted.insert(name, access);
            }
        }
        inner.count()
    }

    /// How many fields the objects of a class have.
    pub(crate) fn field_count(&self, class: ClassId) -> usize {
        self.lineage(class).map(|it| it.fields).sum()
    }

    /// The fields that a class or struct declares itself.
    pub(super) fn fields_of(&self, class: ClassId) -> impl Iterator<Item = Field> {
        let class = self.classes.get(class.index()).into_iter();
        let members = class.flat_map(|it| it.members.values());
        members.filter_map(|it| match it {
            Member::Field(field) => Some(*field),
            _ => None,
        })
    }

    /// Whether a struct has an array, also in another one within it.
    pub(super) fn has_arrays(&self, id: ClassId) -> bool {
        let found = self.classes.get(id.index());
        found.is_some_and(|it| !it.references.arrays.is_empty())
    }

    /// Which of the fields that a class declares itself hold objects, texts or arrays.
    pub(crate) fn references(&self, class: ClassId) -> References {
        let above: usize = self.lineage(class).skip(1).map(|it| it.fields).sum();
        let mut references = References::default();
        if let Some(own) = self.classes.get(class.index()) {
            references.add(&own.references, above);
        }
        references
    }

    /// Reports classes with too many fields. Only the first in a row of parents
    /// is reported.
    pub(super) fn check_field_counts<'a>(
        &self,
        classes: impl Iterator<Item = &'a (ClassId, Name<'a>)>,
        errors: &mut Errors,
    ) {
        for (id, name) in classes {
            let own = self.classes.get(id.index()).map_or(0, |it| it.fields);
            let count = self.field_count(*id);
            if count > MAX_FIELDS && count - own <= MAX_FIELDS {
                let message = format!("an object can have at most {MAX_FIELDS} fields");
                errors.report(name.span, message);
            }
        }
    }

    /// Reports a field whose name a parent uses already. Only the name of a
    /// function can be used again, or of what is built in, as in UZDoom 5.0.4.
    pub(super) fn check_field(&self, class: ClassId, name: Name<'_>, errors: &mut Errors) {
        let id = self.names.find(name.text);
        let above = self.lineage(class).skip(1);
        let mut declared = above.filter(|it| it.parent.is_some());
        let member = id.and_then(|id| declared.find_map(|it| it.members.get(&id)));
        if member.is_some_and(|it| !matches!(it, Member::Function(_))) {
            let name_text = quoted(name.text);
            let message = format!("a parent of this class has the name {name_text} already");
            errors.report(name.span, message);
        }
    }

    /// A class, its parent, and so on up to the first.
    fn lineage(&self, class: ClassId) -> impl Iterator<Item = &Class> {
        let get = |it: ClassId| self.classes.get(it.index());
        successors(get(class), move |it| get(it.parent?))
    }

    pub(crate) fn parent(&self, class: ClassId) -> Option<ClassId> {
        self.classes.get(class.index())?.parent
    }

    /// The virtual functions of a class.
    pub(crate) fn virtuals(&self, class: ClassId) -> Arc<Vec<FunctionId>> {
        let class = self.classes.get(class.index());
        class.map(|it| it.virtuals.clone()).unwrap_or_default()
    }

    /// What a name means in a class and in each of its parents that has it.
    pub(super) fn members(&self, class: ClassId, name: NameId) -> impl Iterator<Item = Member> {
        let lineage = self.lineage(class);
        lineage.filter_map(move |it| it.members.get(&name).copied())
    }

    /// Whether a class declares a name itself.
    pub(super) fn has_member(&self, class: ClassId, name: NameId) -> bool {
        let class = self.classes.get(class.index());
        class.is_some_and(|it| it.members.contains_key(&name))
    }

    /// Whether a class is another one or has it above it.
    pub(crate) fn is_kind_of(&self, class: ClassId, other: ClassId) -> bool {
        successors(Some(class), |it| self.parent(*it)).any(|it| it == other)
    }

    /// What a name means in a class. The nearest one that has it counts.
    pub(super) fn member(&self, class: ClassId, name: NameId) -> Option<Member> {
        self.member_except(class, name, None)
    }

    /// The same for the text of a name.
    pub(crate) fn member_named(&self, class: ClassId, name: &str) -> Option<Member> {
        self.member(class, self.names.find(name)?)
    }

    /// The same, but without the constant that is `defined` there.
    pub(super) fn member_except(
        &self,
        class: ClassId,
        name: NameId,
        defined: Option<ConstantId>,
    ) -> Option<Member> {
        let defined = defined.map(Member::Constant);
        let mut lineage = self.lineage(class);
        let mut member = lineage.find_map(|it| {
            let member = it.members.get(&name).copied();
            member.filter(|it| Some(*it) != defined)
        })?;
        if let Member::Field(field) = &mut member {
            // What is left are the parents of the class that has the field.
            let above: usize = lineage.map(|it| it.fields).sum();
            let above = u16::try_from(above).unwrap_or(u16::MAX);
            field.index = field.index.saturating_add(above);
        }
        Some(member)
    }
}
