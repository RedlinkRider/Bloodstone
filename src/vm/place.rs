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
}

/// The lowest bits tell the two kinds apart. Without either, it is nowhere. So the
/// lower half of the number, which is all that an `int` has, tells that too.
const REGISTER: u64 = 1;
const FIELD: u64 = 2;

impl Place {
    pub(super) const fn from_bits(bits: u64) -> Self {
        #[expect(clippy::cast_possible_truncation, reason = "these are the parts")]
        if bits & REGISTER != 0 {
            Self::Register((bits >> 2) as usize)
        } else if bits & FIELD != 0 {
            Self::Field((bits >> 18) as u32, (bits >> 2) as u16)
        } else {
            Self::Nowhere
        }
    }

    pub(super) const fn to_bits(self) -> u64 {
        match self {
            Self::Nowhere => 0,
            Self::Register(index) => (index as u64) << 2 | REGISTER,
            Self::Field(object, field) => (object as u64) << 18 | (field as u64) << 2 | FIELD,
        }
    }

    /// The place of a field of the struct here. Missing if there is none, which
    /// the check stage rules out.
    pub(super) fn field(self, further: u16) -> Option<Self> {
        Some(match self {
            Self::Nowhere => Self::Nowhere,
            Self::Register(index) => Self::Register(index.checked_add(further.into())?),
            Self::Field(object, field) => Self::Field(object, field.checked_add(further)?),
        })
    }
}

#[cfg(test)]
mod tests;
