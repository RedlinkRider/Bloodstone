//! Which Rust types stand for which types of ZScript.

use super::objects::{Object, Objects};
use super::run::{int_from_bits, int_to_bits};
use super::session::CallErrorKind;
use crate::types::{Parameter, Signature, Type};

/// How many arguments and how many results a call between scripts and the host
/// can have.
pub(super) const MAX_VALUES: usize = 8;

/// The arguments of a function, as a tuple of up to eight values.
///
/// An `int` of ZScript is an [`i32`], a `uint` is a [`u32`], a `double` is an [`f64`], and a `bool` is
/// a [`bool`]. An object of any class is an `Option<Object>`, which is `None` for
/// `null`. A single argument is written `(i32,)`, and none is `()`. Only
/// Bloodstone can implement this trait.
pub trait Arguments: private::Arguments {}

/// What a function returns: `()` for `void`, [`i32`] for `int`, [`u32`] for
/// `uint`, [`f64`] for `double`, [`bool`] for `bool`, and `Option<Object>` for an
/// object of any class. Two to eight results
/// are a tuple.
///
/// Only Bloodstone can implement this trait.
pub trait Returned: private::Returned {}

/// What the traits do, hidden so that it can change.
pub(super) mod private {
    use super::MAX_VALUES;
    use crate::types::Type;
    use crate::vm::objects::Objects;
    use crate::vm::session::CallErrorKind;

    pub trait Value {
        const TYPE: Type;
        /// Fails for an object of another session.
        fn to_bits(self, objects: &Objects) -> Result<u64, CallErrorKind>;
        fn from_bits(bits: u64, objects: &Objects) -> Self;
    }

    pub trait Arguments {
        const TYPES: &'static [Type];
        type Bits: AsRef<[u64]>;
        fn to_bits(self, objects: &Objects) -> Result<Self::Bits, CallErrorKind>;
        fn from_bits(bits: &[u64; MAX_VALUES], objects: &Objects) -> Self;
    }

    pub trait Returned {
        const TYPES: &'static [Type];
        fn from_bits(bits: &[u64; MAX_VALUES], objects: &Objects) -> Self;
        /// Leaves the values in the first places.
        fn put_bits(
            self,
            bits: &mut [u64; MAX_VALUES],
            objects: &Objects,
        ) -> Result<(), CallErrorKind>;
    }
}

/// The signature that a function with these types has.
pub(super) fn signature<A: Arguments, R: Returned>() -> Signature {
    Signature {
        parameters: A::TYPES.iter().copied().map(Parameter::of).collect(),
        results: R::TYPES.to_vec(),
    }
}

impl private::Value for i32 {
    const TYPE: Type = Type::Int;

    fn to_bits(self, _: &Objects) -> Result<u64, CallErrorKind> {
        Ok(int_to_bits(self))
    }

    fn from_bits(bits: u64, _: &Objects) -> Self {
        int_from_bits(bits)
    }
}

impl private::Value for u32 {
    const TYPE: Type = Type::Uint;

    fn to_bits(self, _: &Objects) -> Result<u64, CallErrorKind> {
        Ok(self.into())
    }

    fn from_bits(bits: u64, _: &Objects) -> Self {
        int_from_bits(bits).cast_unsigned()
    }
}

impl private::Value for f64 {
    const TYPE: Type = Type::Double;

    fn to_bits(self, _: &Objects) -> Result<u64, CallErrorKind> {
        Ok(Self::to_bits(self))
    }

    fn from_bits(bits: u64, _: &Objects) -> Self {
        Self::from_bits(bits)
    }
}

impl private::Value for bool {
    const TYPE: Type = Type::Bool;

    fn to_bits(self, _: &Objects) -> Result<u64, CallErrorKind> {
        Ok(self.into())
    }

    fn from_bits(bits: u64, _: &Objects) -> Self {
        bits != 0
    }
}

impl private::Value for Option<Object> {
    // It stands for every class. Which one is asked at each call.
    const TYPE: Type = Type::Null;

    fn to_bits(self, objects: &Objects) -> Result<u64, CallErrorKind> {
        self.map_or(Ok(0), |it| Ok(objects.number(it)?.into()))
    }

