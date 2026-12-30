//! Which Rust types stand for which types of ZScript.

use super::run::{int_from_bits, int_to_bits};
use crate::types::{Signature, Type};

/// The arguments of a script function, as a tuple of up to eight values.
///
/// An `int` of ZScript is an [`i32`]. A single argument is written `(i32,)`,
/// and none is `()`. Only Bloodstone can implement this trait.
pub trait Arguments: private::Arguments {}

/// What a script function returns: `()` for `void`, and [`i32`] for `int`.
///
/// Only Bloodstone can implement this trait.
pub trait Returned: private::Returned {}

/// What the traits do, hidden so that it can change.
pub(super) mod private {
    use crate::types::Type;

    pub trait Value {
        const TYPE: Type;
        fn to_bits(self) -> u64;
    }

    pub trait Arguments {
        const TYPES: &'static [Type];
        type Bits: AsRef<[u64]>;
        fn to_bits(self) -> Self::Bits;
    }

    pub trait Returned {
        const TYPE: Option<Type>;
        fn from_bits(bits: u64) -> Self;
    }
}

/// The signature that a script function needs to be called with these types.
pub(super) fn signature<A: Arguments, R: Returned>() -> Signature {
    Signature {
        parameters: A::TYPES.to_vec(),
        result: R::TYPE,
    }
}

impl private::Value for i32 {
    const TYPE: Type = Type::Int;

    fn to_bits(self) -> u64 {
        int_to_bits(self)
    }
}

impl Returned for i32 {}

impl private::Returned for i32 {
    const TYPE: Option<Type> = Some(Type::Int);

    fn from_bits(bits: u64) -> Self {
        int_from_bits(bits)
    }
}

impl Returned for () {}

impl private::Returned for () {
    const TYPE: Option<Type> = None;

    fn from_bits(_: u64) -> Self {}
}

macro_rules! arguments {
    ($count:literal: $($name:ident $value:ident),*) => {
        impl<$($name: private::Value),*> Arguments for ($($name,)*) {}

        impl<$($name: private::Value),*> private::Arguments for ($($name,)*) {
            const TYPES: &'static [Type] = &[$($name::TYPE),*];
            type Bits = [u64; $count];

            fn to_bits(self) -> Self::Bits {
                let ($($value,)*) = self;
                [$($value.to_bits()),*]
            }
        }
    };
}

arguments!(0:);
arguments!(1: A a);
arguments!(2: A a, B b);
arguments!(3: A a, B b, C c);
arguments!(4: A a, B b, C c, D d);
arguments!(5: A a, B b, C c, D d, E e);
arguments!(6: A a, B b, C c, D d, E e, F f);
arguments!(7: A a, B b, C c, D d, E e, F f, G g);
arguments!(8: A a, B b, C c, D d, E e, F f, G g, H h);
