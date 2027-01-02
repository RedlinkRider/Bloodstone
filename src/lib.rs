//! An implementation of ZScript, the scripting language of the ZDoom family of
//! Doom source ports, for Rust programs.
//!
//! Bloodstone understands only a part of the language so far: functions that
//! calculate with `int`, `uint`, `double` and `bool`, classes with fields,
//! methods, inheritance and virtual functions, structs, `out` parameters, vectors
//! with the functions of mathematics, text and names. There are no arrays and no
//! actors yet.
//!
//! Scripts can call functions that the game offers as [`Natives`], and an
//! [`Object`] stands for an object of a script in the game.
//!
//! ```
//! use bloodstone::{Limits, Natives, Package, Program, Session};
//!
//! let script = "class Numbers { static int Add(int a, int b) { return a + b; } }";
//!
//! let program = Program::load(&[Package::new("numbers.zs", script)])?;
//! let add = program.function::<(i32, i32), i32>("Numbers", "Add")?;
//! let mut session = Session::start(&program, &Natives::new(), Limits::default())?;
//!
//! assert_eq!(session.call(&add, (2, 3), &mut ())?, 5);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod array;
mod bytecode;
mod check;
mod compile;
mod double;
mod error;
mod escape;
mod excerpt;
mod format;
mod integer;
mod load;
mod maths;
mod names;
mod parse;
mod quaternion;
mod resolve;
mod source;
mod text;
mod types;
mod vm;

pub use error::{LoadError, ScriptError};
pub use excerpt::Excerpt;
pub use load::Package;
pub use vm::{
    Arguments, Call, CallError, CallErrorKind, CallPlace, Command, FindError, FindErrorKind,
    FunctionHandle, FunctionInfo, Limits, LinkError, Listing, Name, NativeFunction, Natives,
    Object, Out, Parameters, Program, Quat, Returned, Session, Value,
};
