//! Parser for CompiDotSpeed.
//!
//! The parser converts a token stream into an Abstract Syntax Tree (AST).
//! It uses recursive descent with error recovery for helpful diagnostics.

mod expr;
mod pattern;
mod types;

pub use expr::*;
pub use pattern::*;
pub use types::*;

use crate::ast::*;
use crate::error::{CompileError, CompileResult, Diagnostics, Span};
use crate::lexer::{Lexer, SpannedToken, Token};

/// The parser state.
pub struct Parser<'src> {
    source: &'src str,
    tokens: Vec<SpannedToken>,
    pos: usize,
    diagnostics: Diagnostics,
}

impl<'src> Parser<'src> {
    /// Create a new parser from source code.
    pub fn new(source: &'src str) -> Self {
        let lexer = Lexer::new(source);
        let (tokens, errors) = lexer.tokenize();

        let mut diagnostics = Diagnostics::new();
        for error in errors {
            diagnostics.error(error);
        }

        Self {
            source,
            tokens,
            pos: 0,
            diagnostics,
        }
    }

    /// Parse a complete program.
    pub fn parse_program(mut self) -> (Program, Diagnostics) {
        let start = self.current_span();
        let mut items = Vec::new();

        while !self.is_at_end() {
            match self.parse_item() {
                Ok(item) => items.push(item),
                Err(e) => {
                    self.diagnostics.error(e);
                    self.synchronize();
                }
            }
        }

        let end = self.previous_span();
        let span = start.merge(end);

        (Program::new(items, span), self.diagnostics)
    }

    /// Parse a single item (for REPL).
    pub fn parse_single(mut self) -> (Option<Item>, Diagnostics) {
        if self.is_at_end() {
            return (None, self.diagnostics);
        }

        match self.parse_item() {
            Ok(item) => (Some(item), self.diagnostics),
            Err(e) => {
                self.diagnostics.error(e);
                (None, self.diagnostics)
            }
        }
    }

    /// Parse a top-level item.
    fn parse_item(&mut self) -> CompileResult<Item> {
        // Check for export modifier
        let exported = self.match_token(&Token::Export);

        match self.peek_token() {
            Token::Let => self.parse_let_item(exported),
            Token::Fun => self.parse_function_item(exported),
            Token::Type => self.parse_type_item(exported),
            Token::Module => self.parse_module_item(),
            Token::Import => self.parse_import_item(),
            _ => {
                if exported {
                    return Err(CompileError::parser(
                        self.current_span(),
                        "expected 'let', 'fun', or 'type' after 'export'",
                    ));
                }
                // Parse as expression
                let expr = self.parse_expr()?;
                Ok(Item::Expr(expr))
            }
        }
    }

    /// Parse a let binding item.
    fn parse_let_item(&mut self, exported: bool) -> CompileResult<Item> {
        let start = self.current_span();
        self.expect(&Token::Let)?;

        let pattern = self.parse_pattern()?;

        let type_annotation = if self.match_token(&Token::Colon) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        self.expect(&Token::Eq)?;
        let value = self.parse_expr()?;

        let span = start.merge(value.span);

        Ok(Item::Let(LetBinding {
            pattern,
            type_annotation,
            value,
            exported,
            span,
        }))
    }

    /// Parse a function definition.
    fn parse_function_item(&mut self, exported: bool) -> CompileResult<Item> {
        let start = self.current_span();
        self.expect(&Token::Fun)?;

        let name = self.parse_ident()?;

        let mut params = Vec::new();
        while !self.check(&Token::Eq) && !self.check(&Token::Colon) && !self.is_at_end() {
            params.push(self.parse_simple_pattern()?);
        }

        let return_type = if self.match_token(&Token::Colon) {
            Some(self.parse_type_expr()?)
        } else {
            None
        };

        self.expect(&Token::Eq)?;
        let body = self.parse_expr()?;

        let span = start.merge(body.span);

        Ok(Item::Function(FunctionDef {
            name,
            params,
            return_type,
            body,
            exported,
            span,
        }))
    }

