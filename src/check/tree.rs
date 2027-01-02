//! Functions whose types are known to fit.

use std::collections::BTreeMap;

use crate::array::ArrayFunction;
use crate::maths::{Extreme, Maths};
use crate::names::NameValue;
use crate::parse::tree::{BinaryOperator, LogicalOperator, Step, UnaryOperator};
use crate::quaternion::QuatFunction;
use crate::source::Span;
use crate::text::{TextFunction, TextRelation};
use crate::types::{ClassId, Field, FunctionId, LayoutId, TextId, Type};

/// The statements of a function, and all expressions in them that are values
/// or calls. The parts of an expression always come before it.
#[derive(Debug, Default)]
pub(crate) struct Body {
    pub(crate) block: Block,
    pub(crate) expressions: Vec<Expression>,
    /// The variables that are structs or arrays, and how many registers each takes. The
    /// other ones of such a type have only the place of a struct.
    pub(crate) structs: Vec<(usize, usize)>,
    /// The arrays in those variables: the variable, the field, and what it holds.
    pub(crate) arrays: Vec<(usize, u16, LayoutId)>,
}

impl Body {
    /// The first of the parts of an expression, which stand in a row before it.
    pub(crate) fn start(&self, mut id: ExpressionId) -> ExpressionId {
        while let Some(expression) = self.expressions.get(id.0) {
            id = match &expression.kind {
                ExpressionKind::Assign(Place::Field { object, .. }, _)
                | ExpressionKind::Change(Place::Field { object, .. }, ..)
                | ExpressionKind::Step(Place::Field { object, .. }, _) => *object,
                ExpressionKind::Assign(Place::Part { named, .. }, _)
                | ExpressionKind::Change(Place::Part { named, .. }, ..)
                | ExpressionKind::Step(Place::Part { named, .. }, _) => *named,
                ExpressionKind::Convert(first)
                | ExpressionKind::Rounded(first)
                | ExpressionKind::Element(first, _)
                | ExpressionKind::Maths(_, first)
                | ExpressionKind::VectorMethod(_, first, _)
                | ExpressionKind::Clamp { value: first, .. }
                | ExpressionKind::Abs(first)
                | ExpressionKind::Direction { y: first, .. }
                | ExpressionKind::Is(first, _)
                | ExpressionKind::ClassName(first)
                | ExpressionKind::Cast(first, _)
                | ExpressionKind::Field(first, _)
                | ExpressionKind::PlaceOfField(first, _)
                | ExpressionKind::Owner(first)
                | ExpressionKind::Unary(_, first)
                | ExpressionKind::Binary(_, first, _)
                | ExpressionKind::Logical(_, first, _)
                | ExpressionKind::Conditional(first, ..)
                | ExpressionKind::Assign(_, first)
                | ExpressionKind::Change(_, _, first) => *first,
                ExpressionKind::Call(_, arguments)
                | ExpressionKind::CallVirtual(_, arguments)
                | ExpressionKind::QuatFunction(_, arguments)
                | ExpressionKind::TextFunction(_, arguments)
                | ExpressionKind::ArrayFunction(_, arguments)
                | ExpressionKind::Extreme(_, arguments)
                | ExpressionKind::Vector(arguments) => match arguments.first() {
                    Some(first) => *first,
                    None => break,
                },
                _ => break,
            };
        }
        id
    }
}

/// Statements with variables of their own.
#[derive(Debug, Default, Eq, PartialEq)]
pub(crate) struct Block {
    pub(crate) statements: Vec<Statement>,
    pub(crate) start: Span,
    /// The closing bracket.
    pub(crate) end: Span,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) enum Statement {
    /// Has as many values as the function gives.
    Return(Span, Vec<Root>),
    /// An expression whose value is not used.
    Evaluate(Root),
    Block(Block),
    If {
        /// The conditions in their order, and what runs for the first that holds.
        arms: Vec<(Root, Block)>,
        /// What runs if none does.
        otherwise: Option<Block>,
    },
    Loop(Loop),
    Switch(Switch),
    /// Leaves the innermost loop or `switch`.
    Break(Span),
    /// Goes on with the next round of the innermost loop.
    Continue(Span),
    /// A new variable with its number and type. Without a value it starts as 0.
    Local(Span, usize, Type, Option<Root>),
    /// Sets variables or fields to the first results of a call.
    SetAll {
        span: Span,
        call: Root,
        targets: Vec<Target>,
        /// Whether it declares the variables, which then have the types of the
        /// results.
        is_new: bool,
    },
}

impl Block {
    /// Whether the block counts as one that always returns.
    // QUIRK(only-the-last-statement-counts-as-returning): so `return 1; F();`
    // does not, although its end is never reached. Seen in UZDoom 5.0.4.
    pub(crate) fn returns(&self) -> bool {
        self.statements.last().is_some_and(Statement::returns)
    }
}

