//! Which Rust types stand for which types of ZScript.

use std::mem;

use super::names::{self, Name};
use super::objects::Object;
use super::out::NativeCall;
use super::run::{Shared, int_from_bits, int_to_bits};
use super::session::CallErrorKind;
use super::texts::bytes_for;
use crate::types::{Parameter, Signature, Type};
use private::Reader;

/// One value that scripts and the host exchange.
///
/// | ZScript | Rust |
/// |---|---|
/// | `int` | [`i32`] |
/// | `uint` | [`u32`] |
/// | `double` | [`f64`] |
/// | `bool` | [`bool`] |
/// | `Vector2`, `Vector3`, `Vector4` | `[f64; 2]`, `[f64; 3]`, `[f64; 4]` |
/// | `Quat` | [`Quat`] |
/// | `string` | [`String`], with `�` for what is not UTF-8 |
/// | `name` | [`Name`](crate::Name) |
/// | an object of any class | `Option<Object>`, which is `None` for `null` |
///
/// ```
/// use bloodstone::{Call, Limits, Natives, Package, Program, Session};
///
/// let script = "class World {
///     native static Vector3 Wind(Vector3 at);
///     static double Drift(Vector3 at) { return Wind(at).Length(); }
/// }";
/// let program = Program::load(&[Package::new("world.zs", script)])?;
/// let drift = program.function::<([f64; 3],), f64>("World", "Drift")?;
///
/// let mut natives = Natives::new();
/// natives.add("World", "Wind", |_: &mut Call<()>, [_, y, _]: [f64; 3]| Ok([y, 0.0, 0.0]));
///
/// let mut session = Session::start(&program, &natives, Limits::default())?;
/// assert_eq!(session.call(&drift, ([1.0, -2.0, 3.0],), &mut ())?, 2.0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Only Bloodstone can implement this trait.
pub trait Value: private::Value {}

/// The arguments for a script function, as a tuple of up to eight
/// [values](Value). A single argument is written `(i32,)`, and none is `()`.
///
/// Only Bloodstone can implement this trait.
pub trait Arguments: private::Arguments {}

/// What a [native function](crate::Natives::add) takes, as a tuple of up to eight.
/// Each is a [value](Value), or an [`Out`](crate::Out) for an `out` parameter.
///
/// Only Bloodstone can implement this trait.
pub trait Parameters: private::Parameters {}

/// What a function returns: a [value](Value), or `()` for `void`. Two to eight
/// results are a tuple.
///
/// Only Bloodstone can implement this trait.
pub trait Returned: private::Returned {}

/// A `Quat` of a script, which turns a `Vector3` in space.
///
/// It is a type of its own, because `[f64; 4]` stands for a `Vector4`. The default
/// has only zeros, as in a script, and turns nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Quat {
    /// The first number of the axis.
    pub x: f64,
    /// The second number of the axis.
    pub y: f64,
    /// The third number of the axis.
    pub z: f64,
    /// The cosine of half the angle, if the length is 1.
    pub w: f64,
}

/// What the traits do, hidden so that it can change.
pub(super) mod private {
    use std::borrow::Cow;
    use std::cell::Cell;

    use super::NativeCall;
    use crate::types::{self, Type};
    use crate::vm::run::Shared;
    use crate::vm::session::CallErrorKind;

    pub trait Value {
        const TYPE: Type;
        /// How many bytes of memory it needs besides its registers.
        fn bytes(&self) -> usize {
            0
        }
        /// Sets the registers of the value. Fails for an object of another session.
        /// There has to be memory for it.
        fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind>;
        fn read(from: &[u64], reader: &Reader<'_>) -> Self;
    }

    pub trait Arguments {
        const TYPES: &'static [Type];
        /// How many bytes of memory all need besides their registers.
        fn bytes(&self) -> usize {
            0
        }
        /// Leaves the values in the first registers.
        fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind>;
    }

    pub trait Parameter {
        const TYPE: types::Parameter;
        fn take(values: &mut Values<'_>) -> Self;
    }

    pub trait Parameters {
        const TYPES: &'static [types::Parameter];
        fn take(values: &mut Values<'_>) -> Self;
    }

    /// Where the host reads values from.
    #[derive(Clone, Copy, Debug)]
    pub struct Reader<'a> {
        pub(in crate::vm) shared: &'a Shared,
        /// How many bytes of text the host has copied.
        pub(in crate::vm) copied: &'a Cell<usize>,
    }

