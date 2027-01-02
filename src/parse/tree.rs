//! The syntax tree: what a script says, before anyone asks what it means.

use crate::source::Span;

/// What one package declares, in the order of its text.
#[derive(Debug, Default)]
pub(crate) struct Tree<'text> {
    /// Classes and structs.
    pub(crate) classes: Vec<Class<'text>>,
    /// What `extend` adds to them.
    pub(crate) extensions: Vec<Class<'text>>,
    pub(crate) mixins: Vec<Mixin<'text>>,
    /// Those outside of the classes.
    pub(crate) constants: Vec<Constant<'text>>,
    pub(crate) enumerations: Vec<Name<'text>>,
    /// The values of all constants and parameters. The block is empty.
    pub(crate) values: Body<'text>,
}

/// `const name = value;`, or one of the names in an enumeration.
#[derive(Clone, Debug)]
pub(crate) struct Constant<'text> {
    pub(crate) name: Name<'text>,
    /// Among the values of the package.
    pub(crate) value: Root,
    pub(crate) is_enumerator: bool,
}

/// A name as the script spells it. Names are the same in any case.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Name<'text> {
    pub(crate) text: &'text str,
    pub(crate) span: Span,
}

/// Members that classes can take in with `mixin name;`.
#[derive(Clone, Debug)]
pub(crate) struct Mixin<'text> {
    pub(crate) class: Class<'text>,
    /// The values of its own constants and parameters.
    pub(crate) values: Body<'text>,
    /// How much text it is, in bytes.
    pub(crate) length: usize,
}

/// A class or struct, or a part of one.
#[derive(Clone, Debug)]
pub(crate) struct Class<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) is_struct: bool,
    pub(crate) parent: Option<Name<'text>>,
    pub(crate) modifiers: Modifiers,
    pub(crate) constants: Vec<Constant<'text>>,
    pub(crate) enumerations: Vec<Name<'text>>,
    pub(crate) fields: Vec<Field<'text>>,
    pub(crate) functions: Vec<Function<'text>>,
    /// The names of the mixins that it takes in.
    pub(crate) mixins: Vec<Name<'text>>,
    /// Those declared within a class. They contain no others.
    pub(crate) structs: Vec<Class<'text>>,
}

/// A variable of each object of a class.
#[derive(Clone, Debug)]
pub(crate) struct Field<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) type_name: TypeName<'text>,
    /// Among the values of the package.
    pub(crate) sizes: Sizes,
    pub(crate) modifiers: Modifiers,
}

/// What stands in square brackets where a variable is declared.
#[derive(Clone, Debug, Default)]
pub(crate) enum Sizes {
    /// There are none, so it is no array with a fixed size.
    #[default]
    One,
    /// `[]`, for as many elements as the list behind has.
    Open,
    /// At least one. The first is that of the outermost array.
    Given(Vec<Root>),
}

/// The words before a declaration that change what it means, in the order of
/// the text. The same one may be there twice.
#[derive(Clone, Debug, Default)]
pub(crate) struct Modifiers(pub(crate) Vec<(Modifier, Span)>);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Modifier {
    Abstract,
    /// Stands behind the parameters of a function.
    Const,
    Final,
    Native,
    Override,
    Private,
    Protected,
    Static,
    VarArg,
    Virtual,
}

impl Modifiers {
    pub(crate) fn has(&self, modifier: Modifier) -> bool {
        self.0.iter().any(|it| it.0 == modifier)
    }
}