impl Statement {
    /// Whether the statement counts as one that always returns.
    pub(crate) fn returns(&self) -> bool {
        match self {
            Self::Block(block) => block.returns(),
            Self::If { arms, otherwise } => {
                arms.iter().all(|(_, then)| then.returns())
                    && otherwise.as_ref().is_some_and(Block::returns)
            }
            Self::Return(..) => true,
            Self::Switch(it) => it.returns(),
            // QUIRK(loops-never-count-as-returning): not even
            // `while (true) { return 1; }`.
            // Seen in UZDoom 5.0.4.
            Self::Loop(_)
            | Self::Break(_)
            | Self::Continue(_)
            | Self::Local(..)
            | Self::SetAll { .. }
            | Self::Evaluate(_) => false,
        }
    }
}

/// A variable or field that takes one of several results.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Target {
    pub(crate) place: Place,
    /// Finds the object, if it is a field.
    pub(crate) root: Root,
    /// The type of the result.
    pub(crate) from: Type,
    /// The type of the variable or field.
    pub(crate) to: Type,
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Switch {
    pub(crate) start: Span,
    /// An `int`, or a `bool`, which has the same bits.
    pub(crate) value: Root,
    /// The statement in the body at which each value goes on.
    pub(crate) cases: BTreeMap<i32, usize>,
    /// The same for all other values. Without one the body is skipped.
    pub(crate) otherwise: Option<usize>,
    /// Whether a `break` leaves it.
    pub(crate) has_break: bool,
    /// Its variables belong to the block around it.
    pub(crate) body: Block,
}

