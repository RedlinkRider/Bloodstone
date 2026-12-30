//! An implementation of ZScript, the scripting language of the ZDoom family of
//! Doom source ports, for Rust programs.
//!
//! Bloodstone does not run any scripts yet, and [`Program::load`] only says so.
//! It will read, check, compile and run them for a game that offers its own
//! functions and objects.

mod error;
mod load;
mod source;

pub use error::{LoadError, ScriptError};
pub use load::{Package, Program};
