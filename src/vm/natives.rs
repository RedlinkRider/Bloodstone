//! Functions that the host offers to scripts.

use std::cell::Cell;
use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::sync::Arc;

use super::convert::private::{Reader, Values};
use super::convert::{Arguments, Parameters, Returned, native_signature};
use super::objects::Object;
use super::out::NativeCall;
use super::program::{FunctionHandle, Loaded, Program, described};
use super::run::{Linked, Machine, Shared};
use super::session::{CallError, CallErrorKind};
use crate::error::{Errors, LoadError, ScriptError};
use crate::types::{FunctionId, Signature};

/// The functions that a host offers under the names that scripts declare as
/// `native`. `H` is the host's own data, which it lends for each call.
///
/// Each function is a door for the scripts of strangers. Bloodstone checks the
/// types of what comes through it, but the host has to check the values.
///
/// ```
/// use bloodstone::{Call, Limits, Natives, Package, Program, Session};
///
/// struct Game {
///     health: i32,
/// }
///
/// let script = "class Rules {
///     native static void Hurt(int amount);
///     static void Attack(int damage, int armor) { Hurt(damage - armor); }
/// }";
/// let program = Program::load(&[Package::new("rules.zs", script)])?;
/// let attack = program.function::<(i32, i32), ()>("Rules", "Attack")?;
///
/// let mut natives = Natives::new();
/// natives.add("Rules", "Hurt", |call: &mut Call<Game>, amount: i32| {
///     let game = call.host();
///     game.health = game.health.saturating_sub(amount);
///     Ok(())
/// });
///
/// let mut game = Game { health: 100 };
/// let mut session = Session::start(&program, &natives, Limits::default())?;
/// session.call(&attack, (40, 15), &mut game)?;
/// assert_eq!(game.health, 75);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct Natives<H> {
    offers: Vec<Offer<H>>,
}

struct Offer<H> {
    class: String,
    name: String,
    signature: Signature,
    run: Run<H>,
}

/// A native function without its Rust types. Its arguments stand where the registers
/// of the next script function start, and it leaves its results there.
pub(super) type Run<H> = Arc<dyn Fn(&mut Call<'_, H>) -> Result<(), CallError> + Send + Sync>;

impl<H> Natives<H> {
    /// Creates an empty list, for scripts that declare nothing `native`.
    #[must_use]
    pub const fn new() -> Self {
        Self { offers: Vec::new() }
    }

    /// Offers a function to the class and name that a script declares.
    ///
    /// It takes the [`Call`] and up to eight arguments, whose types have to be
    /// written out in a closure, and returns `Ok` with its result. With an
    /// error made by [`CallError::new`], it ends the whole call.
    ///
    /// Names are the same in any case. A later function replaces an earlier one
    /// of the same name. One that no script declares as `native` is not used.
    pub fn add<A: Parameters, R: Returned>(
        &mut self,
        class: &str,
        name: &str,
        function: impl NativeFunction<H, A, R>,
    ) -> &mut Self {
        self.offer(class, name, function, false)
    }

    /// Offers a function that takes a format and its values, like
    /// `String.Format`. A script declares it as `vararg`, with a `string` and `...` at
    /// the end.
    ///
    /// The last argument is the text with the values filled in. Apart from that, this
    /// is the same as [`add`](Self::add), which does not accept such a function.
    ///
    /// ```
    /// use bloodstone::{Call, Limits, Natives, Package, Program, Session};
    ///
    /// let script = "class Rules {
    ///     native static vararg void Log(string format, ...);
    ///     static void Hurt(name who, int amount) { Log(\"%s loses %d\", who, amount); }
    /// }";
    /// let program = Program::load(&[Package::new("rules.zs", script)])?;
    /// let hurt = program.function::<(bloodstone::Name, i32), ()>("Rules", "Hurt")?;
    ///
    /// let mut natives = Natives::new();
    /// natives.add_with_format("Rules", "Log", |call: &mut Call<Vec<String>>, line: String| {
    ///     call.host().push(line);
    ///     Ok(())
    /// });
    ///
    /// let mut log = Vec::new();
    /// let mut session = Session::start(&program, &natives, Limits::default())?;
    /// session.call(&hurt, ("Imp".into(), 15), &mut log)?;
    /// assert_eq!(log, ["Imp loses 15"]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn add_with_format<A: Parameters, R: Returned>(
        &mut self,
        class: &str,
        name: &str,
        function: impl NativeFunction<H, A, R>,
    ) -> &mut Self {
        self.offer(class, name, function, true)
    }

    fn offer<A: Parameters, R: Returned>(
        &mut self,
        class: &str,
        name: &str,
        function: impl NativeFunction<H, A, R>,
        has_format: bool,
    ) -> &mut Self {
        self.offers.push(Offer {
            class: class.to_owned(),
            name: name.to_owned(),
            signature: native_signature::<A, R>(has_format),
            run: Arc::new(move |call| {
                let (registers, shared) = call.machine.registers_from(call.base);
                // All are taken before the host runs, which may change the registers.
                let arguments = A::take(&mut Values {
                    registers,
                    taken: 0,
                    reader: Reader {
                        shared,
                        copied: &call.copied,
                    },
                    call: call.native,
                });
                let results = function.run(call, arguments)?;
                call.make_room(results.bytes())?;
                let (registers, shared) = call.machine.registers_from(call.base);
                results.write(registers, shared).map_err(CallError::of)
            }),
        });
        self
    }

    /// Finds what the host offers for each `native` function. The result has a
    /// place for every function of the program.
    pub(super) fn link(&self, program: &Loaded) -> Result<Vec<Option<Run<H>>>, LinkError> {
        let functions = &program.bytecode.functions;
        let mut offers: Vec<Option<&Offer<H>>> = functions.iter().map(|_| None).collect();
        for offer in &self.offers {
            let class = program.index.find_class(&offer.class);
            let id = class.and_then(|it| program.index.find_function(it, &offer.name));
            if let Some(place) = id.and_then(|id| offers.get_mut(id.index())) {
                *place = Some(offer);
            }
        }
        let mut errors = Errors::default();
        let linked = functions.iter().zip(offers).map(|(function, offer)| {
            if !function.is_native() {
                return None;
            }
            let name = function.full_name();
            let declared = described(&program.bytecode, &function.signature);
            let problem = match offer {
                Some(offer) if offer.signature.fits(&function.signature) => {
                    return Some(offer.run.clone());
                }
                Some(offer) => {
                    let offered = described(&program.bytecode, &offer.signature);
                    let offered = format!("but the host offers `{offered}`");
                    let is_plain = function.signature.has_format && !offer.signature.has_format;
                    let hint = if is_plain {
                        ", without `add_with_format`"
                    } else {
                        ""
                    };
                    format!("`{name}` is declared as `{declared}`, {offered}{hint}")
                }
                None => format!("the host does not offer the `native` function `{name}`"),
            };
            errors.report(function.span, problem);
            None
        });
        let linked = linked.collect();
        errors.finish(&program.sources).map_err(LinkError)?;
        Ok(linked)
    }
}

