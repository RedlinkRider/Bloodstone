//! What scripts are compiled into, and what the virtual machine runs.

mod listing;
mod verify;

use std::iter::successors;
use std::sync::Arc;

use crate::array::ArrayFunction;
use crate::error::shortened;
use crate::maths::{Extreme, Maths};
use crate::names::{NameValue, Names};
use crate::quaternion::QuatFunction;
use crate::source::Span;
use crate::text::{Joined, TextFunction, TextRelation};
use crate::types::{
    ArrayLayout, ClassId, FunctionId, LayoutId, Parameter, References, Signature, TextId, Type,
};

/// How many registers a function can have, since a [`Register`] is one byte.
pub(crate) const MAX_REGISTERS: usize = 256;

/// All classes and functions of a program, each at the place that its
/// [`ClassId`] or [`FunctionId`] names.
#[derive(Debug, Default)]
pub(crate) struct Bytecode {
    pub(crate) classes: Vec<Class>,
    pub(crate) functions: Vec<Function>,
    /// The constant texts, each at the place that its [`TextId`] names. The first
    /// one is empty.
    pub(crate) texts: Arc<Vec<Arc<[u8]>>>,
    /// The names that are known while loading.
    pub(crate) names: Arc<Names>,
    /// Each at the place that its [`LayoutId`] names.
    pub(crate) layouts: Arc<Vec<ArrayLayout>>,
}

/// What the virtual machine has to know of a class.
#[derive(Debug)]
pub(crate) struct Class {
    pub(crate) name: Arc<str>,
    /// The same as a value for scripts.
    pub(crate) value: Option<NameValue>,
    pub(crate) parent: Option<ClassId>,
    /// How many fields its objects have, those of its parents included.
    pub(crate) fields: usize,
    /// Which of the fields that it declares itself hold objects, texts or arrays. Those
    /// of its parents are only there, or a short script could fill the memory.
    pub(crate) references: References,
    /// The virtual functions of its objects, each at its place.
    pub(crate) virtuals: Arc<Vec<FunctionId>>,
}

#[derive(Debug)]
pub(crate) struct Function {
    /// Shared by all functions of the class, as a script can have one with a
    /// very long name and very many functions.
    pub(crate) class: Arc<str>,
    pub(crate) name: String,
    /// Where the script declares it.
    pub(crate) span: Span,
    pub(crate) signature: Signature,
    /// Whether the first parameter is the object that it belongs to.
    pub(crate) is_method: bool,
    /// Its place in the tables of the classes, if it is virtual.
    pub(crate) slot: Option<u16>,
    /// Whether only classes below the one of the function have a body for it.
    pub(crate) is_abstract: bool,
    /// Missing if the host implements the function, or if it is abstract.
    pub(crate) code: Option<Code>,
}

/// The instructions of one function. The first registers hold its parameters.
#[derive(Debug, Default)]
pub(crate) struct Code {
    pub(crate) registers: usize,
    /// The numbers for [`Instruction::LoadDouble`].
    pub(crate) doubles: Vec<f64>,
    /// Where each [`Instruction::Switch`] leads.
    pub(crate) switches: Vec<Cases>,
    /// What each [`Instruction::Format`] finds behind the format.
    pub(crate) formats: Vec<Vec<Joined>>,
    pub(crate) instructions: Vec<Instruction>,
    /// Where each instruction comes from.
    pub(crate) spans: Vec<Span>,
}

/// The instructions that a `switch` may go on at.
#[derive(Debug, Default)]
pub(crate) struct Cases {
    /// One for each value, in their order, so that it is found quickly.
    pub(crate) targets: Vec<(i32, u32)>,
    /// The one for all other values.
    pub(crate) otherwise: u32,
}

impl Cases {
    pub(crate) fn target(&self, value: i32) -> u32 {
        let found = self.targets.binary_search_by_key(&value, |it| it.0);
        let target = found.ok().and_then(|index| self.targets.get(index));
        target.map_or(self.otherwise, |it| it.1)
    }
}

/// A numbered place for a value within a running function.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Register(pub(crate) u8);