    impl Reader<'_> {
        /// A text for the host, with what it costs counted.
        pub(in crate::vm) fn copy<'b>(&self, text: &'b [u8]) -> Cow<'b, str> {
            let copied = self.copied.get().saturating_add(text.len());
            self.copied.set(copied);
            String::from_utf8_lossy(text)
        }
    }

    /// The registers with what a native function gets, taken one after another.
    #[derive(Debug)]
    pub struct Values<'a> {
        pub(in crate::vm) registers: &'a [u64],
        /// How many parameters have been taken.
        pub(in crate::vm) taken: usize,
        pub(in crate::vm) reader: Reader<'a>,
        pub(in crate::vm) call: Option<NativeCall>,
    }

    impl Values<'_> {
        /// The registers of the next parameter.
        pub(in crate::vm) fn take(&mut self, width: usize) -> &[u64] {
            self.taken += 1;
            super::next(&mut self.registers, width)
        }
    }

    pub trait Returned {
        const TYPES: &'static [Type];
        /// How many bytes of memory all need besides their registers.
        fn bytes(&self) -> usize {
            0
        }
        fn read(from: &[u64], reader: &Reader<'_>) -> Self;
        /// Leaves the values in the first registers.
        fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind>;
    }
}

/// The signature that a script function with these types has.
pub(super) fn signature<A: Arguments, R: Returned>() -> Signature {
    Signature {
        parameters: A::TYPES.iter().copied().map(Parameter::of).collect(),
        results: R::TYPES.to_vec(),
        has_format: false,
    }
}

/// The same for a native function.
pub(super) fn native_signature<A: Parameters, R: Returned>(has_format: bool) -> Signature {
    Signature {
        parameters: A::TYPES.to_vec(),
        results: R::TYPES.to_vec(),
        has_format,
    }
}

/// Splits off the registers of a value. There are always enough.
fn next<'a>(registers: &mut &'a [u64], width: usize) -> &'a [u64] {
    let (value, rest) = registers.split_at_checked(width).unwrap_or_default();
    *registers = rest;
    value
}

fn next_mut<'a>(registers: &mut &'a mut [u64], width: usize) -> &'a mut [u64] {
    let all = mem::take(registers);
    let (value, rest) = all.split_at_mut_checked(width).unwrap_or_default();
    *registers = rest;
    value
}

fn first(registers: &[u64]) -> u64 {
    registers.first().copied().unwrap_or(0)
}

fn set_first(registers: &mut [u64], bits: u64) {
    if let Some(register) = registers.first_mut() {
        *register = bits;
    }
}

impl private::Value for i32 {
    const TYPE: Type = Type::Int;

    fn write(self, to: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        set_first(to, int_to_bits(self));
        Ok(())
    }

    fn read(from: &[u64], _: &Reader<'_>) -> Self {
        int_from_bits(first(from))
    }
}

impl private::Value for u32 {
    const TYPE: Type = Type::Uint;

    fn write(self, to: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        set_first(to, self.into());
        Ok(())
    }

    fn read(from: &[u64], _: &Reader<'_>) -> Self {
        int_from_bits(first(from)).cast_unsigned()
    }
}

impl private::Value for f64 {
    const TYPE: Type = Type::Double;

    fn write(self, to: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        set_first(to, self.to_bits());
        Ok(())
    }

    fn read(from: &[u64], _: &Reader<'_>) -> Self {
        Self::from_bits(first(from))
    }
}

impl private::Value for bool {
    const TYPE: Type = Type::Bool;

    fn write(self, to: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        set_first(to, self.into());
        Ok(())
    }

    fn read(from: &[u64], _: &Reader<'_>) -> Self {
        first(from) != 0
    }
}

impl private::Value for Option<Object> {
    // It stands for every class. Which one is asked at each call.
    const TYPE: Type = Type::Null;

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        let number = self.map_or(Ok(0), |it| shared.objects.number(it))?;
        set_first(to, number.into());
        Ok(())
    }

    fn read(from: &[u64], reader: &Reader<'_>) -> Self {
        reader
            .shared
            .objects
            .object(int_from_bits(first(from)).cast_unsigned())
    }
}

impl private::Value for String {
    const TYPE: Type = Type::String;

    fn bytes(&self) -> usize {
        bytes_for(self.len())
    }

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        let mut text = self.into_bytes();
        text.shrink_to_fit();
        let number = shared.texts.add(text);
        set_first(to, number.map_err(|_| CallErrorKind::TooMuchMemory)?.into());
        Ok(())
    }

    fn read(from: &[u64], reader: &Reader<'_>) -> Self {
        let number = int_from_bits(first(from)).cast_unsigned();
        reader.copy(reader.shared.texts.get(number)).into_owned()
    }
}

impl private::Value for Name {
    const TYPE: Type = Type::Name;

    fn bytes(&self) -> usize {
        names::bytes_for(self)
    }

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        let number = shared.names.number(&self);
        set_first(to, number.map_err(|_| CallErrorKind::TooMuchMemory)?.into());
        Ok(())
    }

    fn read(from: &[u64], reader: &Reader<'_>) -> Self {
        let number = int_from_bits(first(from)).cast_unsigned();
        Self::new(&reader.copy(reader.shared.names.get(number)))
    }
}