impl Switch {
    /// Whether it counts as a statement that always returns.
    // QUIRK(only-the-last-statement-counts-as-returning): so what stands before
    // the last statement does not matter. Seen in UZDoom 5.0.4.
    fn returns(&self) -> bool {
        let end = self.body.statements.len();
        let leads_to_end = self.cases.values().chain(&self.otherwise);
        self.otherwise.is_some()
            && !self.has_break
            && leads_to_end.max() != Some(&end)
            && self.body.returns()
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(crate) struct Loop {
    pub(crate) start: Span,
    /// The condition, and whether the loop goes on if it holds or if it does
    /// not. Without one the loop goes on for ever.
    pub(crate) condition: Option<(Root, bool)>,
    /// Whether the condition is looked at before the first round too.
    pub(crate) checks_first: bool,
    /// What happens after each round.
    pub(crate) steps: Vec<Root>,
    pub(crate) body: Block,
}

/// An expression that is not a part of another one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Root {
    pub(crate) id: ExpressionId,
    /// The first of its parts. All of them stand between that and `id`.
    pub(crate) first: ExpressionId,
}

/// The place of an expression in its [`Body`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExpressionId(pub(crate) usize);

#[derive(Debug)]
pub(crate) struct Expression {
    pub(crate) kind: ExpressionKind,
    /// Missing for a call of a `void` function.
    pub(crate) result: Option<Type>,
    /// The type that the expression around it needs, if the bits differ.
    pub(crate) converted: Option<Type>,
    pub(crate) span: Span,
}

impl Expression {
    /// Whether it gives the place of a value.
    pub(crate) const fn is_place(&self) -> bool {
        matches!(
            self.kind,
            ExpressionKind::PlaceOf(..) | ExpressionKind::PlaceOfField(..)
        )
    }
}

#[derive(Debug, PartialEq)]
pub(crate) enum ExpressionKind {
    Truth(bool),
    Integer(i32),
    /// The same bits, but a `double` is made of them without a sign.
    Unsigned(u32),
    Double(f64),
    Text(TextId),
    Name(NameValue),
    Null,
    /// Creates an object of the class.
    New(ClassId),
    /// The name of the class that the object has.
    ClassName(ExpressionId),
    /// Whether an object is one of the class or of one below it. Without a
    /// class, none is.
    Is(ExpressionId, Option<ClassId>),
    /// The object, or `null` if it is not one of the class or of one below it.
    Cast(ExpressionId, ClassId),
    /// A variable, counted from 0, the parameters first, or a part of the vector in
    /// it, which starts that many registers further on.
    Local(usize, u8),
    /// A field of an object, or of a struct whose place is known. It is read at
    /// once.
    Field(ExpressionId, Field),
    /// A field of the struct that is in the variable with that number, or what an
    /// `out` parameter stands for. Like the field of an object, and unlike a
    /// variable, it is read at once.
    Part(usize, Field),
    /// The place of a variable or of a field of the struct in it, for a parameter
    /// that is `out` or a struct. The type is that of what lies there.
    PlaceOf(usize, Field),
    /// The same for a field of an object.
    PlaceOfField(ExpressionId, Field),
    /// The object of a field that the expression around it sets. It has no
    /// value itself.
    Owner(ExpressionId),
    /// The place of an element of an array, which stands before the index. It has no value
    /// itself, but the field that reads or sets one has.
    #[expect(dead_code, reason = "scripts cannot use it yet")]
    Element(ExpressionId, ExpressionId),
    /// A vector or `Quat` made of numbers and smaller vectors.
    Vector(Vec<ExpressionId>),
    /// Has as many arguments as the function has parameters.
    QuatFunction(QuatFunction, Vec<ExpressionId>),
    /// Has the text or its place first, unless it needs none, and then as many arguments as the function has
    /// parameters.
    TextFunction(TextFunction, Vec<ExpressionId>),
    /// Has the array first, and then as many arguments as the function has parameters.
    #[expect(dead_code, reason = "scripts cannot use it yet")]
    ArrayFunction(ArrayFunction, Vec<ExpressionId>),
    /// What a method of vectors gives for a vector or number. Only one of them has
    /// an argument, a `double`.
    VectorMethod(VectorMethod, ExpressionId, Option<ExpressionId>),
    /// Has as many arguments as the function has parameters.
    Call(FunctionId, Vec<ExpressionId>),
    /// The same for a virtual function, with the object as the first argument.
    /// Its class can have another function in this place.
    CallVirtual(FunctionId, Vec<ExpressionId>),
    /// What a function of mathematics makes of a `double`.
    Maths(Maths, ExpressionId),
    /// The smallest or largest of at least two numbers. All are a `double`, or none
    /// is. The result tells whether they have a sign.
    Extreme(Extreme, Vec<ExpressionId>),
    Clamp {
        value: ExpressionId,
        low: ExpressionId,
        high: ExpressionId,
        /// The type in which `value` and `low` are compared. The result has the
        /// one for `high`.
        inner: Type,
    },
    /// An `int` or `uint` without its sign.
    Abs(ExpressionId),
    /// The angle of a point. `y` is evaluated first.
    Direction {
        y: ExpressionId,
        x: ExpressionId,
    },
    /// Gives a value another type, as a script asked for.
    Convert(ExpressionId),
    /// A `double` with the precision of a `float`.
    #[expect(dead_code, reason = "scripts cannot use it yet")]
    Rounded(ExpressionId),
    Unary(UnaryOperator, ExpressionId),
    /// Both parts are a `double`, or neither is. The same goes for text. The result tells whether a
    /// division has a sign, and the parts whether anything else has.
    Binary(BinaryOperator, ExpressionId, ExpressionId),
    Logical(LogicalOperator, ExpressionId, ExpressionId),
    /// The condition and both values.
    Conditional(ExpressionId, ExpressionId, ExpressionId),
    /// Sets a variable or field, and has the value that it was set to.
    Assign(Place, ExpressionId),
    /// Calculates with a variable or field and sets it to the result, which is the value.
    /// The other part is a `double` exactly if the variable is, which also tells
    /// whether the calculation has a sign.
    Change(Place, BinaryOperator, ExpressionId),
    /// Adds 1 to a variable or field or subtracts it.
    Step(Place, Step),
}

/// A method of vectors or of `Quat` that is part of the language.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum VectorMethod {
    Length,
    LengthSquared,
    /// All numbers added up without their signs.
    Sum,
    /// The vector with the same direction and the length 1.
    Unit,
    /// The direction of `x` and `y` in degrees.
    Angle,
    /// The `Quat` that turns back, if its length is 1.
    Conjugate,
    /// The `Quat` that turns back and has the opposite length.
    Inverse,
    /// The vector with something added to its `z`.
    PlusZ,
    /// The vector of length 1 with the direction of a number in degrees.
    ToVector,
}

/// What can be set to a value.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Place {
    /// A variable with its number, or a part of the vector in it.
    Local(usize, u8),
    Field {
        object: ExpressionId,
        field: Field,
        /// The expression that names the field. It comes before the new value.
        /// If the old one is needed, it has that, and otherwise it is an
        /// [`ExpressionKind::Owner`].
        named: ExpressionId,
    },
    /// A field of a struct in a variable, or what an `out` parameter stands for.
    Part {
        local: usize,
        field: Field,
        /// The expression that names the field and has its old value.
        named: ExpressionId,
    },
}

/// What an operator asks about two texts.
pub(crate) const fn relation(operator: BinaryOperator) -> Option<TextRelation> {
    Some(match operator {
        BinaryOperator::Equal => TextRelation::Equal,
        BinaryOperator::NotEqual => TextRelation::NotEqual,
        BinaryOperator::Like => TextRelation::Like,
        BinaryOperator::Less => TextRelation::Less,
        BinaryOperator::LessEqual => TextRelation::LessEqual,
        BinaryOperator::Greater => TextRelation::Greater,
        BinaryOperator::GreaterEqual => TextRelation::GreaterEqual,
        _ => return None,
    })
}
