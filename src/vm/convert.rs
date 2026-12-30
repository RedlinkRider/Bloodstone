//! Which Rust types stand for which types of ZScript.

use super::run::{int_from_bits, int_to_bits};
use crate::types::{Signature, Type};

/// How many arguments a call between scripts and the host can have.
pub(super) const MAX_ARGUMENTS: usize = 8;

/// The arguments of a function, as a tuple of up to eight values.
///
/// An `int` of ZScript is an [`i32`], a `double` is an [`f64`], and a `bool` is
/// a [`bool`]. A single argument is written `(i32,)`, and none is `()`. Only
/// Bloodstone can implement this trait.
pub trait Arguments: private::Arguments {}

/// What a function returns: `()` for `void`, [`i32`] for `int`, [`f64`] for
/// `double`, and [`bool`] for `bool`.
///
/// Only Bloodstone can implement this trait.
pub trait Returned: private::Returned {}

/// What the traits do, hidden so that it can change.
pub(super) mod private {
    use super::MAX_ARGUMENTS;
    use crate::types::Type;

    pub trait Value {
        const TYPE: Type;
        fn to_bits(self) -> u64;
        fn from_bits(bits: u64) -> Self;
    }

    pub trait Arguments {
        const TYPES: &'static [Type];
        type Bits: AsRef<[u64]>;
        fn to_bits(self) -> Self::Bits;
        fn from_bits(bits: &[u64; MAX_ARGUMENTS]) -> Self;
    }

    pub trait Returned {
        const TYPE: Option<Type>;
        fn from_bits(bits: u64) -> Self;
        fn to_bits(self) -> u64;
    }
}

/// The signature that a function with these types has.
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

    fn from_bits(bits: u64) -> Self {
        int_from_bits(bits)
    }
}

impl private::Value for bool {
    const TYPE: Type = Type::Bool;

    fn to_bits(self) -> u64 {
        self.into()
    }

    fn from_bits(bits: u64) -> Self {
        bits != 0
    }
}

impl Returned for i32 {}

impl private::Returned for i32 {
    const TYPE: Option<Type> = Some(Type::Int);

    fn from_bits(bits: u64) -> Self {
        int_from_bits(bits)
    }

    fn to_bits(self) -> u64 {
        int_to_bits(self)
    }
}

impl private::Value for f64 {
    const TYPE: Type = Type::Double;

    fn to_bits(self) -> u64 {
        Self::to_bits(self)
    }

    fn from_bits(bits: u64) -> Self {
        Self::from_bits(bits)
    }
}

impl Returned for f64 {}

impl private::Returned for f64 {
    const TYPE: Option<Type> = Some(Type::Double);

    fn from_bits(bits: u64) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u64 {
        Self::to_bits(self)
    }
}

impl Returned for bool {}

impl private::Returned for bool {
    const TYPE: Option<Type> = Some(Type::Bool);

    fn from_bits(bits: u64) -> Self {
        bits != 0
    }

    fn to_bits(self) -> u64 {
        self.into()
    }
}

impl Returned for () {}

impl private::Returned for () {
    const TYPE: Option<Type> = None;

    fn from_bits(_: u64) -> Self {}

    fn to_bits(self) -> u64 {
        0
    }
}

impl Arguments for () {}

impl private::Arguments for () {
    const TYPES: &'static [Type] = &[];
    type Bits = [u64; 0];

    fn to_bits(self) -> Self::Bits {
        []
    }

    fn from_bits(_: &[u64; MAX_ARGUMENTS]) -> Self {}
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

            fn from_bits(bits: &[u64; MAX_ARGUMENTS]) -> Self {
                let [$($value,)* ..] = *bits;
                ($($name::from_bits($value),)*)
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