/// One step of the virtual machine. The type of each value is settled, so
/// nothing has to be asked while running.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Instruction {
    LoadInt {
        to: Register,
        value: i32,
    },
    Move {
        to: Register,
        from: Register,
    },
    /// Moves a value of 2 to 4 registers in a row. These two rows can overlap.
    MoveRow {
        to: Register,
        from: Register,
        width: u8,
    },
    AddInt {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Adds a constant.
    AddConstantInt {
        to: Register,
        from: Register,
        value: i32,
    },
    SubInt {
        to: Register,
        left: Register,
        right: Register,
    },
    MulInt {
        to: Register,
        left: Register,
        right: Register,
    },
    // These two end the call if `right` is 0.
    DivInt {
        to: Register,
        left: Register,
        right: Register,
    },
    RemInt {
        to: Register,
        left: Register,
        right: Register,
    },
    ShlInt {
        to: Register,
        left: Register,
        right: Register,
    },
    ShrInt {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Fills up with zeros, not with the sign.
    ShrUnsignedInt {
        to: Register,
        left: Register,
        right: Register,
    },
    AndInt {
        to: Register,
        left: Register,
        right: Register,
    },
    OrInt {
        to: Register,
        left: Register,
        right: Register,
    },
    XorInt {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Sets `to` to -1, 0 or 1 if `left` is less, equal or greater.
    OrderInt {
        to: Register,
        left: Register,
        right: Register,
    },
    NegInt {
        to: Register,
        from: Register,
    },
    /// Turns every bit around.
    NotInt {
        to: Register,
        from: Register,
    },
    // These set `to` to 1 if it is so, otherwise to 0.
    EqualInt {
        to: Register,
        left: Register,
        right: Register,
    },
    NotEqualInt {
        to: Register,
        left: Register,
        right: Register,
    },
    LessInt {
        to: Register,
        left: Register,
        right: Register,
    },
    LessEqualInt {
        to: Register,
        left: Register,
        right: Register,
    },
    // These take both as `uint`. The first two end the call if `right` is 0.
    DivUint {
        to: Register,
        left: Register,
        right: Register,
    },
    RemUint {
        to: Register,
        left: Register,
        right: Register,
    },
    OrderUint {
        to: Register,
        left: Register,
        right: Register,
    },
    LessUint {
        to: Register,
        left: Register,
        right: Register,
    },
    LessEqualUint {
        to: Register,
        left: Register,
        right: Register,
    },
    IsZero {
        to: Register,
        from: Register,
    },
    IsNotZero {
        to: Register,
        from: Register,
    },
    /// Loads one of the numbers of the function, as it does not fit here.
    LoadDouble {
        to: Register,
        index: u32,
    },
    /// Loads the number of a constant text.
    LoadText {
        to: Register,
        text: TextId,
    },
    /// Loads the number of a name that is known while loading.
    LoadName {
        to: Register,
        name: NameValue,
    },
    /// Finds the name with that text, or adds it.
    TextToName {
        to: Register,
        from: Register,
    },
    /// Makes a text of a name.
    NameToText {
        to: Register,
        from: Register,
    },
    /// Sets `to` to 1 if it is so for two texts, otherwise to 0.
    CompareText {
        to: Register,
        left: Register,
        right: Register,
        relation: TextRelation,
    },
    /// Makes a text of two values in a row. One that is a new text is used up.
    JoinText {
        to: Register,
        left: Register,
        left_kind: Joined,
        right: Register,
        right_kind: Joined,
    },
    /// Calls a function of a text, which stands in `from` with the arguments behind.
    Text {
        to: Register,
        from: Register,
        function: TextFunction,
    },
    /// Makes a text with the format in `from` and the values behind it, whose kinds
    /// have this index.
    Format {
        to: Register,
        from: Register,
        index: u32,
    },
    // These calculate with `double`.
    AddDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    SubDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    MulDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    // These two end the call if `right` is 0.
    DivDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    RemDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    PowDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    // These set `to` to 1 if it is so, otherwise to 0.
    EqualDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Whether both are nearly the same.
    LikeDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    LessDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    LessEqualDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Sets `to` to -1, 0 or 1 if `left` is less, equal or greater.
    OrderDouble {
        to: Register,
        left: Register,
        right: Register,
    },
    NegDouble {
        to: Register,
        from: Register,
    },
    // These calculate with vectors of 2 to 4 numbers in a row. The rows can overlap.
    AddVector {
        to: Register,
        left: Register,
        right: Register,
        width: u8,
    },
    SubVector {
        to: Register,
        left: Register,
        right: Register,
        width: u8,
    },
    /// Multiplies every number by the one in `by`.
    ScaleVector {
        to: Register,
        from: Register,
        by: Register,
        width: u8,
    },
    /// Divides every number by the one in `by`, which can be 0.
    DivideVector {
        to: Register,
        from: Register,
        by: Register,
        width: u8,
    },
    NegVector {
        to: Register,
        from: Register,
        width: u8,
    },
    /// Sets `to` to one number, the sum of the products.
    Dot {
        to: Register,
        left: Register,
        right: Register,
        width: u8,
    },
    /// Sets `to` to a vector that stands upright on two others of 3 numbers.
    Cross {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Sets `to` to the product of two quaternions, which turns by `right` and then
    /// by `left`.
    MulQuat {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Sets `to` to a vector of 3 numbers that a quaternion has turned.
    TurnVector {
        to: Register,
        quat: Register,
        vector: Register,
    },
    /// Sets `to` to a quaternion. The numbers of the arguments start at `from`.
    Quat {
        to: Register,
        from: Register,
        function: QuatFunction,
    },
    // These set `to` to 1 if it is so for all numbers, otherwise to 0.
    EqualVector {
        to: Register,
        left: Register,
        right: Register,
        width: u8,
    },
    LikeVector {
        to: Register,
        left: Register,
        right: Register,
        width: u8,
    },
    /// Works out a function of mathematics.
    Maths {
        to: Register,
        from: Register,
        function: Maths,
    },
    // These set `to` to the smaller or larger number.
    ExtremeInt {
        to: Register,
        left: Register,
        right: Register,
        which: Extreme,
    },
    ExtremeUint {
        to: Register,
        left: Register,
        right: Register,
        which: Extreme,
    },
    /// Sets it to `right` if one of them is not a number.
    ExtremeDouble {
        to: Register,
        left: Register,
        right: Register,
        which: Extreme,
    },
    /// Drops the sign.
    AbsInt {
        to: Register,
        from: Register,
    },
    /// The angle of a point in degrees.
    Direction {
        to: Register,
        y: Register,
        x: Register,
    },
    IntToDouble {
        to: Register,
        from: Register,
    },
    /// Drops the fraction.
    DoubleToInt {
        to: Register,
        from: Register,
    },
    UintToDouble {
        to: Register,
        from: Register,
    },
    /// Drops the fraction and all bits but the lower 32.
    DoubleToUint {
        to: Register,
        from: Register,
    },
    IsNotZeroDouble {
        to: Register,
        from: Register,
    },
    /// Rounds to 32 bits, which is all that a `float` field holds.
    DoubleToFloat {
        to: Register,
        from: Register,
    },
    /// Creates an object, whose fields are all 0. A register with an object
    /// holds its number as an `int`, and 0 if it is `null`.
    New {
        to: Register,
        class: ClassId,
    },
    /// Sets `to` to 1 if the object is one of the class or of one below it,
    /// otherwise to 0, also for `null`.
    IsClass {
        to: Register,
        object: Register,
        class: ClassId,
    },
    /// Sets `to` to the name of the class that the object has. `null` ends the call.
    ClassName {
        to: Register,
        object: Register,
    },
    /// Sets `to` to the object if it is one of the class or of one below it,
    /// otherwise to `null`.
    Cast {
        to: Register,
        object: Register,
        class: ClassId,
    },
    // These three end the call if `object` is `null`.
    LoadField {
        to: Register,
        object: Register,
        field: u16,
    },
    /// The same for a field with an object. One that is destroyed counts as
    /// `null`.
    LoadObject {
        to: Register,
        object: Register,
        field: u16,
    },
    StoreField {
        object: Register,
        field: u16,
        from: Register,
    },
    // The same for a value of 2 to 4 fields in a row.
    LoadFields {
        to: Register,
        object: Register,
        field: u16,
        width: u8,
    },
    StoreFields {
        object: Register,
        field: u16,
        from: Register,
        width: u8,
    },
    /// Sets `to` to the place of a register, for a function that will use it.
    PlaceOfRegister {
        to: Register,
        from: Register,
    },
    /// The same for a field. If `object` is `null`, it is no place.
    PlaceOfField {
        to: Register,
        object: Register,
        field: u16,
    },
    /// Sets `to` to the place that lies `field` values behind another one.
    MovePlace {
        to: Register,
        place: Register,
        field: u16,
    },
    // These five use what lies `field` values behind a place. They end the call if
    //  that is no place.
    LoadPlace {
        to: Register,
        place: Register,
        field: u16,
    },
    /// The same for an object. One that is destroyed counts as `null`.
    LoadPlaceObject {
        to: Register,
        place: Register,
        field: u16,
    },
    StorePlace {
        place: Register,
        field: u16,
        from: Register,
    },
    // The same for a value of 2 to 4 registers or fields in a row.
    LoadPlaces {
        to: Register,
        place: Register,
        field: u16,
        width: u8,
    },
    StorePlaces {
        place: Register,
        field: u16,
        from: Register,
        width: u8,
    },
    /// Makes sure that `to` has the number of an array, by creating one if it is 0.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    OpenArray {
        to: Register,
        layout: LayoutId,
    },
    /// Sets `to` to the number of the array in a field, after doing the same there.
    /// Ends the call if `object` is `null`.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    LoadArray {
        to: Register,
        object: Register,
        field: u16,
        layout: LayoutId,
    },
    /// The same for an array that lies `field` values behind a place.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    LoadPlaceArray {
        to: Register,
        place: Register,
        field: u16,
        layout: LayoutId,
    },
    // These end the call if the array has no element with that index.
    /// Reads an element that is one value.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    LoadElement {
        to: Register,
        array: Register,
        index: Register,
    },
    /// The same for an object, which is `null` if it is destroyed.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    LoadElementObject {
        to: Register,
        array: Register,
        index: Register,
    },
    /// Sets `to` to the place where an element starts.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    PlaceOfElement {
        to: Register,
        array: Register,
        index: Register,
    },
    /// Calls a function of an array, whose arguments stand from `from` on. Sets `to` if it
    /// has a result.
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    Array {
        to: Register,
        array: Register,
        from: Register,
        function: ArrayFunction,
    },
    /// Ends the call with an error if the place is a register of this function. It
    /// stands before the place is returned.
    CheckPlace {
        place: Register,
    },
    /// Sets `to` to 1 if both are the same place, otherwise to 0.
    EqualPlace {
        to: Register,
        left: Register,
        right: Register,
    },
    /// Goes on at another instruction of the function.
    Jump {
        target: u32,
    },
    JumpIfZero {
        value: Register,
        target: u32,
    },
    JumpIfNotZero {
        value: Register,
        target: u32,
    },
    JumpIfEqualInt {
        left: Register,
        right: Register,
        target: u32,
    },
    JumpIfNotEqualInt {
        left: Register,
        right: Register,
        target: u32,
    },
    JumpIfLessInt {
        left: Register,
        right: Register,
        target: u32,
    },
    JumpIfLessEqualInt {
        left: Register,
        right: Register,
        target: u32,
    },
    JumpIfLessUint {
        left: Register,
        right: Register,
        target: u32,
    },
    JumpIfLessEqualUint {
        left: Register,
        right: Register,
        target: u32,
    },
    /// Goes on where the function's [`Cases`] of that number say.
    Switch {
        value: Register,
        index: u32,
    },
    /// Calls a script function. The arguments stand in the registers from
    /// `first` on, which become the first registers of the called function.
    /// Its results are left there too, and what stood behind is lost.
    Call {
        function: FunctionId,
        first: Register,
    },
    /// The same for the function that the class of the first argument has at the
    /// place `slot`, such as `function`. Ends the call if that is `null`.
    CallVirtual {
        function: FunctionId,
        slot: u16,
        first: Register,
    },
    /// The same for a function that the host implements.
    CallNative {
        function: FunctionId,
        first: Register,
    },
    /// Ends a `void` function.
    Return,
    /// Ends a function that gives a value of one register.
    ReturnValue {
        from: Register,
    },
    /// Ends a function whose results take several registers, which stand in line.
    ReturnValues {
        first: Register,
        count: u8,
    },
}

