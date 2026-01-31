//! Pattern parsing for CompiDotSpeed.

use super::Parser;
use crate::ast::*;
use crate::error::{CompileError, CompileResult, Span};
use crate::lexer::Token;

impl<'src> Parser<'src> {
    /// Parse a pattern.
    pub fn parse_pattern(&mut self) -> CompileResult<Pattern> {
        self.parse_or_pattern()
    }

    /// Parse or-pattern: a | b | c
    fn parse_or_pattern(&mut self) -> CompileResult<Pattern> {
        let mut pattern = self.parse_cons_pattern()?;

        if self.check(&Token::Bar) {
            let mut patterns = vec![pattern];
            while self.match_token(&Token::Bar) {
                patterns.push(self.parse_cons_pattern()?);
            }

            let start = patterns.first().unwrap().span;
            let end = patterns.last().unwrap().span;
            pattern = Pattern::new(PatternKind::Or(patterns), start.merge(end));
        }

        Ok(pattern)
    }

    /// Parse cons pattern: x :: xs
    fn parse_cons_pattern(&mut self) -> CompileResult<Pattern> {
        let mut pattern = self.parse_annotated_pattern()?;

        if self.match_token(&Token::ColonColon) {
            let tail = self.parse_cons_pattern()?; // Right-associative
            let span = pattern.span.merge(tail.span);
            pattern = Pattern::cons(pattern, tail, span);
        }

        Ok(pattern)
    }

    /// Parse type-annotated pattern: (x : Int)
    fn parse_annotated_pattern(&mut self) -> CompileResult<Pattern> {
        let pattern = self.parse_simple_pattern()?;

        // Type annotation handled in parenthesized pattern
        Ok(pattern)
    }

    /// Parse a simple pattern (atom).
    pub fn parse_simple_pattern(&mut self) -> CompileResult<Pattern> {
        let span = self.current_span();

        match self.peek_token().clone() {
            // Wildcard
            Token::Underscore => {
                self.advance();
                Ok(Pattern::wildcard(span))
            }

            // Variable binding or literal
            Token::Ident(name) => {
                self.advance();
                Ok(Pattern::var(name, span))
            }

            // Constructor pattern
            Token::UpperIdent(_) | Token::Some | Token::None | Token::Ok | Token::Err => {
                let name = match self.peek_token().clone() {
                    Token::UpperIdent(n) => n,
                    Token::Some => "Some".to_string(),
                    Token::None => "None".to_string(),
                    Token::Ok => "Ok".to_string(),
                    Token::Err => "Err".to_string(),
                    _ => unreachable!(),
                };
                self.advance();
                let ident = Ident::new(name, span);

                // Parse constructor arguments
                let mut args = Vec::new();
                while self.is_pattern_start() && !self.check(&Token::Bar) {
                    args.push(self.parse_simple_pattern()?);
                }

                let end = if args.is_empty() {
                    span
                } else {
                    args.last().unwrap().span
                };

                Ok(Pattern::new(
                    PatternKind::Constructor { name: ident, args },
                    span.merge(end),
                ))
            }

            // Literal patterns
            Token::Int(n) => {
                self.advance();
                Ok(Pattern::literal(Literal::Int(n), span))
            }
            Token::Float(n) => {
                self.advance();
                Ok(Pattern::literal(Literal::Float(n), span))
            }
            Token::String(s) => {
                self.advance();
                Ok(Pattern::literal(Literal::String(s), span))
            }
            Token::Char(c) => {
                self.advance();
                Ok(Pattern::literal(Literal::Char(c), span))
            }
            Token::True => {
                self.advance();
                Ok(Pattern::literal(Literal::Bool(true), span))
            }
            Token::False => {
                self.advance();
                Ok(Pattern::literal(Literal::Bool(false), span))
            }

            // Parenthesized pattern or tuple
            Token::LParen => self.parse_paren_pattern(),

            // List pattern
            Token::LBracket => self.parse_list_pattern(),

            // Record pattern
            Token::LBrace => self.parse_record_pattern(),

            _ => Err(CompileError::parser(
                span,
                format!(
                    "expected pattern, found {}",
                    self.peek_token().description()
                ),
            )
            .with_note("A pattern matches values, like: x, 42, (a, b), [x, ..rest], {name, age}")),
        }
    }

    /// Check if current token can start a pattern.
    fn is_pattern_start(&self) -> bool {
        matches!(
            self.peek_token(),
            Token::Underscore
                | Token::Ident(_)
                | Token::UpperIdent(_)
                | Token::Some
                | Token::None
                | Token::Ok
                | Token::Err
                | Token::Int(_)
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::True
                | Token::False
                | Token::LParen
                | Token::LBracket
                | Token::LBrace
        )
    }

