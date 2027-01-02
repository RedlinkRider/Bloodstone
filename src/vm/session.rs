//! Calling script functions, within limits.

use std::cell::Cell;
use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};

use super::arrays::Arrays;
use super::convert::{Arguments, Returned};
use super::names::SessionNames;
use super::natives::{Call, LinkError, Natives, Run};
use super::objects::Object;
use super::program::{FunctionHandle, Loaded, Program};
use super::run::{Failure, Linked, MAX_TRACED, Machine, Stop};
use super::texts::Texts;
use crate::error::shown_place;
use crate::escape::escaped;
use crate::resolve::ROOT;

/// The scripts of one running game. `H` is the host's own data, which its
/// [native functions](Natives) use.
pub struct Session<H> {
    program: Program,
    natives: Vec<Option<Run<H>>>,
    limits: Limits,
    machine: Machine,
}

impl<H> Session<H> {
    /// Starts a session of a program with the functions that the host offers.
    ///
    /// # Errors
    ///
    /// Reports every function that the program declares as `native` and the
    /// host does not offer, or offers with other types.
    pub fn start(
        program: &Program,
        natives: &Natives<H>,
        limits: Limits,
    ) -> Result<Self, LinkError> {
        let bytecode = &program.loaded().bytecode;
        let texts = Texts::new(bytecode.texts.clone());
        let arrays = Arrays::new(bytecode.layouts.clone());
        let names = SessionNames::new(bytecode.names.clone());
        Ok(Self {
            program: program.clone(),
            natives: natives.link(program.loaded())?,
            limits,
            machine: Machine::new(texts, arrays, names),
        })
    }

    /// Calls a script function and returns its result. Functions of the host
    /// that it calls get access to `host`.
    ///
    /// The first argument of a method is the object that it belongs to. If the
    /// method is `virtual`, the class of the object decides which one runs.
    ///
    /// # Errors
    ///
    /// Fails if the call exceeds the [limits](Limits), if a function of the
    /// host gives an error, or if the function belongs to another program. The
    /// session can be used again after that. What the call changed before it
    /// failed stays changed.
    pub fn call<A: Arguments, R: Returned>(
        &mut self,
        function: &FunctionHandle<A, R>,
        arguments: A,
        host: &mut H,
    ) -> Result<R, CallError> {
        self.start_call(host).call(function, arguments)
    }

    /// Gets ready for a call from outside, which may use all that the limits allow.
    pub(super) fn start_call<'a>(&'a mut self, host: &'a mut H) -> Call<'a, H> {
        self.machine.clear();
        self.machine.shared.instructions_left = self.limits.instructions;
        self.machine.max_depth = self.limits.nested_calls;
        self.machine.max_host_depth = self.limits.nested_host_calls;
        self.machine.shared.max_memory = self.limits.memory;
        Call {
            machine: &mut self.machine,
            linked: Linked {
                program: &self.program,
                natives: &self.natives,
            },
            base: 0,
            host,
            native: None,
            copied: Cell::new(0),
        }
    }

    /// Keeps an object, and with it all objects that its fields refer to, until
    /// it is [released](Self::release) as often. Anything else is gone once
    /// [`collect`](Self::collect) finds it. `None` changes nothing, and neither
    /// does an object that is gone already.
    ///
    /// # Errors
    ///
    /// Fails if the object belongs to another session.
    pub fn keep(&mut self, object: Option<Object>) -> Result<(), CallError> {
        let kept = object.map_or(Ok(()), |it| self.machine.objects_mut().keep(it));
        kept.map_err(CallError::of)
    }

    /// Takes back one [`keep`](Self::keep). `None` and an object that is not kept
    /// change nothing.
    ///
    /// # Errors
    ///
    /// Fails if the object belongs to another session.
    pub fn release(&mut self, object: Option<Object>) -> Result<(), CallError> {
        let released = object.map_or(Ok(()), |it| self.machine.objects_mut().release(it));
        released.map_err(CallError::of)
    }

