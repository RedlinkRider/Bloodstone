//! `out` parameters of functions that the host offers.

use std::fmt::{self, Debug, Formatter};
use std::marker::PhantomData;

use super::convert::{Value, private};
use super::natives::Call;
use super::place::Place;
use super::session::{CallError, CallErrorKind};
use crate::types::{FunctionId, MAX_WIDTH, Parameter, Type};

/// An `out` parameter of a [native function](crate::Natives::add): a variable or
/// field of the script that calls it.
///
/// [`Call::get`] reads it and [`Call::set`] sets it at once, as an assignment in a
/// script does. This works until the native function returns, and is an error
/// afterwards, so keeping an `Out` is of no use.
///
/// ```
/// use bloodstone::{Call, Limits, Natives, Out, Package, Program, Session};
///
/// let script = "class Rules {
///     native static bool Trace(int angle, out int distance);
///     static int Look(int angle) {
///         int distance;
///         return Trace(angle, distance) ? distance : -1;
///     }
/// }";
/// let program = Program::load(&[Package::new("rules.zs", script)])?;
/// let look = program.function::<(i32,), i32>("Rules", "Look")?;
///
/// let mut natives = Natives::new();
/// natives.add("Rules", "Trace", |call: &mut Call<Vec<i32>>, angle: i32, distance: Out<i32>| {
///     let index = usize::try_from(angle).ok();
///     let found = index.and_then(|it| call.host().get(it).copied());
///     if let Some(found) = found {
///         call.set(distance, found)?;
///     }
///     Ok(found.is_some())
/// });
///
/// let mut walls = vec![128, 64];
/// let mut session = Session::start(&program, &natives, Limits::default())?;
/// assert_eq!(session.call(&look, (1,), &mut walls)?, 64);
/// assert_eq!(session.call(&look, (2,), &mut walls)?, -1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Out<T> {
    place: Place,
    call: Option<NativeCall>,
    /// Which parameter it is.
    index: usize,
    value: PhantomData<fn() -> T>,
}

/// A call of a native function. No other one is equal, in any session.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NativeCall {
    pub(super) session: u64,
    pub(super) number: u64,
    pub(super) function: FunctionId,
}

impl<T> Out<T> {
    /// Whether the script passed `null`, so that there is nothing to read or set.
    #[must_use]
    pub const fn is_null(&self) -> bool {
        matches!(self.place, Place::Nowhere)
    }
}

// Written out, because deriving them would ask the same of `T`.
impl<T> Clone for Out<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for Out<T> {}

impl<T> Debug for Out<T> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Out").finish_non_exhaustive()
    }
}

impl<T: Value> private::Parameter for Out<T> {
    const TYPE: Parameter = Parameter {
        needed: T::TYPE,
        is_out: true,
    };

    fn take(values: &mut private::Values<'_>) -> Self {
        Self {
            index: values.taken,
            place: Place::from_bits(values.take(1).first().copied().unwrap_or(0)),
            call: values.call,
            value: PhantomData,
        }
    }
}

/// The places of all numbers of the value that a parameter stands for.
fn places<T: Value>(out: Out<T>) -> impl Iterator<Item = Result<Place, CallError>> {
    let place = move |index| out.place.field(index).ok_or(CallErrorKind::Internal);
    let fields = (0..).take(T::TYPE.width());
    fields.map(move |index| place(index).map_err(CallError::of))
}

impl<H> Call<'_, H> {
    /// Reads what an `out` parameter stands for. Like in a script, a destroyed
    /// object is `None`.
    ///
    /// # Errors
    ///
    /// Fails if the script passed `null`, if the parameter belongs to another
    /// call, or if it stands for an element that the array does not have any more.
    pub fn get<T: Value>(&self, out: Out<T>) -> Result<T, CallError> {
        self.check(out)?;
        let mut bits = [0; MAX_WIDTH];
        for (bits, place) in bits.iter_mut().zip(places::<T>(out)) {
            *bits = self.machine.at(place?)?;
        }
        if let (Type::Null, [object, ..]) = (T::TYPE, &mut bits) {
            *object = self.machine.objects().living(*object);
        }
        let reader = private::Reader {
            shared: &self.machine.shared,
            copied: &self.copied,
        };
        Ok(T::read(&bits, &reader))
    }

    /// Sets what an `out` parameter stands for.
    ///
    /// # Errors
    ///
    /// Fails if the script passed `null`, if the parameter belongs to another
    /// call or stands for an element that the array does not have any more, if an
    /// object is of another class or session, or if a text needs more memory than the
    /// [limits](crate::Limits) allow.
    pub fn set<T: Value>(&mut self, out: Out<T>, value: T) -> Result<(), CallError> {
        self.check(out)?;
        let mut bits = [0; MAX_WIDTH];
        self.make_room(value.bytes())?;
        let written = value.write(&mut bits, &mut self.machine.shared);
        written.map_err(CallError::of)?;
        let bytecode = &self.linked.program.loaded().bytecode;
        let declared = self.native.and_then(|it| bytecode.function(it.function));
        let parameter = declared.and_then(|it| it.signature.parameters.get(out.index));
        if let (Some(parameter), [object, ..]) = (parameter, bits) {
            let fits = self
                .machine
                .expect_object(bytecode, parameter.needed, object);
            fits.map_err(CallError::of)?;
        }
        for (bits, place) in bits.into_iter().zip(places::<T>(out)) {
            self.machine.set_at(place?, bits)?;
        }
        Ok(())
    }

    fn check<T>(&self, out: Out<T>) -> Result<(), CallError> {
        if out.call == self.native {
            Ok(())
        } else {
            Err(CallError::of(CallErrorKind::OtherCall))
        }
    }
}