impl Modifier {
    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Abstract => "abstract",
            Self::Const => "const",
            Self::Final => "final",
            Self::Native => "native",
            Self::Override => "override",
            Self::Private => "private",
            Self::Protected => "protected",
            Self::Static => "static",
            Self::VarArg => "vararg",
            Self::Virtual => "virtual",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Function<'text> {
    pub(crate) name: Name<'text>,
    pub(crate) modifiers: Modifiers,
    /// There is at least one, which is `void` if the function gives nothing.
    pub(crate) results: Vec<TypeName<'text>>,
    pub(crate) parameters: Vec<Parameter<'text>>,
    /// The `...` behind them, if it takes further values.
    pub(crate) further: Option<Span>,
    /// Missing if the declaration ends with a semicolon.
    pub(crate) body: Option<Body<'text>>,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum TypeName<'text> {
    Void,
    Bool,
    Int,
    Uint,
    Double,
    Float,
    Vector2,
    Vector3,
    Vector4,
    Quat,
    String,
    Name,
    /// `Array<type>`, which grows as needed. The type of its elements is always a
    /// single word.
    Array(Name<'text>),
    /// What a script declares
    Named(Name<'text>),
}

const TYPES: &[(&str, TypeName<'_>)] = &[
    ("void", TypeName::Void),
    ("bool", TypeName::Bool),
    ("int", TypeName::Int),
    ("uint", TypeName::Uint),
    ("double", TypeName::Double),
    ("float", TypeName::Float),
    ("vector2", TypeName::Vector2),
    ("vector3", TypeName::Vector3),
    ("vector4", TypeName::Vector4),
    ("quat", TypeName::Quat),
    ("string", TypeName::String),
    ("name", TypeName::Name),
];

/// The other types that ZScript has by itself.
const UNSUPPORTED_TYPES: &[&str] = &[
    "byte",
    "color",
    "fquat",
    "fvector2",
    "fvector3",
    "fvector4",
    "int16",
    "int8",
    "map",
    "mapiterator",
    "sbyte",
    "short",
    "sound",
    "spriteid",
    "state",
    "statelabel",
    "textureid",
    "uint16",
    "uint8",
    "ushort",
];

/// Whether ZScript has the type, but Bloodstone does not yet.
pub(super) fn is_unsupported_type(word: &str) -> bool {
    let mut types = UNSUPPORTED_TYPES.iter();
    types.any(|it| it.eq_ignore_ascii_case(word))
}

impl<'text> TypeName<'text> {
    /// Finds a type that ZScript has by itself.
    pub(crate) fn find(word: &str) -> Option<Self> {
        let found = TYPES.iter().find(|it| it.0.eq_ignore_ascii_case(word));
        found.map(|it| it.1)
    }

    /// The type that a word means.
    pub(crate) fn of(name: Name<'text>) -> Self {
        Self::find(name.text).unwrap_or(Self::Named(name))
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Parameter<'text> {
    pub(crate) type_name: TypeName<'text>,
    pub(crate) name: Name<'text>,
    /// Whether the function sets a variable of the caller.
    pub(crate) is_out: bool,
    /// Among the values of the package.
    pub(crate) default: Option<Root>,
}

/// The statements of a function, and all expressions in them.
///
/// An expression refers to its parts by number, and they always come before
/// it. A later stage can therefore go through the list once from the start,
/// and no script can nest so deeply that this uses up the stack.
#[derive(Clone, Debug, Default)]
pub(crate) struct Body<'text> {
    pub(crate) block: Block<'text>,
    pub(crate) expressions: Vec<Expression<'text>>,
}

/// Statements between curly brackets. How deeply they nest is limited, so the
/// stages can go through them with functions that call themselves.
#[derive(Clone, Debug, Default)]
pub(crate) struct Block<'text> {
    pub(crate) statements: Vec<Statement<'text>>,
    /// The opening bracket.
    pub(crate) start: Span,
    /// The closing bracket.
    pub(crate) end: Span,
}

#[derive(Clone, Debug)]
pub(crate) enum Statement<'text> {
    Block(Block<'text>),
    /// Variables declared together. There is at least one.
    Locals(Vec<Local<'text>>),
    /// `[variable, variable] = function();` with at least two.
    SetAll {
        /// From one bracket to the other.
        span: Span,
        targets: Vec<Root>,
        value: Root,
    },
    /// `let [name, name] = function();`, which declares them.
    LetAll {
        span: Span,
        names: Vec<Name<'text>>,
        value: Root,
    },
    If {
        /// The conditions in their order, each after an `else` but the first.
        /// There is at least one.
        arms: Vec<Arm<'text>>,
        /// What follows the last `else`.
        otherwise: Option<Block<'text>>,
    },
    Loop(Loop<'text>),
    Switch {
        /// The word that starts it.
        start: Span,
        value: Root,
        body: Block<'text>,
    },
    /// `case value:`, or `default:` without a value. Only directly in the body
    /// of a `switch` it has a meaning.
    Case(Span, Option<Root>),
    /// Leaves the innermost loop or `switch`.
    Break(Span),
    /// Goes on with the next round of the innermost loop.
    Continue(Span),
    Return(Span, Vec<Root>),
    /// An expression whose value is not used, such as a call.
    Evaluate(Root),
}

/// A condition and what runs if it holds.
#[derive(Clone, Debug)]
pub(crate) struct Arm<'text> {
    pub(crate) condition: Root,
    /// A single statement counts as a block, also for its variables.
    pub(crate) then: Block<'text>,
}

/// `while`, `until` or `do`. A `for` is a block with its variables and then a
/// loop.
#[derive(Clone, Debug)]
pub(crate) struct Loop<'text> {
    /// The word that starts the loop.
    pub(crate) start: Span,
    /// Without one the loop goes on for ever.
    pub(crate) condition: Option<Root>,
    /// Whether the loop goes on if the condition holds, or if it does not.
    pub(crate) goes_on_if: bool,
    /// Whether the condition is looked at before the first round too.
    pub(crate) checks_first: bool,
    /// What a `for` does after each round.
    pub(crate) steps: Vec<Root>,
    pub(crate) body: Block<'text>,
}

/// A variable of a function.
#[derive(Clone, Debug)]
pub(crate) struct Local<'text> {
    /// Missing for `let`, which takes the type of the value.
    pub(crate) type_name: Option<TypeName<'text>>,
    pub(crate) name: Name<'text>,
    pub(crate) sizes: Sizes,
    pub(crate) value: Option<Root>,
    /// The values in `= { value, value }`, or none without that. Then there is no
    /// `value`.
    pub(crate) list: Vec<Root>,
}

/// An expression that is not a part of another one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Root {
    pub(crate) id: ExpressionId,
    /// The first of its parts. All of them stand between that and `id`.
    pub(crate) first: ExpressionId,
}

impl Root {
    /// The places of the expression and all its parts.
    pub(crate) fn parts(self) -> impl DoubleEndedIterator<Item = ExpressionId> {
        (self.first.0..=self.id.0).map(ExpressionId)
    }
}

/// The place of an expression in its [`Body`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct ExpressionId(pub(crate) usize);

#[derive(Clone, Debug)]
pub(crate) struct Expression<'text> {
    pub(crate) kind: ExpressionKind<'text>,
    pub(crate) span: Span,
}