    /// Destroys the objects that nothing needs any more, and frees the memory of
    /// those destroyed before, and of text.
    ///
    /// Call this regularly, for example once for each frame of the game. It does
    /// nothing until scripts have created about as much as is in use. Without it,
    /// scripts that create objects run out of memory at some point. An object is
    /// needed if the host [keeps](Self::keep) it, or if a field of one that is
    /// needed refers to it.
    ///
    /// Each object is destroyed as with `Destroy()`, the oldest first. So its
    /// `OnDestroy` can run, which gets access to `host`. Dropping the session
    /// runs none.
    ///
    /// ```
    /// use bloodstone::{Limits, Natives, Object, Package, Program, Session};
    ///
    /// let script = "class Imp { static Imp Spawn() { return new(); } }";
    /// let program = Program::load(&[Package::new("imp.zs", script)])?;
    /// let spawn = program.function::<(), Option<Object>>("Imp", "Spawn")?;
    /// let mut session = Session::start(&program, &Natives::new(), Limits::default())?;
    ///
    /// let imp = session.call(&spawn, (), &mut ())?;
    /// session.keep(imp)?;
    /// for _frame in 0..1000 {
    ///     // The game goes on, and the imp stays.
    ///     session.collect(&mut ())?;
    /// }
    /// session.release(imp)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Fails if an `OnDestroy` fails. That object counts as destroyed anyway,
    /// and the next call goes on with the others. The [limits](Limits) hold for
    /// all of them together.
    pub fn collect(&mut self, host: &mut H) -> Result<(), CallError> {
        let shared = &self.machine.shared;
        let others = shared.texts.bytes() + shared.arrays.bytes();
        // Names are never freed, so they only leave less memory for the rest.
        let memory = self.limits.memory;
        let memory = memory.saturating_sub(self.machine.shared.names.bytes());
        if !self.machine.objects().is_due(others, memory) {
            return Ok(());
        }
        let program = self.program.clone();
        let loaded = program.loaded();
        let shared = &mut self.machine.shared;
        let arrays = &mut shared.arrays;
        let mut dying = shared.objects.sweep(arrays, &loaded.bytecode);
        self.machine.free_unused(&loaded.bytecode, 0);
        let shared = &mut self.machine.shared;
        let numbers = dying.iter().copied();
        let fields = shared
            .objects
            .fields(&loaded.bytecode, numbers, |it| &it.texts);
        // These go together with the objects that die now.
        let unused = fields.map(|it| shared.texts.bytes_of(it)).sum();
        shared.objects.used += shared.texts.bytes().saturating_sub(unused);
        let class = loaded.index.find_class(ROOT);
        let destroy = class.and_then(|it| loaded.index.find_function(it, "Destroy"));
        let Some(destroy) = destroy else {
            return Ok(());
        };
        let Call {
            machine,
            linked,
            host,
            ..
        } = self.start_call(host);
        while let Some(number) = dying.pop() {
            // Nothing happens if another `OnDestroy` has destroyed it since.
            let called = machine.make_room(&loaded.bytecode, 0, 0).and_then(|()| {
                let (registers, _) = machine.registers_from(0);
                registers
                    .iter_mut()
                    .take(1)
                    .for_each(|it| *it = number.into());
                machine.call(linked, destroy, 0, host)
            });
            if let Err(failure) = called {
                let objects = machine.objects_mut();
                objects.set_destroyed(number);
                objects.is_unfinished = true;
                return Err(CallError::located(loaded, failure));
            }
        }
        Ok(())
    }
}

impl<H> Debug for Session<H> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let mut shown = formatter.debug_struct("Session");
        shown.field("limits", &self.limits).finish_non_exhaustive()
    }
}

/// How much a call may use before it ends with an error.
///
/// Scripts of strangers may be faulty or hostile, so there is always a limit.
///
/// ```
/// use bloodstone::Limits;
///
/// let limits = Limits::default().with_instructions(1_000_000).with_nested_calls(500);
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct Limits {
    instructions: u64,
    nested_calls: usize,
    nested_host_calls: usize,
    memory: usize,
}

impl Limits {
    /// How many instructions of the virtual machine one call may run, together
    /// with all calls inside it. The default is 100 million.
    ///
    /// This limits the time, but how long an instruction takes depends on the
    /// computer.
    #[must_use]
    pub const fn with_instructions(self, instructions: u64) -> Self {
        Self {
            instructions,
            ..self
        }
    }

