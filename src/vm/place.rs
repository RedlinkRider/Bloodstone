//! Places of values, which scripts pass on for `out` and for structs.

/// Where a value lies, or where a struct starts. A register holds it as one
/// number, so nothing is borrowed while it exists.
///
/// It stays right for as long as a script can have it: the registers of a caller
/// outlive the called function, and objects are freed only between calls.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Place {
    /// Nowhere, for `null` and for the fields of `null`.
    Nowhere,
    /// A register, counted among those of all running calls.
    Register(usize),
    /// A field of an object.
    Field(u32, u16),
    /// One of the values of an array, which are fewer than [`MAX_VALUES`].
    Element(u32, u32),
}

/// The lowest bits tell the kinds apart. Without any of them, it is nowhere. So the
/// lower half of the number, which is all that an `int` has, tells that too.
const REGISTER: u64 = 1;
const FIELD: u64 = 2;
const ELEMENT: u64 = 4;

/// How many values an array can have.
pub(super) const MAX_VALUES: usize = 1 << 29;

impl Place {
    pub(super) const fn from_bits(bits: u64) -> Self {
        #[expect(clippy::cast_possible_truncation, reason = "these are the parts")]
        if bits & REGISTER != 0 {
            Self::Register((bits >> 2) as usize)
        } else if bits & FIELD != 0 {
            Self::Field((bits >> 18) as u32, (bits >> 2) as u16)
        } else if bits & ELEMENT != 0 {
            Self::Element((bits >> 32) as u32, bits as u32 >> 3)
        } else {
            Self::Nowhere
        }
    }

    pub(super) const fn to_bits(self) -> u64 {
        match self {
            Self::Nowhere => 0,
            Self::Register(index) => (index as u64) << 2 | REGISTER,
            Self::Field(object, field) => (object as u64) << 18 | (field as u64) << 2 | FIELD,
            Self::Element(array, index) => (array as u64) << 32 | (index as u64) << 3 | ELEMENT,
        }
    }

    /// The place of a field of the struct here, or of a further value of an element.
    /// Missing if there is none, which the check stage rules out.
    pub(super) fn field(self, further: u16) -> Option<Self> {
        Some(match self {
            Self::Nowhere => Self::Nowhere,
            Self::Register(index) => Self::Register(index.checked_add(further.into())?),
            Self::Field(object, field) => Self::Field(object, field.checked_add(further)?),
            Self::Element(array, index) => {
                let index = index.checked_add(further.into())?;
                Self::Element(array, Some(index).filter(|it| (*it as usize) < MAX_VALUES)?)
            }
        })
    }
}

#[cfg(test)]
mod tests;