impl Instruction {
    /// The register that the instruction sets and does nothing else with. A
    /// call has none, as its register also holds arguments.
    pub(crate) const fn result_mut(&mut self) -> Option<&mut Register> {
        match self {
            Self::LoadInt { to, .. }
            | Self::Move { to, .. }
            | Self::MoveRow { to, .. }
            | Self::AddInt { to, .. }
            | Self::AddConstantInt { to, .. }
            | Self::SubInt { to, .. }
            | Self::MulInt { to, .. }
            | Self::DivInt { to, .. }
            | Self::RemInt { to, .. }
            | Self::ShlInt { to, .. }
            | Self::ShrInt { to, .. }
            | Self::ShrUnsignedInt { to, .. }
            | Self::AndInt { to, .. }
            | Self::OrInt { to, .. }
            | Self::XorInt { to, .. }
            | Self::OrderInt { to, .. }
            | Self::NegInt { to, .. }
            | Self::NotInt { to, .. }
            | Self::EqualInt { to, .. }
            | Self::NotEqualInt { to, .. }
            | Self::LessInt { to, .. }
            | Self::LessEqualInt { to, .. }
            | Self::DivUint { to, .. }
            | Self::RemUint { to, .. }
            | Self::OrderUint { to, .. }
            | Self::LessUint { to, .. }
            | Self::LessEqualUint { to, .. }
            | Self::IsZero { to, .. }
            | Self::IsNotZero { to, .. }
            | Self::LoadDouble { to, .. }
            | Self::LoadText { to, .. }
            | Self::LoadName { to, .. }
            | Self::TextToName { to, .. }
            | Self::NameToText { to, .. }
            | Self::CompareText { to, .. }
            | Self::JoinText { to, .. }
            | Self::Text { to, .. }
            | Self::Format { to, .. }
            | Self::AddDouble { to, .. }
            | Self::SubDouble { to, .. }
            | Self::MulDouble { to, .. }
            | Self::DivDouble { to, .. }
            | Self::RemDouble { to, .. }
            | Self::PowDouble { to, .. }
            | Self::EqualDouble { to, .. }
            | Self::LikeDouble { to, .. }
            | Self::LessDouble { to, .. }
            | Self::LessEqualDouble { to, .. }
            | Self::OrderDouble { to, .. }
            | Self::NegDouble { to, .. }
            | Self::AddVector { to, .. }
            | Self::SubVector { to, .. }
            | Self::ScaleVector { to, .. }
            | Self::DivideVector { to, .. }
            | Self::NegVector { to, .. }
            | Self::Dot { to, .. }
            | Self::Cross { to, .. }
            | Self::MulQuat { to, .. }
            | Self::TurnVector { to, .. }
            | Self::Quat { to, .. }
            | Self::EqualVector { to, .. }
            | Self::LikeVector { to, .. }
            | Self::Maths { to, .. }
            | Self::ExtremeInt { to, .. }
            | Self::ExtremeUint { to, .. }
            | Self::ExtremeDouble { to, .. }
            | Self::AbsInt { to, .. }
            | Self::Direction { to, .. }
            | Self::IntToDouble { to, .. }
            | Self::DoubleToInt { to, .. }
            | Self::UintToDouble { to, .. }
            | Self::DoubleToUint { to, .. }
            | Self::DoubleToFloat { to, .. }
            | Self::New { to, .. }
            | Self::IsClass { to, .. }
            | Self::ClassName { to, .. }
            | Self::Cast { to, .. }
            | Self::LoadField { to, .. }
            | Self::LoadObject { to, .. }
            | Self::LoadFields { to, .. }
            | Self::PlaceOfRegister { to, .. }
            | Self::PlaceOfField { to, .. }
            | Self::MovePlace { to, .. }
            | Self::EqualPlace { to, .. }
            | Self::LoadPlace { to, .. }
            | Self::LoadPlaceObject { to, .. }
            | Self::LoadPlaces { to, .. }
            | Self::LoadArray { to, .. }
            | Self::LoadPlaceArray { to, .. }
            | Self::LoadElement { to, .. }
            | Self::LoadElementObject { to, .. }
            | Self::PlaceOfElement { to, .. }
            | Self::IsNotZeroDouble { to, .. } => Some(to),
            _ => None,
        }
    }