impl<H> Default for Natives<H> {
    fn default() -> Self {
        Self::new()
    }
}

impl<H> Debug for Natives<H> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let offers = self.offers.iter();
        let names = offers.map(|it| format!("{}.{}", it.class, it.name));
        formatter.debug_list().entries(names).finish()
    }
}

/// What a native function gets besides its arguments.
pub struct Call<'a, H> {
    pub(super) machine: &'a mut Machine,
    pub(super) linked: Linked<'a, H>,
    /// Where the registers of the next script function start.
    pub(super) base: usize,
    pub(super) host: &'a mut H,
    /// Missing for a call that the host makes from outside.
    pub(super) native: Option<NativeCall>,
    /// How many bytes of text the host has copied, which count as instructions.
    pub(super) copied: Cell<usize>,
}

impl<H> Call<'_, H> {
    /// The data that the host lent to [`Session::call`](crate::Session::call).
    pub const fn host(&mut self) -> &mut H {
        self.host
    }

    /// Keeps an object, like [`Session::keep`](crate::Session::keep).
    ///
    /// # Errors
    ///
    /// Fails if the object belongs to another session.
    pub fn keep(&mut self, object: Option<Object>) -> Result<(), CallError> {
        let kept = object.map_or(Ok(()), |it| self.machine.objects_mut().keep(it));
        kept.map_err(CallError::of)
    }

    /// Releases an object, like [`Session::release`](crate::Session::release).
    ///
    /// # Errors
    ///
    /// Fails if the object belongs to another session.
    pub fn release(&mut self, object: Option<Object>) -> Result<(), CallError> {
        let released = object.map_or(Ok(()), |it| self.machine.objects_mut().release(it));
        released.map_err(CallError::of)
    }

    /// Calls a script function before the native function returns. The scripts
    /// get access to the same host, so read its data again afterwards.
    ///
    /// The [limits](crate::Limits) count everything within the outermost call
    /// together.
    ///
    /// ```
    /// use bloodstone::{Call, FunctionHandle, Natives};
    ///
    /// struct Game {
    ///     health: i32,
    ///     on_death: FunctionHandle<(), ()>,
    /// }
    ///
    /// let mut natives = Natives::new();
    /// natives.add("Rules", "Hurt", |call: &mut Call<Game>, amount: i32| {
    ///     let game = call.host();
    ///     game.health = game.health.saturating_sub(amount);
    ///     if game.health <= 0 {
    ///         let on_death = game.on_death.clone();
    ///         call.call(&on_death, ())?;
    ///     }
    ///     Ok(())
    /// });
    /// ```
    ///
    /// # Errors
    ///
    /// Fails like [`Session::call`](crate::Session::call). The native function
    /// can pass the error on with `?`, or go on without the result.
    pub fn call<A: Arguments, R: Returned>(
        &mut self,
        function: &FunctionHandle<A, R>,
        arguments: A,
    ) -> Result<R, CallError> {
        let bytes = arguments.bytes();
        let write = |to: &mut [u64], shared: &mut Shared| arguments.write(to, shared);
        self.call_function(&function.program, function.id, bytes, write, R::read)
    }

    /// The same for a function whose types are known only while running. Its
    /// arguments need so many bytes of memory, and have to fit.
    pub(super) fn call_function<R>(
        &mut self,
        of: &Program,
        id: FunctionId,
        bytes: usize,
        write: impl FnOnce(&mut [u64], &mut Shared) -> Result<(), CallErrorKind>,
        read: impl FnOnce(&[u64], &Reader<'_>) -> R,
    ) -> Result<R, CallError> {
        let program = self.linked.program;
        if !program.is(of) {
            return Err(CallError::of(CallErrorKind::OtherProgram));
        }
        let base = self.base;
        let machine = &mut self.machine;
        let bytecode = &program.loaded().bytecode;
        let located = |failure| CallError::located(program.loaded(), failure);
        machine.make_room(bytecode, base, bytes).map_err(located)?;
        let (registers, shared) = machine.registers_from(base);
        write(registers, shared).map_err(CallError::of)?;
        let signature = bytecode.function(id).map(|it| &it.signature);
        let types = signature.map_or(&[][..], |it| &it.parameters);
        let types = types.iter().map(|it| it.needed);
        machine
            .expect(bytecode, types, base)
            .map_err(CallError::of)?;
        let result = machine.call(self.linked, id, base, self.host);
        result.map_err(located)?;
        let (registers, shared) = machine.registers_from(base);
        let reader = Reader {
            shared,
            copied: &self.copied,
        };
        Ok(read(registers, &reader))
    }

    /// Makes sure that the host can pass so many bytes of text at once.
    pub(super) fn make_room(&mut self, bytes: usize) -> Result<(), CallError> {
        let loaded = self.linked.program.loaded();
        let room = self.machine.make_room(&loaded.bytecode, self.base, bytes);
        room.map_err(|failure| CallError::located(loaded, failure))
    }
}

