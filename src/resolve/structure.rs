//! Structs, whose fields lie within the object that contains them.

use super::class::MAX_FIELDS;
use super::{Home, Index, Member, already_exists};
use crate::error::{Errors, quoted};
use crate::names::NameId;
use crate::parse::tree;
use crate::types::{ClassId, References, Type};

/// How many fields that hold objects, text or arrays all classes and structs can have together,
/// counting those of structs within them. Each has a list of its own, so without
/// a limit a short script could fill the memory.
const MAX_REFERENCES: usize = 1_000_000;

/// The fields that one part of a class or struct declares.
pub(super) struct Declared<'text> {
    pub(super) home: Home,
    pub(super) fields: Vec<(tree::Field<'text>, Option<Type>)>,
}

/// How far the layout of a struct is.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Progress {
    New,
    /// It waits for the structs within it.
    Waiting,
    Done,
}

impl Index {
    /// Adds a struct without its members, to a class or outside of all.
    pub(super) fn declare_struct(
        &mut self,
        part: &tree::Class<'_>,
        package: usize,
        outer: Option<ClassId>,
        errors: &mut Errors,
    ) -> ClassId {
        let id = self.add_class(part, package);
        if let Some(outer) = outer {
            self.add_member(outer, part.name, Member::Struct(id), errors);
            return id;
        }
        let name = self.names.add(part.name.text);
        if self.is_taken(name, package) {
            already_exists("name", part.name, errors);
        }
        self.structs.entry((name, package)).or_insert(id);
        id
    }

    /// The struct that a name means in a class or struct.
    // QUIRK(a-struct-does-not-see-the-class-around-it): so `class` is only the
    // struct itself there. Seen in UZDoom 5.0.4.
    pub(super) fn struct_named(
        &self,
        class: Option<ClassId>,
        package: usize,
        name: NameId,
    ) -> Option<ClassId> {
        if let Some(Member::Struct(id)) = class.and_then(|it| self.member(it, name)) {
            return Some(id);
        }
        let mut visible = self.structs.range((name, 0)..=(name, package));
        visible.next_back().map(|(_, id)| *id)
    }

    pub(crate) fn is_struct(&self, id: ClassId) -> bool {
        self.classes.get(id.index()).is_some_and(|it| it.is_struct)
    }

    /// Gives each field its place, first in the structs that others contain.
    pub(super) fn lay_out(&mut self, parts: &[Declared<'_>], errors: &mut Errors) {
        let mut parts_of = vec![Vec::new(); self.classes.len()];
        for (index, part) in parts.iter().enumerate() {
            if let Some(own) = parts_of.get_mut(part.home.class.index()) {
                own.push(index);
            }
        }
        let mut progress = vec![Progress::New; self.classes.len()];
        let mut references = 0;
        for start in (0..self.classes.len()).map(ClassId::new) {
            // Those that wait stand in a list and not on the stack of the host.
            let mut waiting = vec![start];
            while let Some(&id) = waiting.last() {
                let own = parts_of.get(id.index()).map_or(&[][..], Vec::as_slice);
                match progress.get(id.index()) {
                    Some(Progress::New) => {
                        self.find_inner(own, parts, &progress, &mut waiting, errors);
                        set(&mut progress, id, Progress::Waiting);
                    }
                    Some(Progress::Waiting) => {
                        waiting.pop();
                        for part in own.iter().filter_map(|it| parts.get(*it)) {
                            for (field, result) in &part.fields {
                                references += self.add_field(id, field, *result, errors);
                                if references > MAX_REFERENCES {
                                    let message = format!(
                                        "all classes together can have at most {MAX_REFERENCES} \
                                         fields that hold objects, text or arrays, counting those \
                                         of structs"
                                    );
                                    return errors.report(field.name.span, message);
                                }
                            }
                        }
                        self.check_size(id, own, parts, errors);
                        set(&mut progress, id, Progress::Done);
                    }
                    _ => {
                        waiting.pop();
                    }
                }
            }
        }
    }

    /// Adds the structs that the parts of another one contain to `waiting`.
    /// Reports a field that would lead back to its start.
    fn find_inner(
        &self,
        own: &[usize],
        parts: &[Declared<'_>],
        progress: &[Progress],
        waiting: &mut Vec<ClassId>,
        errors: &mut Errors,
    ) {
        let this = waiting.last().copied();
        for part in own.iter().filter_map(|it| parts.get(*it)) {
            for (field, result) in &part.fields {
                let Some(Type::Struct(inner)) = *result else {
                    continue;
                };
                let state = progress.get(inner.index());
                if Some(inner) == this || state == Some(&Progress::Waiting) {
                    let name = quoted(&self.class_name(inner));
                    let message = format!("the struct {name} would contain itself");
                    errors.report(field.name.span, message);
                } else if state == Some(&Progress::New) {
                    waiting.push(inner);
                }
            }
        }
    }

    /// Reports a struct with too many fields. Others can go on as if it had none.
    fn check_size(
        &mut self,
        id: ClassId,
        own: &[usize],
        parts: &[Declared<'_>],
        errors: &mut Errors,
    ) {
        let Some(found) = self.classes.get_mut(id.index()) else {
            return;
        };
        if found.is_struct && found.fields > MAX_FIELDS {
            found.fields = 0;
            found.references = References::default();
            let mut fields = own.iter().filter_map(|it| parts.get(*it)?.fields.last());
            let span = fields.next_back().map(|it| it.0.name.span);
            let message = format!("a struct can have at most {MAX_FIELDS} fields");
            errors.report(span.unwrap_or_default(), message);
        }
    }
}

fn set(progress: &mut [Progress], id: ClassId, state: Progress) {
    if let Some(place) = progress.get_mut(id.index()) {
        *place = state;
    }
}