#[derive(Clone, Debug)]
pub(crate) enum ExpressionKind<'text> {
    Integer {
        value: i32,
        /// Whether it is a `uint` with these bits.
        unsigned: bool,
    },
    Double(f64),
    /// `true` or `false`
    Truth(bool),
    Null,
    /// What stands between quotes, as the script writes it. Several texts in a
    /// row are one.
    Text(Vec<&'text str>),
    /// The same between single quotes, which is a name.
    QuotedName(&'text str),
    Name(&'text str),
    /// `(x, y)`, with up to 4 parts
    Vector(Vec<ExpressionId>),
    /// `super`, which is the object seen as one of its parent class.
    Super,
    /// `object.name`
    Member(ExpressionId, Name<'text>),
    /// `array[index]`
    #[cfg_attr(not(test), expect(dead_code, reason = "scripts cannot use it yet"))]
    Index(ExpressionId, ExpressionId),
    /// `function(arguments)`
    Call(ExpressionId, Vec<Argument<'text>>),
    Binary(BinaryOperator, ExpressionId, ExpressionId),
    Unary(UnaryOperator, ExpressionId),
    /// Evaluates the second part only if the first one does not settle it.
    Logical(LogicalOperator, ExpressionId, ExpressionId),
    /// `condition ? value : value`
    Conditional(ExpressionId, ExpressionId, ExpressionId),
    /// `variable = value`
    Assign(ExpressionId, ExpressionId),
    /// `variable += value`, or with another operator
    Change(BinaryOperator, ExpressionId, ExpressionId),
    /// `++` or `--`
    Step(Step, ExpressionId),
    /// `object is class`
    Is(ExpressionId, ExpressionId),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Argument<'text> {
    /// The parameter in `parameter: value`
    pub(crate) name: Option<Name<'text>>,
    pub(crate) value: Root,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    /// `%`
    Remainder,
    /// `**`
    Power,
    /// `dot`, which gives one number of two vectors
    Dot,
    /// `cross`, which gives a vector of two others
    Cross,
    ShiftLeft,
    ShiftRight,
    /// `>>>`
    ShiftRightUnsigned,
    BitAnd,
    BitOr,
    BitXor,
    /// `..`, which makes a text of any two values
    Join,
    /// `<=>`, or `<>=` in older scripts
    Order,
    Equal,
    NotEqual,
    /// `~==`
    Like,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum UnaryOperator {
    /// `!`
    LogicalNot,
    Negate,
    /// `~`
    BitNot,
    /// `+`, which changes nothing
    Plus,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Step {
    /// Whether it adds 1 or subtracts it.
    pub(crate) adds: bool,
    /// Whether it stands before the variable, and so gives its new value.
    pub(crate) is_before: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LogicalOperator {
    And,
    Or,
}