impl<H> Debug for Call<'_, H> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Call").finish_non_exhaustive()
    }
}

/// A Rust function or closure that [`Natives::add`] accepts:
/// `Fn(&mut Call<H>, …) -> Result<R, CallError>`, with the arguments `A` one by
/// one.
///
/// It can be called again while it runs, so whatever it changes belongs into
/// the host's data `H`. Only Bloodstone can implement this trait.
pub trait NativeFunction<H, A, R>: private::NativeFunction<H, A, R> {}

mod private {
    use super::{Call, CallError};

    pub trait NativeFunction<H, A, R>: Send + Sync + 'static {
        fn run(&self, call: &mut Call<'_, H>, arguments: A) -> Result<R, CallError>;
    }
}

macro_rules! native_function {
    ($($name:ident $value:ident),*) => {
        impl<H, R, $($name,)* F> NativeFunction<H, ($($name,)*), R> for F
        where
            F: Fn(&mut Call<'_, H>, $($name),*) -> Result<R, CallError> + Send + Sync + 'static,
        {
        }

        impl<H, R, $($name,)* F> private::NativeFunction<H, ($($name,)*), R> for F
        where
            F: Fn(&mut Call<'_, H>, $($name),*) -> Result<R, CallError> + Send + Sync + 'static,
        {
            fn run(
                &self,
                call: &mut Call<'_, H>,
                ($($value,)*): ($($name,)*),
            ) -> Result<R, CallError> {
                self(call, $($value),*)
            }
        }
    };
}

native_function!();
native_function!(A a);
native_function!(A a, B b);
native_function!(A a, B b, C c);
native_function!(A a, B b, C c, D d);
native_function!(A a, B b, C c, D d, E e);
native_function!(A a, B b, C c, D d, E e, G g);
native_function!(A a, B b, C c, D d, E e, G g, I i);
native_function!(A a, B b, C c, D d, E e, G g, I i, J j);

/// Why a session could not start: every `native` function that the host does
/// not offer, or offers with other types.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct LinkError(LoadError);

impl LinkError {
    /// The errors at the declarations in the scripts, of which there is at
    /// least one. Only the first 100 found are kept.
    #[must_use]
    pub fn errors(&self) -> &[ScriptError] {
        self.0.errors()
    }

    /// How many more errors were found than [`errors`](Self::errors) holds.
    #[must_use]
    pub const fn left_out(&self) -> usize {
        self.0.left_out()
    }
}

impl Display for LinkError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(&self.0, formatter)
    }
}

impl Error for LinkError {}
