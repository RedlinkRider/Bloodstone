//! Calling script functions with words, as typed in a console.

use std::fmt::{self, Debug, Formatter};

use super::convert::Quat;
use super::convert::private::{Reader, Value};
use super::names::Name;
use super::program::{FindError, FindErrorKind, FunctionInfo, Program, described};
use super::run::Shared;
use super::session::{CallError, CallErrorKind, Session};
use crate::bytecode::Function;
use crate::error::quoted;
use crate::escape::escaped;
use crate::types::{FunctionId, Parameter, Signature, Type};

/// A script function that can be called with words, found by [`Program::command`].
///
/// This suits the console of a game, where the player types the arguments. Apart from
/// that, a [`FunctionHandle`](crate::FunctionHandle) is faster and lets Rust check the
/// types.
///
/// ```
/// use bloodstone::{Limits, Natives, Package, Program, Session};
///
/// let script = "class Talk {
///     static string Greet(string who, int times) {
///         string line;
///         while (times-- > 0) line = line .. \"Hello, \" .. who .. \"! \";
///         return line;
///     }
/// }";
/// let program = Program::load(&[Package::new("talk.zs", script)])?;
/// let greet = program.command("Talk", "Greet")?;
/// let mut session = Session::start(&program, &Natives::new(), Limits::default())?;
///
/// let shown = session.run_command(&greet, &["Ann", "2"], &mut ())?;
/// assert_eq!(shown.as_deref(), Some("Hello, Ann! Hello, Ann! "));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone)]
pub struct Command {
    program: Program,
    id: FunctionId,
}

impl Program {
    /// Finds a function that can be called with words: a `static` one that takes only
    /// numbers, `bool`, `string` and `name`, and gives no object.
    ///
    /// # Errors
    ///
    /// Fails if there is no such function, or if it is another kind.
    pub fn command(&self, class: &str, name: &str) -> Result<Command, FindError> {
        let (id, function) = self.find_script_function(class, name)?;
        if !is_command(function) {
            let full_name = function.full_name();
            let declared = described(&self.loaded().bytecode, &function.signature);
            let message = format!(
                "`{full_name}` is declared as `{declared}`, but only a `static` function \
                 with numbers, texts and names can be called with words"
            );
            return Err(FindError::new(FindErrorKind::OtherTypes, message));
        }
        Ok(Command {
            program: self.clone(),
            id,
        })
    }

    /// All functions that [`command`](Self::command) finds, in the order of the
    /// scripts.
    pub fn commands(&self) -> impl Iterator<Item = FunctionInfo<'_>> {
        self.functions().filter(|it| is_command(it.function))
    }
}

fn is_command(function: &Function) -> bool {
    let Signature {
        parameters,
        results,
        ..
    } = &function.signature;
    // This also rules out a method, which starts with its object.
    let is_typed = |it: &Parameter| {
        let is_known = matches!(
            it.needed,
            Type::Int | Type::Uint | Type::Double | Type::Bool | Type::String | Type::Name
        );
        is_known && !it.is_out
    };
    let is_shown = |it: &Type| {
        !matches!(
            it,
            Type::Object(_) | Type::Struct(_) | Type::Array(_) | Type::Null
        )
    };
    !function.is_native() && parameters.iter().all(is_typed) && results.iter().all(is_shown)
}

impl<H> Session<H> {
    /// Calls a script function with one word for each of its parameters, and gives
    /// its result as text, or nothing if it is `void`.
    ///
    /// Whole numbers are written like `-5`, others like `0.5`, and a `bool` is `true`,
    /// `false`, `1` or `0`. Several results have commas between them. Control characters
    /// in the result are replaced, except for the ends of lines, so that showing it in a
    /// terminal is harmless.
    ///
    /// # Errors
    ///
    /// Fails like [`call`](Self::call), and with [`CallErrorKind::WrongWords`] if there
    /// are too few or too many words, or if one does not fit its parameter.
    pub fn run_command(
        &mut self,
        command: &Command,
        words: &[&str],
        host: &mut H,
    ) -> Result<Option<String>, CallError> {
        let bytecode = &command.program.loaded().bytecode;
        let Some(function) = bytecode.function(command.id) else {
            return Err(CallError::of(CallErrorKind::Internal));
        };
        let Signature {
            parameters,
            results,
            ..
        } = &function.signature;
        let typed = typed(parameters, words).map_err(|problem| {
            let name = function.full_name();
            CallError::wrong_words(&format!("`{name}` {problem}"))
        })?;
        let bytes = typed.iter().map(Word::bytes);
        let bytes = bytes.fold(0, usize::saturating_add);
        let write = |mut to: &mut [u64], shared: &mut Shared| {
            for word in typed {
                // Each of these types takes one register.
                let Some((register, rest)) = to.split_first_mut() else {
                    return Err(CallErrorKind::Internal);
                };
                word.write(std::slice::from_mut(register), shared)?;
                to = rest;
            }
            Ok(())
        };
        let read = |mut from: &[u64], reader: &Reader<'_>| {
            let mut shown = Vec::new();
            for result in results {
                let (bits, rest) = from.split_at_checked(result.width()).unwrap_or_default();
                shown.push(text_of(*result, bits, reader));
                from = rest;
            }
            (!shown.is_empty()).then(|| shown.join(", "))
        };
        let mut call = self.start_call(host);
        call.call_function(&command.program, command.id, bytes, write, read)
    }
}