    /// Parse parenthesized pattern or tuple pattern.
    fn parse_paren_pattern(&mut self) -> CompileResult<Pattern> {
        let start = self.current_span();
        self.expect(&Token::LParen)?;

        // Empty tuple / unit
        if self.match_token(&Token::RParen) {
            // Unit pattern isn't valid, but give helpful error
            return Err(CompileError::parser(
                start.merge(self.previous_span()),
                "() is not a valid pattern",
            )
            .with_note("Use _ to ignore a value"));
        }

        let first = self.parse_pattern()?;

        // Type annotation
        if self.match_token(&Token::Colon) {
            let ty = self.parse_type_expr()?;
            self.expect(&Token::RParen)?;
            let span = start.merge(self.previous_span());
            return Ok(Pattern::new(
                PatternKind::Annotated {
                    pattern: Box::new(first),
                    ty,
                },
                span,
            ));
        }

        // Tuple pattern
        if self.match_token(&Token::Comma) {
            let mut patterns = vec![first];
            loop {
                patterns.push(self.parse_pattern()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::RParen)?;
            let span = start.merge(self.previous_span());
            return Ok(Pattern::tuple(patterns, span));
        }

        // Just parenthesized
        self.expect(&Token::RParen)?;
        Ok(first)
    }

    /// Parse list pattern: [], [x], [x, y], [x, ..rest]
    fn parse_list_pattern(&mut self) -> CompileResult<Pattern> {
        let start = self.current_span();
        self.expect(&Token::LBracket)?;

        // Empty list
        if self.match_token(&Token::RBracket) {
            return Ok(Pattern::list(vec![], start.merge(self.previous_span())));
        }

        let mut patterns = Vec::new();
        let mut rest = None;

        loop {
            // Check for rest pattern: ..name or ..
            if self.match_token(&Token::DotDot) {
                if matches!(self.peek_token(), Token::Ident(_)) {
                    let name = self.parse_ident()?;
                    rest = Some(Pattern::var(name.name, name.span));
                } else {
                    rest = Some(Pattern::wildcard(self.previous_span()));
                }
                break;
            }

            patterns.push(self.parse_pattern()?);

            if !self.match_token(&Token::Comma) {
                break;
            }

            // Trailing comma before ]
            if self.check(&Token::RBracket) {
                break;
            }
        }

        self.expect(&Token::RBracket)?;
        let span = start.merge(self.previous_span());

        // Convert to cons pattern if there's a rest
        if let Some(rest_pattern) = rest {
            // [a, b, ..rest] becomes a :: b :: rest
            let mut result = rest_pattern;
            for p in patterns.into_iter().rev() {
                result = Pattern::cons(p, result, span);
            }
            Ok(result)
        } else {
            Ok(Pattern::list(patterns, span))
        }
    }

    /// Parse record pattern: { name, age } or { name: n, age: a, .. }
    fn parse_record_pattern(&mut self) -> CompileResult<Pattern> {
        let start = self.current_span();
        self.expect(&Token::LBrace)?;

        let mut fields = Vec::new();
        let mut rest = false;

        if !self.check(&Token::RBrace) {
            loop {
                // Check for rest: ..
                if self.match_token(&Token::DotDot) {
                    rest = true;
                    break;
                }

                let name = self.parse_ident()?;

                let pattern = if self.match_token(&Token::Colon) {
                    self.parse_pattern()?
                } else {
                    // Shorthand: { name } means { name: name }
                    Pattern::var(name.name.clone(), name.span)
                };

                fields.push((name, pattern));

                if !self.match_token(&Token::Comma) {
                    break;
                }

                // Trailing comma before }
                if self.check(&Token::RBrace) {
                    break;
                }
            }
        }

        self.expect(&Token::RBrace)?;
        let span = start.merge(self.previous_span());

        Ok(Pattern::new(PatternKind::Record { fields, rest }, span))
    }
}

#[cfg(test)]
mod tests {
    use super::super::Parser;

    fn parse_pattern(source: &str) -> crate::ast::Pattern {
        let full_source = format!("let {} = x", source);
        let mut parser = Parser::new(&full_source);
        parser.expect(&crate::lexer::Token::Let).unwrap();
        parser.parse_pattern().unwrap()
    }

    #[test]
    fn test_wildcard() {
        let p = parse_pattern("_");
        assert!(matches!(p.kind, crate::ast::PatternKind::Wildcard));
    }

    #[test]
    fn test_variable() {
        let p = parse_pattern("x");
        assert!(matches!(p.kind, crate::ast::PatternKind::Var(_)));
    }

    #[test]
    fn test_tuple() {
        let p = parse_pattern("(x, y)");
        assert!(matches!(p.kind, crate::ast::PatternKind::Tuple(_)));
    }

    #[test]
    fn test_list() {
        let p = parse_pattern("[x, y, z]");
        assert!(matches!(p.kind, crate::ast::PatternKind::List(_)));
    }

    #[test]
    fn test_cons() {
        let p = parse_pattern("x :: xs");
        assert!(matches!(p.kind, crate::ast::PatternKind::Cons { .. }));
    }

    #[test]
    fn test_constructor() {
        let p = parse_pattern("Some x");
        assert!(matches!(p.kind, crate::ast::PatternKind::Constructor { .. }));
    }
}
