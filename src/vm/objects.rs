//! The objects that scripts have created, and their fields.

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::atomic::{AtomicU64, Ordering};

use super::run::Stop;
use super::session::CallErrorKind;
use crate::types::ClassId;

/// An object that a script created, as the host sees it.
///
/// It stands for the object and holds nothing of it. The host reads and changes
/// its fields through functions of the script. Functions take and give an
/// `Option<Object>`, which is `None` for `null`. It works only in the
/// [session](crate::Session) that it comes from.
///
/// Whatever the host does not [keep](crate::Session::keep) can be gone after the
/// next [`collect`](crate::Session::collect). It counts as `null` then, and never
/// as another object.
///
/// Its class is not known to Rust, as scripts declare classes long after the host
/// was compiled. An object of a wrong class is therefore an error at the call.
///
/// ```
/// use bloodstone::{Limits, Natives, Object, Package, Program, Session};
///
/// let script = "class Monster {
///     int Health;
///     static Monster Spawn(int health) { let it = new(); it.Health = health; return it; }
///     static int Left(Monster it) { return it.Health; }
/// }";
/// let program = Program::load(&[Package::new("monster.zs", script)])?;
/// let spawn = program.function::<(i32,), Option<Object>>("Monster", "Spawn")?;
/// let left = program.function::<(Option<Object>,), i32>("Monster", "Left")?;
/// let mut session = Session::start(&program, &Natives::new(), Limits::default())?;
///
/// let monster = session.call(&spawn, (60,), &mut ())?;
/// assert_eq!(session.call(&left, (monster,), &mut ())?, 60);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Object {
    /// The number of its [`Objects`].
    session: u64,
    number: u32,
    /// Places are used again, but this number never is.
    born: u64,
}

/// All objects of a session.
///
/// Each has a number, which counts up from 1 so that 0 can mean `null`. A
/// script can only have numbers of objects that exist.
// It is `pub` only for the hidden half of public traits.
#[derive(Debug)]
pub struct Objects {
    /// Another one in each session, so that none takes the objects of another.
    pub(super) session: u64,
    /// The first place is never used.
    pub(super) places: Vec<Entry>,
    /// The places of objects that are gone.
    free: Vec<u32>,
    /// How many objects were ever created.
    created: u64,
    /// The objects that the host keeps, and how often.
    pub(super) kept: BTreeMap<u32, usize>,
    /// How much memory those take that were in use at the last collection.
    pub(super) used: usize,
    /// Whether some unused objects were not destroyed then.
    pub(super) is_unfinished: bool,
    /// How much memory all of them take.
    bytes: usize,
}

impl Default for Objects {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            session: NEXT.fetch_add(1, Ordering::Relaxed),
            places: Vec::new(),
            free: Vec::new(),
            created: 0,
            kept: BTreeMap::new(),
            used: 0,
            is_unfinished: false,
            bytes: 0,
        }
    }
}

#[derive(Debug)]
pub(super) struct Entry {
    class: ClassId,
    /// Counts all objects from 1, so that the oldest has the lowest. It is 0 if
    /// the place is free.
    born: u64,
    fields: Box<[u64]>,
}

/// What an object takes besides its fields, with some room for the
/// administration of the memory.
const OBJECT_BYTES: usize = size_of::<Entry>() + 16;

/// The place of `bDestroyed`, the only field of the class `Object`, which is above
/// all others.
const IS_DESTROYED: usize = 0;

/// The memory of an object with this many fields.
const fn bytes(fields: usize) -> usize {
    fields.saturating_mul(size_of::<u64>()) + OBJECT_BYTES
}

impl Objects {
    pub(super) const fn bytes(&self) -> usize {
        self.bytes
    }

    /// The object with a number for the host. 0 has none.
    pub(super) fn object(&self, number: u32) -> Option<Object> {
        let (session, born) = (self.session, self.born(number));
        let object = Object {
            session,
            number,
            born,
        };
        (born != 0).then_some(object)
    }

    /// The number of an object that the host passes. One that is gone is `null`.
    pub(super) fn number(&self, object: Object) -> Result<u32, CallErrorKind> {
        if object.session != self.session {
            return Err(CallErrorKind::OtherSession);
        }
        let is_there = self.born(object.number) == object.born;
        Ok(if is_there { object.number } else { 0 })
    }

