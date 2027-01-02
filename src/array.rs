//! The functions that every array has, as in `numbers.Push(3)`.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ArrayFunction {
    Size,
    Push,
    Clear,
}

/// What an argument has to be.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ArrayParameter {
    /// An element of the array.
    Element,
}

/// What a script has to know of a function.
struct Entry {
    function: ArrayFunction,
    name: &'static str,
    /// Without the array itself.
    parameters: &'static [ArrayParameter],
    /// Whether it gives an `int`.
    has_result: bool,
}

/// All functions, in the order of [`ArrayFunction`].
const ALL: &[Entry] = &[
    Entry {
        function: ArrayFunction::Size,
        name: "Size",
        parameters: &[],
        has_result: true,
    },
    Entry {
        function: ArrayFunction::Push,
        name: "Push",
        parameters: &[ArrayParameter::Element],
        has_result: true,
    },
    Entry {
        function: ArrayFunction::Clear,
        name: "Clear",
        parameters: &[],
        has_result: false,
    },
];

impl ArrayFunction {
    pub(crate) fn find(name: &str) -> Option<Self> {
        let found = ALL.iter().find(|it| it.name.eq_ignore_ascii_case(name));
        found.map(|it| it.function)
    }

    fn entry(self) -> Option<&'static Entry> {
        ALL.get(self as usize)
    }

    pub(crate) fn name(self) -> &'static str {
        self.entry().map_or("", |it| it.name)
    }

    /// The parameters behind the array itself.
    pub(crate) fn parameters(self) -> &'static [ArrayParameter] {
        self.entry().map_or(&[], |it| it.parameters)
    }

    /// Whether a call gives something to the script.
    pub(crate) fn has_result(self) -> bool {
        self.entry().is_some_and(|it| it.has_result)
    }
}

#[cfg(test)]
mod tests;
