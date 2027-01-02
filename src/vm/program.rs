//! What loading produces, and how a host finds functions in it.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::marker::PhantomData;
use std::sync::Arc;

use super::convert::{Arguments, Returned, signature};
use crate::bytecode::{Bytecode, Function};
use crate::error::quoted;
use crate::resolve::Index;
use crate::source::Sources;
use crate::types::{FunctionId, Signature};

/// Everything loaded from scripts, ready to run.
///
/// A program never changes. It can serve several [sessions](crate::Session) at
/// the same time, also in different threads. Cloning it is cheap and copies no
/// scripts.
#[derive(Clone)]
pub struct Program(Arc<Loaded>);

pub(super) struct Loaded {
    pub(super) index: Index,
    pub(super) bytecode: Bytecode,
    pub(super) sources: Sources,
}

impl Program {
    pub(crate) fn new(index: Index, bytecode: Bytecode, sources: Sources) -> Self {
        Self(Arc::new(Loaded {
            index,
            bytecode,
            sources,
        }))
    }

    /// Finds a script function and checks that it takes and returns these Rust
    /// types. See [`Arguments`] and [`Returned`] for which are possible.
    ///
    /// Do this once for each function, and keep the handle: calls then need
    /// neither a search nor a check of the types. Names are the same in any
    /// case, as everywhere in ZScript.
    ///
    /// # Errors
    ///
    /// Fails if there is no such function, if it takes or returns other types,
    /// or if it is `native`.
    pub fn function<A: Arguments, R: Returned>(
        &self,
        class: &str,
        name: &str,
    ) -> Result<FunctionHandle<A, R>, FindError> {
        let (id, function) = self.find_script_function(class, name)?;
        let full_name = function.full_name();
        let wanted = signature::<A, R>();
        if !wanted.fits(&function.signature) {
            let declared = described(&self.0.bytecode, &function.signature);
            let wanted = described(&self.0.bytecode, &wanted);
            let message = format!("`{full_name}` is declared as `{declared}`, not `{wanted}`");
            return Err(FindError::new(FindErrorKind::OtherTypes, message));
        }
        Ok(FunctionHandle {
            program: self.clone(),
            id,
            types: PhantomData,
        })
    }

    /// All functions that the scripts declare, in their order, also `native` and
    /// abstract ones.
    ///
    /// ```
    /// use bloodstone::{Package, Program};
    ///
    /// let script = "class Numbers { static int Add(int a, int b) { return a + b; } }";
    /// let program = Program::load(&[Package::new("numbers.zs", script)])?;
    ///
    /// let functions: Vec<_> = program.functions().map(|it| it.to_string()).collect();
    /// assert_eq!(functions, ["int Numbers.Add(int, int)"]);
    /// # Ok::<(), bloodstone::LoadError>(())
    /// ```
    pub fn functions(&self) -> impl Iterator<Item = FunctionInfo<'_>> {
        let bytecode = &self.0.bytecode;
        let functions = self.declared();
        functions.map(move |function| FunctionInfo { bytecode, function })
    }

    /// The functions of the scripts, without those that are built in.
    fn declared(&self) -> impl Iterator<Item = &Function> {
        let Loaded {
            bytecode, sources, ..
        } = self.loaded();
        let is_built_in = |it: &&Function| sources.is_built_in(it.span);
        bytecode.functions.iter().skip_while(is_built_in)
    }

    /// Shows the bytecode of all functions, in the order of the scripts.
    ///
    /// ```
    /// use bloodstone::{Package, Program};
    ///
    /// let script = "class Numbers { static int Add(int a, int b) { return a + b; } }";
    /// let program = Program::load(&[Package::new("numbers.zs", script)])?;
    ///
    /// println!("{}", program.listing());
    /// # Ok::<(), bloodstone::LoadError>(())
    /// ```
    #[must_use]
    pub const fn listing(&self) -> Listing<'_> {
        Listing {
            program: self,
            only: None,
        }
    }

    /// Shows the bytecode of one function.
    ///
    /// # Errors
    ///
    /// Fails if there is no such function.
    pub fn function_listing(&self, class: &str, name: &str) -> Result<Listing<'_>, FindError> {
        let (id, _) = self.find(class, name)?;
        Ok(Listing {
            program: self,
            only: Some(id),
        })
    }

    /// The same as [`Self::find`], but not for a function of the host.
    pub(super) fn find_script_function(
        &self,
        class: &str,
        name: &str,
    ) -> Result<(FunctionId, &Function), FindError> {
        let (id, function) = self.find(class, name)?;
        // The object can have an override by a script.
        if function.is_native() && function.slot.is_none() {
            let name = function.full_name();
            let message = format!("`{name}` is `native`, so it is no script function");
            return Err(FindError::new(FindErrorKind::Native, message));
        }
        Ok((id, function))
    }

    fn find(&self, class: &str, name: &str) -> Result<(FunctionId, &Function), FindError> {
        let index = &self.0.index;
        let Some(class_id) = index.find_class(class) else {
            let message = format!("there is no class {}", quoted(class));
            return Err(FindError::new(FindErrorKind::UnknownClass, message));
        };
        let id = index.find_function(class_id, name);
        let found = id.and_then(|id| Some((id, self.0.bytecode.function(id)?)));
        found.ok_or_else(|| {
            let message = format!(
                "the class {} has no function {}",
                quoted(class),
                quoted(name)
            );
            FindError::new(FindErrorKind::UnknownFunction, message)
        })
    }

    pub(super) fn loaded(&self) -> &Loaded {
        &self.0
    }

    pub(super) fn is(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl Debug for Program {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Program").finish_non_exhaustive()
    }
}