    /// How many functions may be running at the same time, each called by the
    /// one before. The default is 20,000, which UZDoom also manages.
    #[must_use]
    pub const fn with_nested_calls(self, nested_calls: usize) -> Self {
        Self {
            nested_calls,
            ..self
        }
    }

    /// How many functions of the host may be running at the same time, each
    /// called by a script that the one before [called](Call::call). The default
    /// is 100.
    ///
    /// Unlike the calls between scripts, these use the stack of the host. If it
    /// overflows, the whole program ends, so raise this with care.
    #[must_use]
    pub const fn with_nested_host_calls(self, nested_host_calls: usize) -> Self {
        Self {
            nested_host_calls,
            ..self
        }
    }

    /// How many bytes the values of all running functions and the objects, texts and
    /// names of the scripts may take together. The default is 64 MiB. Nothing runs with
    /// less than 2 KiB. Each [`String`] that scripts pass to the host is a copy outside
    /// of this limit.
    ///
    /// Names that scripts make while running are never freed. A session whose scripts
    /// make millions of them has no memory left at some point, and needs a new start.
    #[must_use]
    pub const fn with_memory(self, memory: usize) -> Self {
        Self { memory, ..self }
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            instructions: 100_000_000,
            nested_calls: 20_000,
            nested_host_calls: 100,
            memory: 64 * 1024 * 1024,
        }
    }
}

/// Why a call ended without a result.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallError {
    kind: CallErrorKind,
    /// Only for a wrong format, index or words, or if the host gave the error.
    message: String,
    trace: Vec<CallPlace>,
    left_out: usize,
}

/// The kinds of [`CallError`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum CallErrorKind {
    /// The function belongs to another program than the session.
    OtherProgram,
    /// The call ran as many instructions as the [limits](Limits) allow.
    TooManyInstructions,
    /// More functions called each other than the [limits](Limits) allow.
    TooManyNestedCalls,
    /// More functions of the host called each other through scripts than the
    /// [limits](Limits) allow.
    TooManyNestedHostCalls,
    /// The values of the functions, the objects, the texts, the arrays and the names
    /// took more memory than the [limits](Limits) allow.
    TooMuchMemory,
    /// The script used a variable of `null` instead of an object.
    NullObject,
    /// A script function returned a struct that is one of its own variables, which
    /// end with it.
    OwnStruct,
    /// The host passed an object of another class than the script expects.
    OtherClass,
    /// The host passed an object of another session.
    OtherSession,
    /// A function of the host used an [`Out`](crate::Out) of another call.
    OtherCall,
    /// The script divided a number by 0, or asked what is left of that.
    DivisionByZero,
    /// The script used an index that an array does not have.
    WrongIndex,
    /// The values of a format such as `"%s has %d lives"` are too few or of other
    /// kinds.
    WrongFormat,
    /// The words for a [`Command`](crate::Command) are too few or too many, or one does
    /// not fit its parameter.
    WrongWords,
    /// A function of the host gave an error, made by [`CallError::new`].
    Host,
    /// A fault in Bloodstone.
    Internal,
}

/// Where a function was when a call failed.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallPlace {
    function: String,
    file: String,
    line: usize,
}

impl CallError {
    /// Creates an error for a [native function](Natives) to return, for example
    /// if a script passes an impossible value. The message needs no place: file
    /// and line are added. Control characters in it are replaced.
    #[must_use]
    pub fn new(message: &str) -> Self {
        Self {
            message: escaped(message.chars()),
            ..Self::of(CallErrorKind::Host)
        }
    }

    /// The error for a format that does not fit its values.
    pub(super) fn wrong_format(message: &str) -> Self {
        Self {
            message: escaped(message.chars()),
            ..Self::of(CallErrorKind::WrongFormat)
        }
    }

    /// The error for words that do not fit a command.
    pub(super) fn wrong_words(message: &str) -> Self {
        Self {
            message: message.to_owned(),
            ..Self::of(CallErrorKind::WrongWords)
        }
    }

    pub(super) const fn of(kind: CallErrorKind) -> Self {
        Self {
            kind,
            message: String::new(),
            trace: Vec::new(),
            left_out: 0,
        }
    }

    /// The error for an index that an array does not have.
    pub(super) fn outside(index: i32, size: u32) -> Self {
        let elements = match size {
            0 => "no elements".to_owned(),
            1 => "1 element".to_owned(),
            _ => format!("{size} elements"),
        };
        Self {
            message: format!("the index {index} is outside of an array with {elements}"),
            ..Self::of(CallErrorKind::WrongIndex)
        }
    }