    /// How many registers from [`Self::result_mut`] on it sets.
    pub(crate) fn result_width(&self) -> usize {
        match self {
            Self::Cross { .. } | Self::TurnVector { .. } => 3,
            Self::MulQuat { .. } | Self::Quat { .. } => 4,
            Self::MoveRow { width, .. }
            | Self::AddVector { width, .. }
            | Self::SubVector { width, .. }
            | Self::ScaleVector { width, .. }
            | Self::DivideVector { width, .. }
            | Self::NegVector { width, .. }
            | Self::LoadFields { width, .. }
            | Self::LoadPlaces { width, .. } => (*width).into(),
            Self::Text { function, .. } => function.results().len().max(1),
            _ => 1,
        }
    }

    /// Where the instruction may jump to.
    pub(crate) const fn jump_target_mut(&mut self) -> Option<&mut u32> {
        match self {
            Self::Jump { target }
            | Self::JumpIfZero { target, .. }
            | Self::JumpIfNotZero { target, .. }
            | Self::JumpIfEqualInt { target, .. }
            | Self::JumpIfNotEqualInt { target, .. }
            | Self::JumpIfLessInt { target, .. }
            | Self::JumpIfLessEqualInt { target, .. }
            | Self::JumpIfLessUint { target, .. }
            | Self::JumpIfLessEqualUint { target, .. } => Some(target),
            _ => None,
        }
    }
}

