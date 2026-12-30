//! An implementation of ZScript, the scripting language of the ZDoom family of
//! Doom source ports, for Rust programs.
//!
//! Bloodstone understands only a small part of the language so far: classes
//! with `static` functions that add, subtract and call each other. A game
//! cannot offer functions of its own yet.
//!
//! ```
//! use bloodstone::{Limits, Package, Program, Session};
//!
//! let script = "class Numbers { static int Add(int a, int b) { return a + b; } }";
//!
//! let program = Program::load(&[Package::new("numbers.zs", script)])?;
//! let add = program.function::<(i32, i32), i32>("Numbers", "Add")?;
//! let mut session = Session::start(&program, Limits::default());
//!
//! assert_eq!(session.call(&add, (2, 3))?, 5);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the `bytecode` command will show the listing")
)]
mod bytecode;
mod check;
mod compile;
mod error;
mod load;
mod names;
mod parse;
mod resolve;
mod source;
mod types;
#[cfg_attr(not(test), expect(dead_code, reason = "sessions will use it"))]
mod vm;

pub use error::{LoadError, ScriptError};
pub use load::Package;
pub use vm::{
    Arguments, CallError, CallErrorKind, CallPlace, FindError, FindErrorKind, FunctionHandle,
    Limits, Program, Returned, Session,
};
