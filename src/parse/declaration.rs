//! Classes, functions and statements.

use super::reader::{Parsed, Reader};
use super::token::{Keyword, Sign, TokenKind};
use super::tree::{Body, Class, ExpressionKind, Function, Parameter, Statement, Tree, TypeName};
use crate::error::quoted;
use crate::source::Span;

impl<'text> Reader<'text, '_> {
    /// Reads the whole script.
    pub(super) fn tree(mut self) -> Tree<'text> {
        let mut tree = Tree::default();
        while let Some(kind) = self.peek() {
            let result = match kind {
                TokenKind::Keyword(Keyword::Class) => self.class(&mut tree),
                TokenKind::Keyword(
                    Keyword::Const
                    | Keyword::Enum
                    | Keyword::Extend
                    | Keyword::Mixin
                    | Keyword::Struct,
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
        let mut functions = Vec::new();
        while !(has_brackets && self.is_at(Sign::RightCurly)) {
            if self.peek().is_none() {
                if has_brackets {
                    let _reported: Parsed<()> = self.unexpected("`}` at the end of the class");
                }
                break;
            }
            match self.function() {
                Ok(function) => functions.push(function),
                Err(_) => self.skip_declaration(braces),
            }
        }
        if has_brackets {
            self.advance();
        }
        tree.classes.push(Class { name, functions });
        Ok(())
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
            self.expect(Sign::LeftCurly, "`{` or `;`")?;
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

    fn type_name(&mut self, expected: &str) -> Parsed<TypeName> {
        let Some(TokenKind::Identifier(word)) = self.peek() else {
            return self.unexpected(expected);
        };
        let types = [("void", TypeName::Void), ("int", TypeName::Int)];
        let Some((_, found)) = types.iter().find(|it| it.0.eq_ignore_ascii_case(word)) else {
            return self.fail(&format!("the type {} is not supported yet", quoted(word)));
        };
        self.advance();
        if self.is_at(Sign::LeftSquare) {
            return self.unsupported();
        }
        Ok(*found)
    }

    /// Reads statements up to the closing bracket.
    fn body(&mut self) -> Parsed<Body<'text>> {
        let mut body = Body::default();
        loop {
            let span = self.span();
            if self.accept(Sign::RightCurly) {
                body.end = span;
                return Ok(body);
            }
            if self.accept(Sign::Semicolon) {
                continue;
            }
            let statement = match self.peek() {
                None => return self.unexpected("`}` at the end of the function"),
                Some(TokenKind::Keyword(Keyword::Return)) => {
                    self.advance();
                    self.results(&mut body, span)?
                }
                Some(TokenKind::Keyword(Keyword::Static)) => {
                    return self.fail("`static` cannot stand in a function yet");
                }
                Some(TokenKind::Keyword(word)) if starts_statement(word) => {
                    return self.unsupported();
                }
                Some(TokenKind::Sign(Sign::LeftCurly)) => return self.unsupported(),
                Some(_) => self.evaluate(&mut body)?,
            };
            self.expect(Sign::Semicolon, "`;`")?;
            body.statements.push(statement);
        }
    }

    /// Reads what follows `return`, which stands at `span`.
    fn results(&mut self, body: &mut Body<'text>, span: Span) -> Parsed<Statement> {
        if self.is_at(Sign::Semicolon) {
            return Ok(Statement::Return(span, None));
        }
        let value = self.expression(body)?;
        if self.is_at(Sign::Comma) {
            return self.fail("several results are not supported yet");
        }
        Ok(Statement::Return(span, Some(value)))
    }

    fn evaluate(&mut self, body: &mut Body<'text>) -> Parsed<Statement> {
        let value = self.expression(body)?;
        let last = body.expressions.last().map(|it| &it.kind);
        // Two names in a row, such as `int damage`.
        if let (Some(ExpressionKind::Name(_)), Some(TokenKind::Identifier(_))) = (last, self.peek())
        {
            return self.fail("a local variable is not supported yet");
        }
        Ok(Statement::Evaluate(value))
    }
}

/// Whether a keyword starts a statement, and so has no place outside of a
/// function.
const fn starts_statement(word: Keyword) -> bool {
    matches!(
        word,
        Keyword::Break
            | Keyword::Case
            | Keyword::Continue
            | Keyword::Do
            | Keyword::Else
            | Keyword::For
            | Keyword::ForEach
            | Keyword::Goto
            | Keyword::If
            | Keyword::Let
            | Keyword::Return
            | Keyword::Switch
            | Keyword::Until
            | Keyword::While
    )
}