impl Bytecode {
    pub(crate) fn function(&self, id: FunctionId) -> Option<&Function> {
        self.functions.get(id.index())
    }

    /// Whether a class is another one or has it above it.
    pub(crate) fn is_kind_of(&self, class: ClassId, other: ClassId) -> bool {
        self.lineage(class).any(|it| it == other)
    }

    /// A class, its parent, and so on up to the first.
    pub(crate) fn lineage(&self, class: ClassId) -> impl Iterator<Item = ClassId> {
        successors(Some(class), |it| self.classes.get(it.index())?.parent)
    }

    /// The type as scripts write it, fit for a message.
    fn type_name(&self, it: Type) -> String {
        if let Type::Object(class) | Type::Struct(class) = it {
            let class = self.classes.get(class.index());
            class.map_or_else(|| "a missing class".to_owned(), |it| shortened(&it.name))
        } else if it == Type::Null {
            // Only for the host, whose types do not name classes.
            "Object".to_owned()
        } else {
            it.word().unwrap_or_default().to_owned()
        }
    }

    fn parameter_name(&self, it: Parameter) -> String {
        let out = if it.is_out { "out " } else { "" };
        format!("{out}{}", self.type_name(it.needed))
    }

    /// The types with commas between them.
    pub(crate) fn parameter_names(&self, signature: &Signature) -> String {
        let parameters = signature.parameters.iter();
        let mut names = listed(parameters.map(|it| self.parameter_name(*it)));
        if signature.has_format {
            names.push_str(", ...");
        }
        names
    }

