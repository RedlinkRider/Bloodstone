//! The syntax tree: what a script says, before anyone asks what it means.

use crate::source::Span;

/// The classes of one package, in the order of its text.
#[derive(Debug, Default)]
pub(crate) struct Tree<'text> {
    pub(crate) classes: Vec<Class<'text>>,
}

/// A name as the script spells it. Names are the same in any case.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Name<'text> {
    pub(crate) text: &'text str,
    pub(crate) span: Span,
}

#[derive(Debug)]
pub(crate) struct Class<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) functions: Vec<Function<'text>>,
}

#[derive(Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) is_static: bool,
    pub(crate) is_native: bool,
    pub(crate) result: TypeName,
    pub(crate) parameters: Vec<Parameter<'text>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TypeName {
    Void,
    Int,
}

#[derive(Debug)]
pub(crate) struct Parameter<'text> {
    pub(crate) type_name: TypeName,
    pub(crate) name: Name<'text>,
}
