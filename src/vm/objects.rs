//! The objects that scripts have created, and their fields.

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
}

/// All objects of a session.
///
/// Each has a number, which counts up from 1 so that 0 can mean `null`. A
/// script can only have numbers of objects that exist.
// It is `pub` only for the hidden half of public traits.
#[derive(Debug)]
pub struct Objects {
    /// Another one in each session, so that none takes the objects of another.
    session: u64,
    /// The first place is never used.
    places: Vec<Entry>,
    /// How much memory all of them take.
    bytes: usize,
}

impl Default for Objects {
    fn default() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            session: NEXT.fetch_add(1, Ordering::Relaxed),
            places: Vec::new(),
            bytes: 0,
        }
    }
}

#[derive(Debug)]
struct Entry {
    class: ClassId,
    fields: Box<[u64]>,
}

/// What an object takes besides its fields, with some room for the
/// administration of the memory.
const OBJECT_BYTES: usize = size_of::<Entry>() + 16;

/// The place of `bDestroyed`, the only field of the class `Object`, which is above
/// all others.
const IS_DESTROYED: usize = 0;

impl Objects {
    pub(super) const fn bytes(&self) -> usize {
        self.bytes
    }

    /// The object with a number for the host. 0 has none.
    pub(super) fn object(&self, number: u32) -> Option<Object> {
        let session = self.session;
        (number != 0).then_some(Object { session, number })
    }

    /// The number of an object that the host passes.
    pub(super) fn number(&self, object: Object) -> Result<u32, CallErrorKind> {
        if object.session == self.session {
            Ok(object.number)
        } else {
            Err(CallErrorKind::OtherSession)
        }
    }

    /// Creates an object with this many fields, unless it takes more memory
    /// than is `available`.
    pub(super) fn create(
        &mut self,
        class: ClassId,
        fields: usize,
        available: usize,
    ) -> Result<i32, Stop> {
        let bytes = fields.saturating_mul(size_of::<u64>()) + OBJECT_BYTES;
        if bytes > available {
            return Err(Stop::Memory);
        }
        if self.places.is_empty() {
            self.places.push(Entry {
                class,
                fields: Box::default(),
            });
        }
        let number = i32::try_from(self.places.len()).map_err(|_| Stop::Memory)?;
        self.places.push(Entry {
            class,
            fields: vec![0; fields].into(),
        });
        self.bytes += bytes;
        Ok(number)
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
        let value = self.field(object, field)?;
        // A script can only have the numbers of objects, which are small.
        let place = usize::try_from(value).unwrap_or(0);
        let fields = self.places.get(place).map(|it| &it.fields);
        // For `null` there is none.
        let is_destroyed = fields.and_then(|it| it.get(IS_DESTROYED)) != Some(&0);
        Ok(if is_destroyed { 0 } else { value })
    }

    pub(super) fn set_field(&mut self, object: u32, field: u16, value: u64) -> Result<(), Stop> {
        let object_found = self.places.get_mut(object as usize);
        let place = object_found.and_then(|it| it.fields.get_mut(usize::from(field)));
        *place.ok_or_else(|| missing(object))? = value;
        Ok(())
    }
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
