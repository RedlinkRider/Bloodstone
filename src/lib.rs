//! An implementation of ZScript, the scripting language of the ZDoom family of
//! Doom source ports, for Rust programs.
//!
//! Bloodstone does not run any scripts yet. [`Program::load`] finds the first
//! kinds of errors in them. It will read, check, compile and run them for a
//! game that offers its own functions and objects.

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
pub use load::{Package, Program};
