//! Classes, functions, constants and enumerations.

use super::reader::{Parsed, Reader};
use super::statement::starts_statement;
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{
    BinaryOperator, Body, Class, Constant, Expression, ExpressionId, ExpressionKind, Function,
    Name, Parameter, Root, Tree, TypeName, is_unsupported_type,
};
use crate::error::quoted;
use crate::source::Span;

impl<'text> Reader<'text, '_> {
    /// Reads the whole script.
    pub(super) fn tree(mut self) -> Tree<'text> {
        let mut tree = Tree::default();
        while let Some(kind) = self.peek() {
            let result = match kind {
                TokenKind::Keyword(Keyword::Class) => self.class(&mut tree),
                TokenKind::Keyword(Keyword::Const) => {
                    let constant = self.constant(&mut tree.values);
                    constant.map(|it| tree.constants.push(it))
                }
                TokenKind::Keyword(Keyword::Enum) => {
                    let name = self.enumeration(&mut tree.constants, &mut tree.values);
                    name.map(|it| tree.enumerations.push(it))
                }
                TokenKind::Keyword(Keyword::Extend | Keyword::Mixin | Keyword::Struct) => {
                    self.unsupported()
                }
                TokenKind::Unreadable => {
                    self.advance();
                    continue;
                }
                TokenKind::Identifier(word) if word.eq_ignore_ascii_case("version") => {
                    let _reported: Parsed<()> = self.unsupported();
                    self.advance();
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

    fn class(&mut self, tree: &mut Tree<'text>) -> Parsed<()> {
        self.advance();
        let name = self.name("the name of the class")?;
        // Without brackets, the class is the whole rest of the script.
        let has_brackets = !self.accept(Sign::Semicolon);
        if has_brackets {
            if matches!(
                self.peek(),
                Some(TokenKind::Keyword(_) | TokenKind::Sign(Sign::Colon))
            ) {
                return self.unsupported();
            }
            self.expect(Sign::LeftCurly, "`{`")?;
        }
        let braces = self.braces;
        let mut class = Class {
            name,
            constants: Vec::new(),
            enumerations: Vec::new(),
            functions: Vec::new(),
        };
        while !(has_brackets && self.is_at(Sign::RightCurly)) {
            if self.peek().is_none() {
                if has_brackets {
                    let _reported: Parsed<()> = self.unexpected("`}` at the end of the class");
                }
                break;
            }
            let result = match self.peek() {
                Some(TokenKind::Keyword(Keyword::Const)) => {
                    let constant = self.constant(&mut tree.values);
                    constant.map(|it| class.constants.push(it))
                }
                Some(TokenKind::Keyword(Keyword::Enum)) => {
                    let name = self.enumeration(&mut class.constants, &mut tree.values);
                    name.map(|it| class.enumerations.push(it))
                }
                _ => self
                    .function(&mut tree.values)
                    .map(|it| class.functions.push(it)),
            };
            if result.is_err() {
                self.skip_declaration(braces);
            }
        }
        if has_brackets {
            self.advance();
        }
        tree.classes.push(class);
        Ok(())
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

    /// Reads a function. The default values of its parameters go to `values`.
    fn function(&mut self, values: &mut Body<'text>) -> Parsed<Function<'text>> {
        let (mut is_static, mut is_native) = (false, false);
        loop {
            if self.accept_keyword(Keyword::Static) {
                is_static = true;
            } else if self.accept_keyword(Keyword::Native) {
                is_native = true;
            } else {
                break;
            }
        }
        if let Some(TokenKind::Keyword(word)) = self.peek()
            && !starts_statement(word)
        {
            return self.unsupported();
        }
        let mut results = vec![self.type_name("a function")?];
        while self.accept(Sign::Comma) {
            results.push(self.type_name("the type of another result")?);
        }
        let name = self.name("the name of the function")?;
        if let Some(TokenKind::Sign(
            Sign::Semicolon | Sign::Comma | Sign::Assign | Sign::LeftSquare,
        )) = self.peek()
        {
            return self.fail("a variable in a class is not supported yet");
        }
        self.expect(Sign::LeftRound, "`(`")?;
        let parameters = self.parameters(values)?;
        if let Some(TokenKind::Keyword(Keyword::Const | Keyword::Unsafe)) = self.peek() {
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
            is_static,
            is_native,
            results,
            parameters,
            body,
        })
    }

    /// Reads parameters up to the closing bracket.
    fn parameters(&mut self, values: &mut Body<'text>) -> Parsed<Vec<Parameter<'text>>> {
        let mut parameters = Vec::new();
        if self.accept(Sign::RightRound) {
            return Ok(parameters);
        }
        loop {
            if let Some(
                TokenKind::Keyword(Keyword::Class | Keyword::In | Keyword::Let | Keyword::Out)
                | TokenKind::Sign(Sign::Ellipsis),
            ) = self.peek()
            {
                return self.unsupported();
            }
            let type_name = self.type_name("the type of a parameter")?;
            if parameters.is_empty()
                && matches!(type_name, TypeName::Void)
                && self.accept(Sign::RightRound)
            {
                return Ok(parameters);
            }
            if self.is_at(Sign::And) {
                return self.unsupported();
            }
            let name = self.name("the name of the parameter")?;
            let default = if self.accept(Sign::Assign) {
                Some(self.expression(values)?)
            } else {
                None
            };
            parameters.push(Parameter {
                type_name,
                name,
                default,
            });
            if !self.accept(Sign::Comma) {
                self.expect(Sign::RightRound, "`,` or `)`")?;
                return Ok(parameters);
            }
        }
    }

    pub(super) fn type_name(&mut self, expected: &str) -> Parsed<TypeName<'text>> {
        let Some(TokenKind::Identifier(word)) = self.peek() else {
            return self.unexpected(expected);
        };
        if is_unsupported_type(word) {
            return self.fail(&format!("the type {} is not supported yet", quoted(word)));
        }
        let span = self.span();
        let found = TypeName::find(word).unwrap_or(TypeName::Named(Name { text: word, span }));
        self.advance();
        if self.is_at(Sign::LeftSquare) {
            return self.unsupported();
        }
        Ok(found)
    }
}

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
