//! Classes, functions, constants and enumerations.

use super::reader::{Parsed, Reader};
use super::statement::starts_statement;
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{
    BinaryOperator, Body, Class, Constant, Expression, ExpressionId, ExpressionKind, Field,
    Function, Mixin, Modifier, Modifiers, Name, Parameter, Root, Sizes, Tree, TypeName,
    is_unsupported_type,
};
use crate::error::quoted;
use crate::source::Span;

/// The word before the type of the elements, as in `Array<int>`.
pub(super) const ARRAY: &str = "array";

/// What a class or struct is read as.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Form {
    Whole,
    /// Behind `extend`
    Extension,
    /// Behind `mixin`
    Mixin,
}

/// The words that can stand behind the name of a class and its parent.
const CLASS_MODIFIERS: &[(Keyword, Modifier)] = &[
    (Keyword::Abstract, Modifier::Abstract),
    (Keyword::Final, Modifier::Final),
];

/// The words that can stand before a field or function. Not each fits both.
const MEMBER_MODIFIERS: &[(Keyword, Modifier)] = &[
    (Keyword::Abstract, Modifier::Abstract),
    (Keyword::Final, Modifier::Final),
    (Keyword::Native, Modifier::Native),
    (Keyword::Override, Modifier::Override),
    (Keyword::Private, Modifier::Private),
    (Keyword::Protected, Modifier::Protected),
    (Keyword::Static, Modifier::Static),
    (Keyword::VarArg, Modifier::VarArg),
    (Keyword::Virtual, Modifier::Virtual),
];

