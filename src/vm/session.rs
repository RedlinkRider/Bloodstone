//! Calling script functions, within limits.

use std::error::Error;
use std::fmt::{self, Display, Formatter};

use super::convert::{Arguments, Returned};
use super::program::{FunctionHandle, Program};
use super::run::{Failure, Machine, Stop};
use crate::error::shown_place;

/// The scripts of one running game.
#[derive(Debug)]
pub struct Session {
    program: Program,
    limits: Limits,
    machine: Machine,
}

impl Session {
    /// Starts a session of a program.
    #[must_use]
    pub fn start(program: &Program, limits: Limits) -> Self {
        Self {
            program: program.clone(),
            limits,
            machine: Machine::default(),
        }
    }

    /// Calls a script function and returns its result.
    ///
    /// # Errors
    ///
    /// Fails if the call exceeds the [limits](Limits), calls a `native`
    /// function, which is not supported yet, or if the function belongs to
    /// another program. The session can be used again after that.
    pub fn call<A: Arguments, R: Returned>(
        &mut self,
        function: &FunctionHandle<A, R>,
        arguments: A,
    ) -> Result<R, CallError> {
        if !self.program.is(&function.program) {
            return Err(CallError {
                kind: CallErrorKind::OtherProgram,
                trace: Vec::new(),
                left_out: 0,
            });
        }
        self.machine.instructions_left = self.limits.instructions;
        self.machine.max_depth = self.limits.nested_calls;
        self.machine.max_memory = self.limits.memory;
        let bytecode = &self.program.loaded().bytecode;
        let bits = arguments.to_bits();
        let result = self.machine.call(bytecode, function.id, bits.as_ref());
        result
            .map(R::from_bits)
            .map_err(|failure| self.error(&failure))
    }

    fn error(&self, failure: &Failure) -> CallError {
        let loaded = self.program.loaded();
        let places = failure.running.iter().filter_map(|&(id, instruction)| {
            let function = loaded.bytecode.function(id)?;
            let span = function.code.as_ref()?.spans.get(instruction).copied();
            let (file, line) = loaded.sources.locate(span.unwrap_or_default());
            Some(CallPlace {
                function: function.full_name(),
                file: file.to_owned(),
                line,
            })
        });
        CallError {
            kind: match failure.stop {
                Stop::Instructions => CallErrorKind::TooManyInstructions,
                Stop::Depth => CallErrorKind::TooManyNestedCalls,
                Stop::Memory => CallErrorKind::TooMuchMemory,
                Stop::Native(_) => CallErrorKind::NativeUnsupported,
                Stop::Broken => CallErrorKind::Internal,
            },
            trace: places.collect(),
            left_out: failure.left_out,
        }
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

    /// How many bytes the values of all running functions may take. The
    /// default is 64 MiB. Nothing runs with less than 2 KiB.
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
            memory: 64 * 1024 * 1024,
        }
    }
}

/// Why a call ended without a result.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct CallError {
    kind: CallErrorKind,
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
    /// The values of the functions took more memory than the [limits](Limits)
    /// allow.
    TooMuchMemory,
    /// The script called a `native` function, which is not supported yet.
    NativeUnsupported,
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
            CallErrorKind::TooMuchMemory => "the call needs too much memory",
            CallErrorKind::NativeUnsupported => "calling a `native` function is not supported yet",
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