/// The types of a function, such as `int (int, int)`.
pub(super) fn described(bytecode: &Bytecode, signature: &Signature) -> String {
    let parameters = bytecode.parameter_names(signature);
    format!("{} ({parameters})", bytecode.result_names(signature))
}

/// A function that a script declares, from [`Program::functions`]. Displaying it
/// gives its name and types, such as `int Numbers.Add(int, int)`. The first type
/// of a method is that of its object.
#[derive(Clone, Copy)]
pub struct FunctionInfo<'a> {
    bytecode: &'a Bytecode,
    pub(super) function: &'a Function,
}

impl<'a> FunctionInfo<'a> {
    /// The name of its class.
    #[must_use]
    pub fn class(&self) -> &'a str {
        &self.function.class
    }

    /// Its name, without that of the class.
    #[must_use]
    pub fn name(&self) -> &'a str {
        &self.function.name
    }
}

impl Display for FunctionInfo<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let signature = &self.function.signature;
        let result = self.bytecode.result_names(signature);
        let parameters = self.bytecode.parameter_names(signature);
        let name = self.function.full_name();
        write!(formatter, "{result} {name}({parameters})")
    }
}

impl Debug for FunctionInfo<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let text = self.to_string();
        formatter.debug_tuple("FunctionInfo").field(&text).finish()
    }
}

/// Bytecode as text for people, made by [`Program::listing`]. Displaying it
/// writes one line for each instruction, with its place in the script.
///
/// The same scripts always give the same text, so two of them can be compared.
/// Its form may change in any version, so do not let a program read it.
#[derive(Clone, Copy, Debug)]
pub struct Listing<'a> {
    program: &'a Program,
    only: Option<FunctionId>,
}

impl Display for Listing<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let Loaded {
            bytecode, sources, ..
        } = self.program.loaded();
        if let Some(only) = self.only {
            let function = bytecode.function(only).ok_or(fmt::Error)?;
            return bytecode.list(function, sources, formatter);
        }
        for (index, function) in self.program.declared().enumerate() {
            if index > 0 {
                formatter.write_str("\n")?;
            }
            bytecode.list(function, sources, formatter)?;
        }
        Ok(())
    }
}

/// A script function, found by [`Program::function`]. `A` are its arguments,
/// and `R` is what it returns.
///
/// It works in every session of the same program.
pub struct FunctionHandle<A, R> {
    pub(super) program: Program,
    pub(super) id: FunctionId,
    types: PhantomData<fn(A) -> R>,
}

impl<A, R> Clone for FunctionHandle<A, R> {
    fn clone(&self) -> Self {
        Self {
            program: self.program.clone(),
            id: self.id,
            types: PhantomData,
        }
    }
}

impl<A, R> Debug for FunctionHandle<A, R> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let function = self.program.0.bytecode.function(self.id);
        let name = function.map(|it| it.full_name()).unwrap_or_default();
        formatter
            .debug_tuple("FunctionHandle")
            .field(&name)
            .finish()
    }
}

/// Why [`Program::function`] found nothing fitting.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct FindError {
    kind: FindErrorKind,
    message: String,
}

/// The kinds of [`FindError`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum FindErrorKind {
    /// No script declares the class.
    UnknownClass,
    /// The class has no such function.
    UnknownFunction,
    /// The function takes or returns other types.
    OtherTypes,
    /// The function is `native`: the host implements it, not a script.
    Native,
}

impl FindError {
    pub(super) const fn new(kind: FindErrorKind, message: String) -> Self {
        Self { kind, message }
    }

    /// What kind of error it is.
    #[must_use]
    pub const fn kind(&self) -> FindErrorKind {
        self.kind
    }
}

impl Display for FindError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl Error for FindError {}