impl<'text> Reader<'text, '_> {
    /// Reads the whole script.
    pub(super) fn tree(mut self) -> Tree<'text> {
        let mut tree = Tree::default();
        while let Some(kind) = self.peek() {
            let result = match kind {
                TokenKind::Keyword(Keyword::Class | Keyword::Struct) => {
                    let class = self.class(Form::Whole, &mut tree.values);
                    class.map(|it| tree.classes.push(it))
                }
                TokenKind::Keyword(Keyword::Extend) => {
                    self.advance();
                    let class = self.class(Form::Extension, &mut tree.values);
                    class.map(|it| tree.extensions.push(it))
                }
                TokenKind::Keyword(Keyword::Mixin) => {
                    let start = self.span();
                    self.advance();
                    let mut values = Body::default();
                    let class = self.class(Form::Mixin, &mut values);
                    let Span { start, end } = self.span_from(start);
                    let length = (end - start) as usize;
                    class.map(|class| {
                        tree.mixins.push(Mixin {
                            class,
                            values,
                            length,
                        });
                    })
                }
                TokenKind::Keyword(Keyword::Const) => {
                    let constant = self.constant(&mut tree.values);
                    constant.map(|it| tree.constants.push(it))
                }
                TokenKind::Keyword(Keyword::Enum) => {
                    let name = self.enumeration(&mut tree.constants, &mut tree.values);
                    name.map(|it| tree.enumerations.push(it))
                }
                TokenKind::Unreadable => {
                    self.advance();
                    self.skip_text();
                    continue;
                }
                TokenKind::Keyword(Keyword::Version) => {
                    let _reported: Parsed<()> = self.unsupported();
                    self.advance();
                    self.skip_text();
                    continue;
                }
                _ => self.unexpected("a class"),
            };
            if result.is_err() {
                self.skip_declaration(0);
                self.accept(Sign::Semicolon);
            }
        }
        tree
    }

    /// Skips the text that belongs to something unsupported before it.
    fn skip_text(&mut self) {
        if let Some(TokenKind::Text(_)) = self.peek() {
            self.advance();
        }
    }

    /// Reads a class or struct from the word that says which. The values of its
    /// constants and parameters go to `values`.
    fn class(&mut self, form: Form, values: &mut Body<'text>) -> Parsed<Class<'text>> {
        let is_struct = form != Form::Mixin && self.accept_keyword(Keyword::Struct);
        if !is_struct && !self.accept_keyword(Keyword::Class) {
            return self.unexpected(match form {
                Form::Mixin => "`class`",
                _ => "`class` or `struct`",
            });
        }
        let name = self.name(if is_struct {
            "the name of the struct"
        } else {
            "the name of the class"
        })?;
        let (mut parent, mut modifiers) = (None, Modifiers::default());
        if form == Form::Whole && !is_struct {
            if self.accept(Sign::Colon) {
                parent = Some(self.name("the name of the parent class")?);
            }
            modifiers = self.modifiers(CLASS_MODIFIERS);
        }
        // Without brackets, the class is the whole rest of the script.
        let can_be_open = form != Form::Mixin && !is_struct;
        let has_brackets = !(can_be_open && self.accept(Sign::Semicolon));
        if has_brackets {
            if let Some(TokenKind::Keyword(_)) = self.peek() {
                return self.unsupported();
            }
            self.expect(Sign::LeftCurly, "`{`")?;
        }
        let braces = self.braces;
        let mut class = Class {
            name,
            is_struct,
            parent,
            modifiers,
            constants: Vec::new(),
            enumerations: Vec::new(),
            fields: Vec::new(),
            functions: Vec::new(),
            mixins: Vec::new(),
            structs: Vec::new(),
        };
        while !(has_brackets && self.is_at(Sign::RightCurly)) {
            if self.peek().is_none() {
                if has_brackets {
                    let _reported: Parsed<()> = self.unexpected(if is_struct {
                        "`}` at the end of the struct"
                    } else {
                        "`}` at the end of the class"
                    });
                }
                break;
            }
            let result = match self.peek() {
                Some(TokenKind::Keyword(Keyword::Const)) => {
                    let constant = self.constant(values);
                    constant.map(|it| class.constants.push(it))
                }
                Some(TokenKind::Keyword(Keyword::Enum)) => {
                    let name = self.enumeration(&mut class.constants, values);
                    name.map(|it| class.enumerations.push(it))
                }
                Some(TokenKind::Keyword(Keyword::Mixin)) => match (form, is_struct) {
                    (Form::Mixin, _) => self.fail("a mixin cannot take in another one"),
                    (_, true) => self.fail("a struct cannot take in a mixin"),
                    _ => self.taken_mixin().map(|it| class.mixins.push(it)),
                },
                Some(TokenKind::Keyword(Keyword::Struct)) if is_struct => {
                    self.fail("a struct cannot be declared within another one")
                }
                Some(TokenKind::Keyword(Keyword::Struct)) => {
                    let inner = self.class(Form::Whole, values);
                    inner.map(|it| class.structs.push(it))
                }
                _ => self.member(&mut class, values),
            };
            if result.is_err() {
                self.skip_declaration(braces);
            }
        }
        if has_brackets {
            self.advance();
        }
        if is_struct {
            self.accept(Sign::Semicolon);
        }
        Ok(class)
    }

    /// Reads `mixin name;` within a class.
    fn taken_mixin(&mut self) -> Parsed<Name<'text>> {
        self.advance();
        let name = self.name("the name of the mixin")?;
        self.expect(Sign::Semicolon, "`;`")?;
        Ok(name)
    }

    /// Reads a constant, whose value goes to `values`.
    fn constant(&mut self, values: &mut Body<'text>) -> Parsed<Constant<'text>> {
        self.advance();
        let name = self.name("the name of the constant")?;
        self.expect(Sign::Assign, "`=`")?;
        let value = self.expression(values)?;
        self.expect(Sign::Semicolon, "`;`")?;
        Ok(Constant {
            name,
            value,
            is_enumerator: false,
        })
    }

    /// Reads an enumeration, whose names become constants.
    fn enumeration(
        &mut self,
        constants: &mut Vec<Constant<'text>>,
        values: &mut Body<'text>,
    ) -> Parsed<Name<'text>> {
        self.advance();
        let enumeration = self.name("the name of the enumeration")?;
        if self.accept(Sign::Colon) {
            // It only limits what a field can hold.
            match self.peek() {
                Some(TokenKind::Identifier(word)) if is_integer_type(word) => self.advance(),
                _ => return self.unexpected("a type of whole numbers"),
            }
        }
        self.expect(Sign::LeftCurly, "`{`")?;
        let mut previous: Option<Name<'text>> = None;
        while !self.accept(Sign::RightCurly) {
            let name = self.name("a name")?;
            let value = if self.accept(Sign::Assign) {
                self.expression(values)?
            } else {
                following(previous, name.span, values)
            };
            constants.push(Constant {
                name,
                value,
                is_enumerator: true,
            });
            previous = Some(name);
            if !self.accept(Sign::Comma) && !self.is_at(Sign::RightCurly) {
                return self.unexpected("`,` or `}`");
            }
        }
        self.accept(Sign::Semicolon);
        Ok(enumeration)
    }

    fn modifiers(&mut self, allowed: &[(Keyword, Modifier)]) -> Modifiers {
        let mut modifiers = Modifiers::default();
        while let Some(TokenKind::Keyword(word)) = self.peek()
            && let Some(&(_, modifier)) = allowed.iter().find(|it| it.0 == word)
        {
            modifiers.0.push((modifier, self.span()));
            self.advance();
        }
        modifiers
    }

    /// Reads a function, or fields declared together.
    fn member(&mut self, class: &mut Class<'text>, values: &mut Body<'text>) -> Parsed<()> {
        let modifiers = self.modifiers(MEMBER_MODIFIERS);
        if let Some(TokenKind::Keyword(word)) = self.peek()
            && !starts_statement(word)
        {
            return self.unsupported();
        }
        let start = self.span();
        let mut results = vec![self.type_name("a variable or function")?];
        let brackets = self.span();
        let sizes = self.sizes(values)?;
        while self.accept(Sign::Comma) {
            results.push(self.type_name("the type of another result")?);
        }
        let name = self.name("the name of a variable or function")?;
        if self.accept(Sign::LeftRound) {
            if !matches!(sizes, Sizes::One) {
                return self.report(brackets, "a function cannot give an array");
            }
            let function = self.function(name, modifiers, results, values)?;
            class.functions.push(function);
            return Ok(());
        }
        let message = match results[..] {
            [TypeName::Void] => "a variable cannot be `void`",
            [type_name] => return self.fields(class, name, modifiers, (type_name, sizes), values),
            _ => "variables declared together have only one type",
        };
        self.report(start, message)
    }

    /// Reads the rest of fields declared together, behind the first name.
    fn fields(
        &mut self,
        class: &mut Class<'text>,
        mut name: Name<'text>,
        modifiers: Modifiers,
        (type_name, inner): (TypeName<'text>, Sizes),
        values: &mut Body<'text>,
    ) -> Parsed<()> {
        loop {
            let brackets = self.span();
            // In `int[2] a[3]`, each of the 3 has 2 numbers.
            let sizes = match (self.sizes(values)?, inner.clone()) {
                (Sizes::Given(mut outer), Sizes::Given(inner)) => {
                    outer.extend(inner);
                    Sizes::Given(outer)
                }
                (Sizes::One, sizes) | (sizes, Sizes::One) => sizes,
                _ => return self.report(brackets, ONLY_OPEN),
            };
            if self.is_at(Sign::Assign) {
                return self.fail("a variable of a class cannot have a value here");
            }
            class.fields.push(Field {
                name,
                type_name,
                sizes,
                modifiers: modifiers.clone(),
            });
            if !self.accept(Sign::Comma) {
                return self.expect(Sign::Semicolon, "`,` or `;`");
            }
            name = self.name("the name of another variable")?;
        }
    }

    /// Reads a function behind its opening bracket. The default values of its
    /// parameters go to `values`.
    fn function(
        &mut self,
        name: Name<'text>,
        mut modifiers: Modifiers,
        results: Vec<TypeName<'text>>,
        values: &mut Body<'text>,
    ) -> Parsed<Function<'text>> {
        let (parameters, further) = self.parameters(values)?;
        let span = self.span();
        if self.accept_keyword(Keyword::Const) {
            modifiers.0.push((Modifier::Const, span));
        }
        if let Some(TokenKind::Keyword(Keyword::Unsafe)) = self.peek() {
            return self.unsupported();
        }
        let body = if self.accept(Sign::Semicolon) {
            None
        } else {
            if !self.is_at(Sign::LeftCurly) {
                return self.unexpected("`{` or `;`");
            }
            Some(self.body()?)
        };
        Ok(Function {
            name,
            modifiers,
            results,
            parameters,
            further,
            body,
        })
    }

    /// Reads parameters up to the closing bracket, and `...` behind them.
    fn parameters(
        &mut self,
        values: &mut Body<'text>,
    ) -> Parsed<(Vec<Parameter<'text>>, Option<Span>)> {
        let mut parameters = Vec::new();
        if self.accept(Sign::RightRound) {
            return Ok((parameters, None));
        }
        loop {
            let span = self.span();
            if !parameters.is_empty() && self.accept(Sign::Ellipsis) {
                self.expect(Sign::RightRound, "`)`")?;
                return Ok((parameters, Some(span)));
            }
            let mut is_out = false;
            // `in` says what is so anyway.
            while let Some(TokenKind::Keyword(word @ (Keyword::In | Keyword::Out))) = self.peek() {
                is_out |= word == Keyword::Out;
                self.advance();
            }
            if let Some(TokenKind::Keyword(Keyword::Class | Keyword::Let)) = self.peek() {
                return self.unsupported();
            }
            let type_name = self.type_name("the type of a parameter")?;
            if parameters.is_empty()
                && !is_out
                && matches!(type_name, TypeName::Void)
                && self.accept(Sign::RightRound)
            {
                return Ok((parameters, None));
            }
            // An older way to write `out`.
            is_out |= self.accept(Sign::And);
            let name = self.name("the name of the parameter")?;
            let default = if self.accept(Sign::Assign) {
                Some(self.expression(values)?)
            } else {
                None
            };
            parameters.push(Parameter {
                type_name,
                name,
                is_out,
                default,
            });
            if !self.accept(Sign::Comma) {
                self.expect(Sign::RightRound, "`,` or `)`")?;
                return Ok((parameters, None));
            }
        }
    }

    pub(super) fn type_name(&mut self, expected: &str) -> Parsed<TypeName<'text>> {
        let Some(TokenKind::Identifier(word)) = self.peek() else {
            return self.unexpected(expected);
        };
        if word.eq_ignore_ascii_case(ARRAY) {
            return self.array();
        }
        if is_unsupported_type(word) {
            return self.fail(&format!("the type {} is not supported yet", quoted(word)));
        }
        let span = self.span();
        self.advance();
        Ok(TypeName::of(Name { text: word, span }))
    }

    /// Reads `Array<type>`.
    fn array(&mut self) -> Parsed<TypeName<'text>> {
        self.advance();
        self.expect(Sign::Less, "`<` and the type of the elements")?;
        if let Some(TokenKind::Identifier(word)) = self.peek()
            && word.eq_ignore_ascii_case(ARRAY)
        {
            return self.fail("an array cannot hold arrays");
        }
        if let Some(TokenKind::Keyword(Keyword::Class)) = self.peek() {
            return self.unsupported();
        }
        let span = self.span();
        let text = self.next_text();
        // Reports one that is not supported yet.
        self.type_name("the type of the elements")?;
        self.expect(Sign::Greater, "`>`")?;
        Ok(TypeName::Array(Name { text, span }))
    }

    /// Reads what stands in square brackets behind a name or type, if anything does.
    pub(super) fn sizes(&mut self, body: &mut Body<'text>) -> Parsed<Sizes> {
        let (mut sizes, mut is_open) = (Vec::new(), false);
        let start = self.span();
        while self.accept(Sign::LeftSquare) {
            if is_open || !sizes.is_empty() && self.is_at(Sign::RightSquare) {
                return self.report(start, ONLY_OPEN);
            }
            if self.accept(Sign::RightSquare) {
                is_open = true;
            } else {
                sizes.push(self.expression(body)?);
                self.expect(Sign::RightSquare, "`]`")?;
            }
        }
        Ok(if is_open {
            Sizes::Open
        } else if sizes.is_empty() {
            Sizes::One
        } else {
            Sizes::Given(sizes)
        })
    }
}

const ONLY_OPEN: &str = "`[]` cannot stand beside other sizes";

/// The types that may stand behind an enumeration.
fn is_integer_type(word: &str) -> bool {
    let types = [
        "sbyte", "byte", "short", "ushort", "int8", "uint8", "int16", "uint16", "int", "uint",
    ];
    types.iter().any(|it| it.eq_ignore_ascii_case(word))
}

/// The value of a name in an enumeration that has none of its own: 1 more than
/// that of the one before, or 0 for the first.
fn following<'text>(previous: Option<Name<'text>>, span: Span, values: &mut Body<'text>) -> Root {
    let integer = |value| ExpressionKind::Integer {
        value,
        unsigned: false,
    };
    let first = ExpressionId(values.expressions.len());
    let mut add = |kind| {
        values.expressions.push(Expression { kind, span });
        ExpressionId(values.expressions.len() - 1)
    };
    let id = match previous {
        None => add(integer(0)),
        Some(previous) => {
            let before = add(ExpressionKind::Name(previous.text));
            let one = add(integer(1));
            add(ExpressionKind::Binary(BinaryOperator::Add, before, one))
        }
    };
    Root { id, first }
}