impl Debug for Command {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let function = self.program.loaded().bytecode.function(self.id);
        let name = function.map(Function::full_name).unwrap_or_default();
        formatter.debug_tuple("Command").field(&name).finish()
    }
}

/// A word as a value of the parameter that it is for.
enum Word {
    Int(i32),
    Uint(u32),
    Double(f64),
    Bool(bool),
    Text(String),
    Name(Name),
}

/// The values for all parameters, or what is wrong.
fn typed(parameters: &[Parameter], words: &[&str]) -> Result<Vec<Word>, String> {
    if parameters.len() != words.len() {
        let (needed, found) = (parameters.len(), words.len());
        let plural = if needed == 1 { "" } else { "s" };
        return Err(format!("takes {needed} argument{plural}, found {found}"));
    }
    let typed = parameters.iter().zip(words).map(|(parameter, word)| {
        let (value, expected) = match parameter.needed {
            Type::Int => (word.parse().ok().map(Word::Int), "an `int`"),
            Type::Uint => (word.parse().ok().map(Word::Uint), "a `uint`"),
            Type::Double => {
                let number = word.parse().ok().filter(|it: &f64| it.is_finite());
                (number.map(Word::Double), "a `double`")
            }
            Type::Bool => {
                let value = match *word {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => None,
                };
                (value.map(Word::Bool), "a `bool`")
            }
            Type::Name => (Some(Word::Name(Name::new(word))), "a `name`"),
            _ => (Some(Word::Text((*word).to_owned())), "a `string`"),
        };
        value.ok_or_else(|| format!("needs {expected}, but {} is none", quoted(word)))
    });
    typed.collect()
}

impl Word {
    fn bytes(&self) -> usize {
        match self {
            Self::Text(text) => text.bytes(),
            Self::Name(name) => name.bytes(),
            _ => 0,
        }
    }

    fn write(self, to: &mut [u64], shared: &mut Shared) -> Result<(), CallErrorKind> {
        match self {
            Self::Int(number) => number.write(to, shared),
            Self::Uint(number) => number.write(to, shared),
            Self::Double(number) => number.write(to, shared),
            Self::Bool(value) => value.write(to, shared),
            Self::Text(text) => text.write(to, shared),
            Self::Name(name) => name.write(to, shared),
        }
    }
}

/// A result of this type, fit for a terminal.
fn text_of(result: Type, bits: &[u64], reader: &Reader<'_>) -> String {
    let harmless = |text: &str| {
        let lines = text.split('\n').map(|it| escaped(it.chars()));
        lines.collect::<Vec<_>>().join("\n")
    };
    let numbers = |numbers: &[f64]| {
        let numbers: Vec<_> = numbers.iter().map(f64::to_string).collect();
        format!("({})", numbers.join(", "))
    };
    match result {
        Type::Int => i32::read(bits, reader).to_string(),
        Type::Uint => u32::read(bits, reader).to_string(),
        Type::Double => f64::read(bits, reader).to_string(),
        Type::Bool => bool::read(bits, reader).to_string(),
        Type::String => harmless(&String::read(bits, reader)),
        Type::Name => harmless(Name::read(bits, reader).as_str()),
        Type::Vector2 => numbers(&<[f64; 2]>::read(bits, reader)),
        Type::Vector3 => numbers(&<[f64; 3]>::read(bits, reader)),
        Type::Vector4 => numbers(&<[f64; 4]>::read(bits, reader)),
        Type::Quat => {
            let Quat { x, y, z, w } = Quat::read(bits, reader);
            numbers(&[x, y, z, w])
        }
        // None of these is a command.
        Type::Object(_) | Type::Struct(_) | Type::Array(_) | Type::Null => String::new(),
    }
}