macro_rules! vectors {
    ($($width:literal $kind:ident),*) => {
        $(
            impl private::Value for [f64; $width] {
                const TYPE: Type = Type::$kind;

                fn write(self, to: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
                    to.iter_mut().zip(self).for_each(|(to, it)| *to = it.to_bits());
                    Ok(())
                }

                fn read(from: &[u64], _: &Reader<'_>) -> Self {
                    let bits = from.first_chunk().copied().unwrap_or([0; $width]);
                    bits.map(f64::from_bits)
                }
            }

            impl Returned for [f64; $width] {}
        )*
    };
}

vectors!(2 Vector2, 3 Vector3, 4 Vector4);

impl private::Value for Quat {
    const TYPE: Type = Type::Quat;

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        let Self { x, y, z, w } = self;
        private::Value::write([x, y, z, w], to, shared)
    }

    fn read(from: &[u64], reader: &Reader<'_>) -> Self {
        let [x, y, z, w] = private::Value::read(from, reader);
        Self { x, y, z, w }
    }
}

impl<T: private::Value> Value for T {}

impl<T: Value> private::Parameter for T {
    const TYPE: Parameter = Parameter::of(T::TYPE);

    fn take(values: &mut private::Values<'_>) -> Self {
        let reader = values.reader;
        Self::read(values.take(T::TYPE.width()), &reader)
    }
}

impl Returned for Option<Object> {}
impl Returned for i32 {}
impl Returned for u32 {}
impl Returned for f64 {}
impl Returned for bool {}
impl Returned for Quat {}
impl Returned for Name {}
impl Returned for String {}

impl<T: private::Value> private::Returned for T {
    const TYPES: &'static [Type] = &[T::TYPE];

    fn bytes(&self) -> usize {
        private::Value::bytes(self)
    }

    fn read(from: &[u64], reader: &Reader<'_>) -> Self {
        T::read(from, reader)
    }

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        private::Value::write(self, to, shared)
    }
}

impl Returned for () {}

impl private::Returned for () {
    const TYPES: &'static [Type] = &[];

    fn read(_: &[u64], _: &Reader<'_>) -> Self {}

    fn write(self, _: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        Ok(())
    }
}

impl Arguments for () {}

impl private::Arguments for () {
    const TYPES: &'static [Type] = &[];

    fn write(self, _: &mut [u64], _: &mut Shared) -> Result<(), CallErrorKind> {
        Ok(())
    }
}

impl Parameters for () {}

impl private::Parameters for () {
    const TYPES: &'static [Parameter] = &[];

    fn take(_: &mut private::Values<'_>) -> Self {}
}

macro_rules! arguments {
    ($($name:ident $value:ident),*) => {
        impl<$($name: Value),*> Arguments for ($($name,)*) {}

        impl<$($name: Value),*> private::Arguments for ($($name,)*) {
            const TYPES: &'static [Type] = &[$($name::TYPE),*];

            fn bytes(&self) -> usize {
                let ($($value,)*) = self;
                0_usize$(.saturating_add($value.bytes()))*
            }

            fn write(self, mut to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
                let ($($value,)*) = self;
                $($value.write(next_mut(&mut to, $name::TYPE.width()), shared)?;)*
                Ok(())
            }
        }

        impl<$($name: private::Parameter),*> Parameters for ($($name,)*) {}

        impl<$($name: private::Parameter),*> private::Parameters for ($($name,)*) {
            const TYPES: &'static [Parameter] = &[$($name::TYPE),*];

            fn take(values: &mut private::Values<'_>) -> Self {
                ($($name::take(values),)*)
            }
        }
    };
}

arguments!(A a);
arguments!(A a, B b);
arguments!(A a, B b, C c);
arguments!(A a, B b, C c, D d);
arguments!(A a, B b, C c, D d, E e);
arguments!(A a, B b, C c, D d, E e, F f);
arguments!(A a, B b, C c, D d, E e, F f, G g);
arguments!(A a, B b, C c, D d, E e, F f, G g, H h);

macro_rules! returned {
    ($($name:ident $value:ident),*) => {
        impl<$($name: Value),*> Returned for ($($name,)*) {}

        impl<$($name: Value),*> private::Returned for ($($name,)*) {
            const TYPES: &'static [Type] = &[$($name::TYPE),*];

            fn bytes(&self) -> usize {
                let ($($value,)*) = self;
                0_usize$(.saturating_add($value.bytes()))*
            }

            fn read(mut from: &[u64], reader: &Reader<'_>) -> Self {
                ($($name::read(next(&mut from, $name::TYPE.width()), reader),)*)
            }

            fn write(self, mut to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
                let ($($value,)*) = self;
                $($value.write(next_mut(&mut to, $name::TYPE.width()), shared)?;)*
                Ok(())
            }
        }
    };
}

returned!(A a, B b);
returned!(A a, B b, C c);
returned!(A a, B b, C c, D d);
returned!(A a, B b, C c, D d, E e);
returned!(A a, B b, C c, D d, E e, F f);
returned!(A a, B b, C c, D d, E e, F f, G g);
returned!(A a, B b, C c, D d, E e, F f, G g, H h);