    /// What a function gives, as scripts write it.
    pub(crate) fn result_names(&self, signature: &Signature) -> String {
        if signature.results.is_empty() {
            "void".to_owned()
        } else {
            listed(signature.results.iter().map(|it| self.type_name(*it)))
        }
    }
}

impl Function {
    /// Whether the host implements the function.
    pub(crate) const fn is_native(&self) -> bool {
        self.code.is_none() && !self.is_abstract
    }

    /// The name with its class, such as `Rules.Attack`, fit for a message.
    pub(crate) fn full_name(&self) -> String {
        format!("{}.{}", shortened(&self.class), shortened(&self.name))
    }
}

/// Names with commas between them. A long row is cut, as a script can repeat it
/// in many messages.
fn listed(names: impl ExactSizeIterator<Item = String>) -> String {
    const MAX_SHOWN: usize = 16;
    let is_cut = names.len() > MAX_SHOWN;
    let mut names: Vec<_> = names.take(MAX_SHOWN).collect();
    if is_cut {
        names.push("...".to_owned());
    }
    names.join(", ")
}

/// How many registers a call uses, for its arguments or its results.
fn call_width(signature: &Signature) -> usize {
    let results = signature.results_width();
    signature.parameters_width().max(results)
}

#[cfg(test)]
mod tests;