    /// Parse a type definition.
    fn parse_type_item(&mut self, exported: bool) -> CompileResult<Item> {
        let start = self.current_span();
        self.expect(&Token::Type)?;

        let name = self.parse_upper_ident()?;

        // Parse type parameters
        let mut type_params = Vec::new();
        if self.match_token(&Token::LBracket) {
            loop {
                type_params.push(self.parse_ident()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::RBracket)?;
        }

        self.expect(&Token::Eq)?;

        // Parse type body
        let variants = if self.check(&Token::Bar) || self.check_upper_ident() {
            // Sum type
            let mut variants = Vec::new();

            // First variant might not have leading |
            if self.check_upper_ident() {
                variants.push(self.parse_variant()?);
            }

            while self.match_token(&Token::Bar) {
                variants.push(self.parse_variant()?);
            }

            TypeBody::Sum(variants)
        } else if self.check(&Token::LBrace) {
            // Record type
            self.advance();
            let mut fields = Vec::new();

            if !self.check(&Token::RBrace) {
                loop {
                    let field_name = self.parse_ident()?;
                    self.expect(&Token::Colon)?;
                    let ty = self.parse_type_expr()?;
                    let span = field_name.span.merge(ty.span);
                    fields.push(RecordField {
                        name: field_name,
                        ty,
                        span,
                    });

                    if !self.match_token(&Token::Comma) {
                        break;
                    }
                }
            }

            self.expect(&Token::RBrace)?;
            TypeBody::Record(fields)
        } else {
            // Type alias
            let ty = self.parse_type_expr()?;
            TypeBody::Alias(ty)
        };

        let end = self.previous_span();
        let span = start.merge(end);

        Ok(Item::TypeDef(TypeDef {
            name,
            type_params,
            variants,
            exported,
            span,
        }))
    }

    /// Parse a type variant.
    fn parse_variant(&mut self) -> CompileResult<Variant> {
        let name = self.parse_upper_ident()?;
        let start = name.span;

        let mut fields = Vec::new();
        while self.peek_token().can_start_expr()
            && !self.check(&Token::Bar)
            && !self.check(&Token::Eof)
        {
            // Check if this looks like a type, not an expression
            if self.check_upper_ident() || self.check(&Token::LParen) || self.check(&Token::LBracket) {
                fields.push(self.parse_simple_type()?);
            } else {
                break;
            }
        }

        let end = if fields.is_empty() {
            start
        } else {
            fields.last().unwrap().span
        };

        Ok(Variant {
            name,
            fields,
            span: start.merge(end),
        })
    }

    /// Parse a module declaration.
    fn parse_module_item(&mut self) -> CompileResult<Item> {
        let start = self.current_span();
        self.expect(&Token::Module)?;

        let name = self.parse_upper_ident()?;
        let span = start.merge(name.span);

        Ok(Item::Module(ModuleDecl { name, span }))
    }

    /// Parse an import declaration.
    fn parse_import_item(&mut self) -> CompileResult<Item> {
        let start = self.current_span();
        self.expect(&Token::Import)?;

        // Parse module path
        let mut path = vec![self.parse_upper_ident()?];
        while self.match_token(&Token::Dot) {
            path.push(self.parse_upper_ident()?);
        }

        // Parse import items
        let items = if self.match_token(&Token::LParen) {
            let mut items = Vec::new();
            loop {
                items.push(self.parse_ident()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::RParen)?;
            ImportItems::Selected(items)
        } else {
            ImportItems::All
        };

        // Parse alias
        let alias = if self.match_token(&Token::As) {
            Some(self.parse_upper_ident()?)
        } else {
            None
        };

        let end = self.previous_span();
        let span = start.merge(end);

        Ok(Item::Import(ImportDecl {
            path,
            items,
            alias,
            span,
        }))
    }

    // ==================== Helper Methods ====================

    /// Get the current token.
    fn peek_token(&self) -> &Token {
        self.tokens.get(self.pos).map(|t| &t.token).unwrap_or(&Token::Eof)
    }

    /// Get the current span.
    fn current_span(&self) -> Span {
        self.tokens
            .get(self.pos)
            .map(|t| t.span)
            .unwrap_or_else(|| Span::new(self.source.len(), self.source.len()))
    }

    /// Get the previous span.
    fn previous_span(&self) -> Span {
        if self.pos > 0 {
            self.tokens[self.pos - 1].span
        } else {
            Span::new(0, 0)
        }
    }

    /// Check if we're at the end.
    fn is_at_end(&self) -> bool {
        matches!(self.peek_token(), Token::Eof)
    }

    /// Check if current token matches.
    fn check(&self, token: &Token) -> bool {
        std::mem::discriminant(self.peek_token()) == std::mem::discriminant(token)
    }

    /// Check if current token is an uppercase identifier.
    fn check_upper_ident(&self) -> bool {
        matches!(self.peek_token(), Token::UpperIdent(_))
    }

    /// Advance to the next token.
    fn advance(&mut self) -> &SpannedToken {
        if !self.is_at_end() {
            self.pos += 1;
        }
        &self.tokens[self.pos - 1]
    }

    /// Consume if matches, return whether it matched.
    fn match_token(&mut self, token: &Token) -> bool {
        if self.check(token) {
            self.advance();
            true
        } else {
            false
        }
    }

    /// Expect a specific token.
    fn expect(&mut self, token: &Token) -> CompileResult<&SpannedToken> {
        if self.check(token) {
            Ok(self.advance())
        } else {
            Err(CompileError::parser(
                self.current_span(),
                format!(
                    "expected {}, found {}",
                    token.description(),
                    self.peek_token().description()
                ),
            ))
        }
    }

    /// Parse a lowercase identifier.
    fn parse_ident(&mut self) -> CompileResult<Ident> {
        match self.peek_token().clone() {
            Token::Ident(name) => {
                let span = self.current_span();
                self.advance();
                Ok(Ident::new(name, span))
            }
            _ => Err(CompileError::parser(
                self.current_span(),
                format!(
                    "expected identifier, found {}",
                    self.peek_token().description()
                ),
            )),
        }
    }

    /// Parse an uppercase identifier.
    fn parse_upper_ident(&mut self) -> CompileResult<Ident> {
        match self.peek_token().clone() {
            Token::UpperIdent(name) => {
                let span = self.current_span();
                self.advance();
                Ok(Ident::new(name, span))
            }
            _ => Err(CompileError::parser(
                self.current_span(),
                format!(
                    "expected type name, found {}",
                    self.peek_token().description()
                ),
            )),
        }
    }

    /// Synchronize after an error.
    fn synchronize(&mut self) {
        self.advance();

        while !self.is_at_end() {
            // Stop at statement boundaries
            match self.peek_token() {
                Token::Let | Token::Fun | Token::Type | Token::Module | Token::Import => return,
                _ => {}
            }

            self.advance();
        }
    }
}

/// Parse source code into an AST.
pub fn parse(source: &str) -> (Program, Diagnostics) {
    Parser::new(source).parse_program()
}

/// Parse a single expression (for REPL).
pub fn parse_expr(source: &str) -> CompileResult<Expr> {
    let mut parser = Parser::new(source);
    parser.parse_expr()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_ok(source: &str) -> Program {
        let (program, diagnostics) = parse(source);
        if diagnostics.has_errors() {
            for err in diagnostics.errors() {
                eprintln!("{}", err.render("test", source));
            }
            panic!("Parse failed with errors");
        }
        program
    }

    #[test]
    fn test_parse_let() {
        let program = parse_ok("let x = 42");
        assert_eq!(program.items.len(), 1);
        assert!(matches!(program.items[0], Item::Let(_)));
    }

    #[test]
    fn test_parse_function() {
        let program = parse_ok("fun double x = x * 2");
        assert_eq!(program.items.len(), 1);
        assert!(matches!(program.items[0], Item::Function(_)));
    }

    #[test]
    fn test_parse_expression() {
        let program = parse_ok("1 + 2 * 3");
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn test_parse_lambda() {
        let program = parse_ok("let f = x -> x + 1");
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn test_parse_if() {
        let program = parse_ok("if true then 1 else 2");
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn test_parse_list() {
        let program = parse_ok("[1, 2, 3]");
        assert_eq!(program.items.len(), 1);
    }

    #[test]
    fn test_parse_say() {
        let program = parse_ok("say \"Hello\"");
        assert_eq!(program.items.len(), 1);
    }
}
