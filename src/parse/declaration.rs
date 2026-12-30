//! Classes, functions and constants.

use super::reader::{Parsed, Reader};
use super::statement::starts_statement;
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{Body, Class, Constant, Function, Parameter, Tree, TypeName};
use crate::error::quoted;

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
                TokenKind::Keyword(
                    Keyword::Enum | Keyword::Extend | Keyword::Mixin | Keyword::Struct,
                ) => self.unsupported(),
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
            functions: Vec::new(),
        };
        while !(has_brackets && self.is_at(Sign::RightCurly)) {
            if self.peek().is_none() {
                if has_brackets {
                    let _reported: Parsed<()> = self.unexpected("`}` at the end of the class");
                }
                break;
            }
            let result = if self.peek() == Some(TokenKind::Keyword(Keyword::Const)) {
                let constant = self.constant(&mut tree.values);
                constant.map(|it| class.constants.push(it))
            } else {
                self.function().map(|it| class.functions.push(it))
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
        Ok(Constant { name, value })
    }

    fn function(&mut self) -> Parsed<Function<'text>> {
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
        let result = self.type_name("a function")?;
        if self.is_at(Sign::Comma) {
            return self.fail("a function with several results is not supported yet");
        }
        let name = self.name("the name of the function")?;
        if let Some(TokenKind::Sign(
            Sign::Semicolon | Sign::Comma | Sign::Assign | Sign::LeftSquare,
        )) = self.peek()
        {
            return self.fail("a variable in a class is not supported yet");
        }
        self.expect(Sign::LeftRound, "`(`")?;
        let parameters = self.parameters()?;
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
            result,
            parameters,
            body,
        })
    }

    /// Reads parameters up to the closing bracket.
    fn parameters(&mut self) -> Parsed<Vec<Parameter<'text>>> {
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
            if parameters.is_empty() && type_name == TypeName::Void && self.accept(Sign::RightRound)
            {
                return Ok(parameters);
            }
            if self.is_at(Sign::And) {
                return self.unsupported();
            }
            let name = self.name("the name of the parameter")?;
            parameters.push(Parameter { type_name, name });
            if self.is_at(Sign::Assign) {
                return self.fail("a default value is not supported yet");
            }
            if !self.accept(Sign::Comma) {
                self.expect(Sign::RightRound, "`,` or `)`")?;
                return Ok(parameters);
            }
        }
    }

    pub(super) fn type_name(&mut self, expected: &str) -> Parsed<TypeName> {
        let Some(TokenKind::Identifier(word)) = self.peek() else {
            return self.unexpected(expected);
        };
        let Some(found) = TypeName::find(word) else {
            return self.fail(&format!("the type {} is not supported yet", quoted(word)));
        };
        self.advance();
        if self.is_at(Sign::LeftSquare) {
            return self.unsupported();
        }
        Ok(found)
    }
}