    /// The error for a failure, with the places in the scripts. If the host
    /// passed on the error of a call within, its places come first.
    pub(super) fn located(program: &Loaded, failure: Failure) -> Self {
        let mut error = match failure.stop {
            Stop::Instructions => Self::of(CallErrorKind::TooManyInstructions),
            Stop::Depth => Self::of(CallErrorKind::TooManyNestedCalls),
            Stop::HostDepth => Self::of(CallErrorKind::TooManyNestedHostCalls),
            Stop::Memory => Self::of(CallErrorKind::TooMuchMemory),
            Stop::NullObject => Self::of(CallErrorKind::NullObject),
            Stop::Outside { index, size } => Self::outside(index, size),
            Stop::OwnStruct => Self::of(CallErrorKind::OwnStruct),
            Stop::DivisionByZero => Self::of(CallErrorKind::DivisionByZero),
            Stop::Other(error) => *error,
            Stop::Broken => Self::of(CallErrorKind::Internal),
        };
        let places = failure.running.iter().filter_map(|&(id, instruction)| {
            let function = program.bytecode.function(id)?;
            // Scripts did not write it, so what called it says more.
            if program.sources.is_built_in(function.span) {
                return None;
            }
            let span = function.code.as_ref()?.spans.get(instruction).copied();
            let (file, line) = program.sources.locate(span.unwrap_or_default());
            Some(CallPlace {
                function: function.full_name(),
                file: file.to_owned(),
                line,
            })
        });
        error.trace.extend(places);
        error.left_out += failure.left_out + error.trace.len().saturating_sub(MAX_TRACED);
        error.trace.truncate(MAX_TRACED);
        error
    }

    /// What kind of error it is.
    #[must_use]
    pub const fn kind(&self) -> CallErrorKind {
        self.kind
    }

    /// The functions that were running, starting with the one that failed. Only
    /// the first 100 are kept.
    #[must_use]
    pub fn trace(&self) -> &[CallPlace] {
        &self.trace
    }

    /// How many more functions were running than [`trace`](Self::trace) holds.
    #[must_use]
    pub const fn left_out(&self) -> usize {
        self.left_out
    }
}

impl CallPlace {
    /// The function with its class, such as `Rules.Attack`. Very long names are
    /// shortened.
    #[must_use]
    pub fn function(&self) -> &str {
        &self.function
    }

    /// The name that the host gave the file.
    #[must_use]
    pub fn file(&self) -> &str {
        &self.file
    }

    /// The line, counted from 1.
    #[must_use]
    pub const fn line(&self) -> usize {
        self.line
    }
}

/// Displayed as `rules.zs:8: too many nested calls, in Rules.Attack`.
impl Display for CallError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let message = match self.kind {
            CallErrorKind::OtherProgram => "the function belongs to another program",
            CallErrorKind::TooManyInstructions => "the call takes too long",
            CallErrorKind::TooManyNestedCalls => "too many nested calls",
            CallErrorKind::TooManyNestedHostCalls => "too many nested calls of `native` functions",
            CallErrorKind::TooMuchMemory => "the call needs too much memory",
            CallErrorKind::NullObject => "a script uses an object or argument that is `null`",
            CallErrorKind::OwnStruct => {
                "a function returns a struct that is one of its own variables"
            }
            CallErrorKind::OtherClass => "the host passes an object of a wrong class",
            CallErrorKind::OtherSession => "the host passes an object of another session",
            CallErrorKind::OtherCall => "the host uses an `Out` of another call",
            CallErrorKind::DivisionByZero => "a number is divided by 0",
            CallErrorKind::WrongFormat
            | CallErrorKind::WrongIndex
            | CallErrorKind::WrongWords
            | CallErrorKind::Host => &self.message,
            CallErrorKind::Internal => "a fault in Bloodstone",
        };
        match self.trace.first() {
            Some(CallPlace {
                function,
                file,
                line,
            }) => write!(
                formatter,
                "{}: {message}, in {function}",
                shown_place(file, *line)
            ),
            None => formatter.write_str(message),
        }
    }
}

impl Error for CallError {}
