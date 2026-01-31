//! Type expression parsing for CompiDotSpeed.

use super::Parser;
use crate::ast::*;
use crate::error::{CompileError, CompileResult};
use crate::lexer::Token;

impl<'src> Parser<'src> {
    /// Parse a type expression.
    pub fn parse_type_expr(&mut self) -> CompileResult<TypeExpr> {
        self.parse_function_type()
    }

    /// Parse function type: a -> b -> c
    fn parse_function_type(&mut self) -> CompileResult<TypeExpr> {
        let param = self.parse_simple_type()?;

        if self.match_token(&Token::Arrow) {
            let result = self.parse_function_type()?; // Right-associative
            Ok(TypeExpr::function(param, result))
        } else {
            Ok(param)
        }
    }

    /// Parse a simple type (non-function).
    pub fn parse_simple_type(&mut self) -> CompileResult<TypeExpr> {
        let span = self.current_span();

        match self.peek_token().clone() {
            // Named type: Int, List[Int], Map[String, Int]
            Token::UpperIdent(name) => {
                self.advance();
                let ident = Ident::new(name, span);

                // Check for type arguments
                let args = if self.match_token(&Token::LBracket) {
                    let mut args = Vec::new();
                    loop {
                        args.push(self.parse_type_expr()?);
                        if !self.match_token(&Token::Comma) {
                            break;
                        }
                    }
                    self.expect(&Token::RBracket)?;
                    args
                } else {
                    Vec::new()
                };

                let end = if args.is_empty() {
                    span
                } else {
                    self.previous_span()
                };

                Ok(TypeExpr::new(
                    TypeExprKind::Named { name: ident, args },
                    span.merge(end),
                ))
            }

            // Type variable: a, b (lowercase)
            Token::Ident(name) => {
                self.advance();
                Ok(TypeExpr::var(name, span))
            }

            // Parenthesized type or tuple type: (Int), (Int, String)
            Token::LParen => {
                self.advance();

                // Unit type: ()
                if self.match_token(&Token::RParen) {
                    return Ok(TypeExpr::unit(span.merge(self.previous_span())));
                }

                let first = self.parse_type_expr()?;

                // Check for tuple
                if self.match_token(&Token::Comma) {
                    let mut elements = vec![first];
                    loop {
                        elements.push(self.parse_type_expr()?);
                        if !self.match_token(&Token::Comma) {
                            break;
                        }
                    }
                    self.expect(&Token::RParen)?;
                    return Ok(TypeExpr::tuple(elements, span.merge(self.previous_span())));
                }

                self.expect(&Token::RParen)?;
                Ok(first)
            }

            // List type: [Int]
            Token::LBracket => {
                self.advance();
                let elem = self.parse_type_expr()?;
                self.expect(&Token::RBracket)?;
                Ok(TypeExpr::list(elem, span.merge(self.previous_span())))
            }

            // Record type: { name: String, age: Int }
            Token::LBrace => {
                self.advance();

                let mut fields = Vec::new();
                let mut rest = None;

                if !self.check(&Token::RBrace) {
                    loop {
                        let name = self.parse_ident()?;
                        self.expect(&Token::Colon)?;
                        let ty = self.parse_type_expr()?;
                        fields.push((name, ty));

                        if !self.match_token(&Token::Comma) {
                            break;
                        }

                        // Check for extensible record: { name: String | r }
                        if self.match_token(&Token::Bar) {
                            rest = Some(self.parse_ident()?);
                            break;
                        }
                    }
                }

                self.expect(&Token::RBrace)?;
                Ok(TypeExpr::new(
                    TypeExprKind::Record { fields, rest },
                    span.merge(self.previous_span()),
                ))
            }

            // Type hole: _
            Token::Underscore => {
                self.advance();
                Ok(TypeExpr::new(TypeExprKind::Hole, span))
            }

            _ => Err(CompileError::parser(
                span,
                format!(
                    "expected type, found {}",
                    self.peek_token().description()
                ),
            )
            .with_note("Types include: Int, String, Bool, [T], (T, U), T -> U")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Parser;
    use crate::lexer::Token;

    fn parse_type(source: &str) -> crate::ast::TypeExpr {
        let full_source = format!("let x: {} = 0", source);
        let mut parser = Parser::new(&full_source);
        parser.expect(&Token::Let).unwrap();
        parser.parse_ident().unwrap();
        parser.expect(&Token::Colon).unwrap();
        parser.parse_type_expr().unwrap()
    }

    #[test]
    fn test_simple_type() {
        let ty = parse_type("Int");
        assert!(matches!(ty.kind, crate::ast::TypeExprKind::Named { .. }));
    }

    #[test]
    fn test_generic_type() {
        let ty = parse_type("List[Int]");
        if let crate::ast::TypeExprKind::Named { args, .. } = &ty.kind {
            assert_eq!(args.len(), 1);
        } else {
            panic!("Expected named type");
        }
    }

    #[test]
    fn test_function_type() {
        let ty = parse_type("Int -> String");
        assert!(matches!(ty.kind, crate::ast::TypeExprKind::Function { .. }));
    }

    #[test]
    fn test_tuple_type() {
        let ty = parse_type("(Int, String)");
        assert!(matches!(ty.kind, crate::ast::TypeExprKind::Tuple(_)));
    }

    #[test]
    fn test_list_type() {
        let ty = parse_type("[Int]");
        assert!(matches!(ty.kind, crate::ast::TypeExprKind::List(_)));
    }
}
