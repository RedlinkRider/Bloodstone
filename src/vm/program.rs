//! What loading produces, and how a host finds functions in it.

use std::error::Error;
use std::fmt::{self, Debug, Display, Formatter};
use std::marker::PhantomData;
use std::sync::Arc;

use super::convert::{Arguments, Returned, signature};
use crate::bytecode::{Bytecode, type_name};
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
        let index = &self.0.index;
        let Some(class_id) = index.find_class(class) else {
            let message = format!("there is no class {}", quoted(class));
            return Err(FindError::new(FindErrorKind::UnknownClass, message));
        };
        let id = index.find_function(class_id, name);
        let found = id.and_then(|id| Some((id, self.0.bytecode.function(id)?)));
        let Some((id, function)) = found else {
            let message = format!(
                "the class {} has no function {}",
                quoted(class),
                quoted(name)
            );
            return Err(FindError::new(FindErrorKind::UnknownFunction, message));
        };
        let full_name = function.full_name();
        if function.code.is_none() {
            let message = format!("`{full_name}` is `native`, so it is no script function");
            return Err(FindError::new(FindErrorKind::Native, message));
        }
        let wanted = signature::<A, R>();
        if function.signature != wanted {
            let declared = described(&function.signature);
            let wanted = described(&wanted);
            let message = format!("`{full_name}` is declared as `{declared}`, not `{wanted}`");
            return Err(FindError::new(FindErrorKind::OtherTypes, message));
        }
        Ok(FunctionHandle {
            program: self.clone(),
            id,
            types: PhantomData,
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
pub(super) fn described(signature: &Signature) -> String {
    let parameters = signature.parameters.iter().take(16);
    let mut types: Vec<_> = parameters.map(|it| type_name(Some(*it))).collect();
    if signature.parameters.len() > types.len() {
        types.push("...");
    }
    format!("{} ({})", type_name(signature.result), types.join(", "))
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
    const fn new(kind: FindErrorKind, message: String) -> Self {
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