    /// Creates an object with this many fields, unless it takes more memory
    /// than is `available`.
    pub(super) fn create(
        &mut self,
        class: ClassId,
        fields: usize,
        available: usize,
    ) -> Result<i32, Stop> {
        let bytes = bytes(fields);
        if bytes > available {
            return Err(Stop::Memory);
        }
        if self.places.is_empty() {
            self.places.push(Entry {
                class,
                born: 0,
                fields: Box::default(),
            });
        }
        self.created += 1;
        let entry = Entry {
            class,
            born: self.created,
            fields: vec![0; fields].into(),
        };
        let free = self.free.pop();
        let number = free.map_or(self.places.len(), |it| it as usize);
        let result = i32::try_from(number).map_err(|_| Stop::Memory)?;
        match self.places.get_mut(number) {
            Some(place) => *place = entry,
            None => self.places.push(entry),
        }
        self.bytes += bytes;
        Ok(result)
    }

    /// Makes room for another object. Nothing may refer to this one.
    pub(super) fn free(&mut self, number: u32) {
        let place = self.places.get_mut(number as usize);
        if let Some(entry) = place.filter(|it| it.born != 0) {
            entry.born = 0;
            self.bytes -= bytes(std::mem::take(&mut entry.fields).len());
            self.free.push(number);
        }
    }

    /// Which of all objects it was, or 0 if there is none.
    pub(super) fn born(&self, number: u32) -> u64 {
        self.places.get(number as usize).map_or(0, |it| it.born)
    }

    pub(super) fn is_destroyed(&self, number: u32) -> bool {
        let entry = self.places.get(number as usize);
        let mark = entry.and_then(|it| it.fields.get(IS_DESTROYED));
        mark.is_some_and(|it| *it != 0)
    }

    /// Marks an object as destroyed, whatever its `OnDestroy` did.
    pub(super) fn set_destroyed(&mut self, number: u32) {
        let entry = self.places.get_mut(number as usize);
        if let Some(mark) = entry.and_then(|it| it.fields.get_mut(IS_DESTROYED)) {
            *mark = 1;
        }
    }

    pub(super) fn bytes_of(&self, number: u32) -> usize {
        let entry = self.places.get(number as usize);
        let entry = entry.filter(|it| it.born != 0);
        entry.map_or(0, |it| bytes(it.fields.len()))
    }

    pub(super) fn class(&self, object: u32) -> Result<ClassId, Stop> {
        match self.places.get(object as usize) {
            Some(found) if object != 0 => Ok(found.class),
            _ => Err(missing(object)),
        }
    }

    pub(super) fn field(&self, object: u32, field: u16) -> Result<u64, Stop> {
        let object_found = self.places.get(object as usize);
        let value = object_found.and_then(|it| it.fields.get(usize::from(field)));
        value.copied().ok_or_else(|| missing(object))
    }

    /// The object in a field, or 0 if it is destroyed.
    // QUIRK(only-fields-forget-a-destroyed-object): seen in UZDoom 5.0.4.
    pub(super) fn object_field(&self, object: u32, field: u16) -> Result<u64, Stop> {
        Ok(self.living(self.field(object, field)?))
    }

    /// The object with this number, or 0 if it is destroyed.
    pub(super) fn living(&self, value: u64) -> u64 {
        // A script can only have the numbers of objects, which are small.
        let place = usize::try_from(value).unwrap_or(0);
        let fields = self.places.get(place).map(|it| &it.fields);
        // For `null` there is none.
        let is_destroyed = fields.and_then(|it| it.get(IS_DESTROYED)) != Some(&0);
        if is_destroyed { 0 } else { value }
    }

    pub(super) fn set_field(&mut self, object: u32, field: u16, value: u64) -> Result<(), Stop> {
        let object_found = self.places.get_mut(object as usize);
        let place = object_found.and_then(|it| it.fields.get_mut(usize::from(field)));
        *place.ok_or_else(|| missing(object))? = value;
        Ok(())
    }

    /// The fields of a value that takes several.
    pub(super) fn row(&self, object: u32, field: u16, width: u8) -> Result<&[u64], Stop> {
        let object_found = self.places.get(object as usize);
        let row = object_found.and_then(|it| it.fields.get(places(field, width)));
        row.ok_or_else(|| missing(object))
    }

    pub(super) fn row_mut(
        &mut self,
        object: u32,
        field: u16,
        width: u8,
    ) -> Result<&mut [u64], Stop> {
        let object_found = self.places.get_mut(object as usize);
        let row = object_found.and_then(|it| it.fields.get_mut(places(field, width)));
        row.ok_or_else(|| missing(object))
    }
}

fn places(field: u16, width: u8) -> Range<usize> {
    let first = usize::from(field);
    first..first + usize::from(width)
}

/// Why an object does not have a field.
#[cold]
const fn missing(object: u32) -> Stop {
    if object == 0 {
        Stop::NullObject
    } else {
        Stop::Broken
    }
}

#[cfg(test)]
mod tests;
