//! The objects that scripts have created, and their fields.

use super::run::Stop;
use crate::types::ClassId;

/// All objects of a session.
///
/// Each has a number, which counts up from 1 so that 0 can mean `null`. A
/// script can only have numbers of objects that exist.
#[derive(Debug, Default)]
pub(super) struct Objects {
    /// The first place is never used.
    places: Vec<Object>,
    /// How much memory all of them take.
    bytes: usize,
}

#[derive(Debug)]
struct Object {
    class: ClassId,
    fields: Box<[u64]>,
}

/// What an object takes besides its fields, with some room for the
/// administration of the memory.
const OBJECT_BYTES: usize = size_of::<Object>() + 16;

/// The place of `bDestroyed`, the only field of the class `Object`, which is above
/// all others.
const IS_DESTROYED: usize = 0;

impl Objects {
    pub(super) const fn bytes(&self) -> usize {
        self.bytes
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
            self.places.push(Object {
                class,
                fields: Box::default(),
            });
        }
        let number = i32::try_from(self.places.len()).map_err(|_| Stop::Memory)?;
        self.places.push(Object {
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