    fn from_bits(bits: u64, objects: &Objects) -> Self {
        objects.object(int_from_bits(bits).cast_unsigned())
    }
}

impl Returned for Option<Object> {}
impl Returned for i32 {}
impl Returned for u32 {}
impl Returned for f64 {}
impl Returned for bool {}

impl<T: private::Value> private::Returned for T {
    const TYPES: &'static [Type] = &[T::TYPE];

    fn from_bits([bits, ..]: &[u64; MAX_VALUES], objects: &Objects) -> Self {
        T::from_bits(*bits, objects)
    }

    fn put_bits(
        self,
        [bits, ..]: &mut [u64; MAX_VALUES],
        objects: &Objects,
    ) -> Result<(), CallErrorKind> {
        *bits = self.to_bits(objects)?;
        Ok(())
    }
}

impl Returned for () {}

impl private::Returned for () {
    const TYPES: &'static [Type] = &[];

    fn from_bits(_: &[u64; MAX_VALUES], _: &Objects) -> Self {}

    fn put_bits(self, _: &mut [u64; MAX_VALUES], _: &Objects) -> Result<(), CallErrorKind> {
        Ok(())
    }
}

impl Arguments for () {}

impl private::Arguments for () {
    const TYPES: &'static [Type] = &[];
    type Bits = [u64; 0];

    fn to_bits(self, _: &Objects) -> Result<Self::Bits, CallErrorKind> {
        Ok([])
    }

    fn from_bits(_: &[u64; MAX_VALUES], _: &Objects) -> Self {}
}

macro_rules! arguments {
    ($count:literal: $($name:ident $value:ident),*) => {
        impl<$($name: private::Value),*> Arguments for ($($name,)*) {}

        impl<$($name: private::Value),*> private::Arguments for ($($name,)*) {
            const TYPES: &'static [Type] = &[$($name::TYPE),*];
            type Bits = [u64; $count];

            fn to_bits(self, objects: &Objects) -> Result<Self::Bits, CallErrorKind> {
                let ($($value,)*) = self;
                Ok([$($value.to_bits(objects)?),*])
            }

            fn from_bits(bits: &[u64; MAX_VALUES], objects: &Objects) -> Self {
                let [$($value,)* ..] = *bits;
                ($($name::from_bits($value, objects),)*)
            }
        }
    };
}

arguments!(1: A a);
arguments!(2: A a, B b);
arguments!(3: A a, B b, C c);
arguments!(4: A a, B b, C c, D d);
arguments!(5: A a, B b, C c, D d, E e);
arguments!(6: A a, B b, C c, D d, E e, F f);
arguments!(7: A a, B b, C c, D d, E e, F f, G g);
arguments!(8: A a, B b, C c, D d, E e, F f, G g, H h);

macro_rules! returned {
    ($($name:ident $value:ident $place:ident),*) => {
        impl<$($name: private::Value),*> Returned for ($($name,)*) {}

        impl<$($name: private::Value),*> private::Returned for ($($name,)*) {
            const TYPES: &'static [Type] = &[$($name::TYPE),*];

            fn from_bits(bits: &[u64; MAX_VALUES], objects: &Objects) -> Self {
                let [$($value,)* ..] = *bits;
                ($($name::from_bits($value, objects),)*)
            }

            fn put_bits(
                self,
                bits: &mut [u64; MAX_VALUES],
                objects: &Objects,
            ) -> Result<(), CallErrorKind> {
                let ($($value,)*) = self;
                let [$($place,)* ..] = bits;
                $(*$place = $value.to_bits(objects)?;)*
                Ok(())
            }
        }
    };
}

returned!(A a to_a, B b to_b);
returned!(A a to_a, B b to_b, C c to_c);
returned!(A a to_a, B b to_b, C c to_c, D d to_d);
returned!(A a to_a, B b to_b, C c to_c, D d to_d, E e to_e);
returned!(A a to_a, B b to_b, C c to_c, D d to_d, E e to_e, F f to_f);
returned!(A a to_a, B b to_b, C c to_c, D d to_d, E e to_e, F f to_f, G g to_g);
returned!(A a to_a, B b to_b, C c to_c, D d to_d, E e to_e, F f to_f, G g to_g, H h to_h);
