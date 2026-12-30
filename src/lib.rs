//! An implementation of ZScript, the scripting language of the ZDoom family of
//! Doom source ports, for Rust programs.
//!
//! Bloodstone does not run any scripts yet. [`Program::load`] finds the first
//! kinds of errors in them. It will read, check, compile and run them for a
//! game that offers its own functions and objects.

mod error;
mod load;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the resolve stage will use the table")
)]
mod names;
mod parse;
mod source;

pub use error::{LoadError, ScriptError};
pub use load::{Package, Program};
