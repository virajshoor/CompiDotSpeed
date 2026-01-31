//! Expression parsing for CompiDotSpeed.

use super::Parser;
use crate::ast::*;
use crate::error::{CompileError, CompileResult, Span};
use crate::lexer::Token;

impl<'src> Parser<'src> {
    /// Parse an expression.
    pub fn parse_expr(&mut self) -> CompileResult<Expr> {
        self.parse_pipeline()
    }

    /// Parse pipeline expressions: x |> f |> g
    fn parse_pipeline(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_or()?;

        loop {
            if self.match_token(&Token::Pipe) {
                let right = self.parse_or()?;
                // x |> f  becomes  f x
                expr = Expr::app(right, expr);
            } else if self.match_token(&Token::ReversePipe) {
                let right = self.parse_or()?;
                // f <| x  becomes  f x
                expr = Expr::app(expr, right);
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// Parse logical or: a or b, a || b
    fn parse_or(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_and()?;

        while self.match_token(&Token::Or) || self.match_token(&Token::OrOr) {
            let right = self.parse_and()?;
            expr = Expr::binary(BinOp::Or, expr, right);
        }

        Ok(expr)
    }

    /// Parse logical and: a and b, a && b
    fn parse_and(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_comparison()?;

        while self.match_token(&Token::And) || self.match_token(&Token::AndAnd) {
            let right = self.parse_comparison()?;
            expr = Expr::binary(BinOp::And, expr, right);
        }

        Ok(expr)
    }

    /// Parse comparison: a == b, a < b, etc.
    fn parse_comparison(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_cons()?;

        loop {
            let op = if self.match_token(&Token::EqEq) || self.match_token(&Token::Is) {
                BinOp::Eq
            } else if self.match_token(&Token::NotEq) || self.match_token(&Token::Isnt) {
                BinOp::NotEq
            } else if self.match_token(&Token::Lt) {
                BinOp::Lt
            } else if self.match_token(&Token::Gt) {
                BinOp::Gt
            } else if self.match_token(&Token::LtEq) {
                BinOp::LtEq
            } else if self.match_token(&Token::GtEq) {
                BinOp::GtEq
            } else {
                break;
            };

            let right = self.parse_cons()?;
            expr = Expr::binary(op, expr, right);
        }

        Ok(expr)
    }

    /// Parse cons and concatenation: x :: xs, a ++ b
    fn parse_cons(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_range()?;

        // Cons is right-associative
        if self.match_token(&Token::ColonColon) {
            let right = self.parse_cons()?;
            expr = Expr::binary(BinOp::Cons, expr, right);
        } else if self.match_token(&Token::PlusPlus) {
            let right = self.parse_cons()?;
            expr = Expr::binary(BinOp::Concat, expr, right);
        }

        Ok(expr)
    }

    /// Parse range: a..b, a..=b
    fn parse_range(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_additive()?;

        if self.match_token(&Token::DotDotEq) {
            let right = self.parse_additive()?;
            expr = Expr::binary(BinOp::RangeInclusive, expr, right);
        } else if self.match_token(&Token::DotDot) {
            let right = self.parse_additive()?;
            expr = Expr::binary(BinOp::Range, expr, right);
        }

        Ok(expr)
    }

    /// Parse addition and subtraction: a + b - c
    fn parse_additive(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_multiplicative()?;

        loop {
            let op = if self.match_token(&Token::Plus) {
                BinOp::Add
            } else if self.match_token(&Token::Minus) {
                BinOp::Sub
            } else {
                break;
            };

            let right = self.parse_multiplicative()?;
            expr = Expr::binary(op, expr, right);
        }

        Ok(expr)
    }

    /// Parse multiplication, division, modulo: a * b / c % d
    fn parse_multiplicative(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_power()?;

        loop {
            let op = if self.match_token(&Token::Star) {
                BinOp::Mul
            } else if self.match_token(&Token::Slash) {
                BinOp::Div
            } else if self.match_token(&Token::SlashSlash) {
                BinOp::FloorDiv
            } else if self.match_token(&Token::Percent) {
                BinOp::Mod
            } else {
                break;
            };

            let right = self.parse_power()?;
            expr = Expr::binary(op, expr, right);
        }

        Ok(expr)
    }

    /// Parse power: a ** b (right-associative)
    fn parse_power(&mut self) -> CompileResult<Expr> {
        let expr = self.parse_unary()?;

        if self.match_token(&Token::StarStar) {
            let right = self.parse_power()?; // Right-associative
            Ok(Expr::binary(BinOp::Pow, expr, right))
        } else {
            Ok(expr)
        }
    }

    /// Parse unary: -x, not x, !x
    fn parse_unary(&mut self) -> CompileResult<Expr> {
        if self.match_token(&Token::Minus) {
            let operand = self.parse_unary()?;
            return Ok(Expr::unary(UnaryOp::Neg, operand));
        }

        if self.match_token(&Token::Not) || self.match_token(&Token::Bang) {
            let operand = self.parse_unary()?;
            return Ok(Expr::unary(UnaryOp::Not, operand));
        }

        self.parse_application()
    }

    /// Parse function application: f x y z
    fn parse_application(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_postfix()?;

        // Keep applying arguments as long as we see atoms
        while self.peek_token().can_start_expr() && self.is_application_arg() {
            let arg = self.parse_postfix()?;
            expr = Expr::app(expr, arg);
        }

        Ok(expr)
    }

    /// Check if the current position looks like an application argument.
    fn is_application_arg(&self) -> bool {
        // Don't treat binary operators as application args
        !self.peek_token().is_binary_op()
            && !matches!(
                self.peek_token(),
                Token::Arrow
                    | Token::FatArrow
                    | Token::Then
                    | Token::Else
                    | Token::In
                    | Token::Comma
                    | Token::RParen
                    | Token::RBracket
                    | Token::RBrace
                    | Token::Bar
                    | Token::With
                    | Token::Eq
                    | Token::Colon
            )
    }

    /// Parse postfix: field access, indexing
    fn parse_postfix(&mut self) -> CompileResult<Expr> {
        let mut expr = self.parse_primary()?;

        loop {
            if self.match_token(&Token::Dot) {
                // Field access
                let field = self.parse_ident()?;
                let span = expr.span.merge(field.span);
                expr = Expr::new(
                    ExprKind::Field {
                        record: Box::new(expr),
                        field,
                    },
                    span,
                );
            } else if self.match_token(&Token::LBracket) {
                // Index or slice
                let start_span = self.previous_span();

                if self.match_token(&Token::DotDot) {
                    // [..end] or [..]
                    let end = if self.check(&Token::RBracket) {
                        None
                    } else {
                        Some(Box::new(self.parse_expr()?))
                    };
                    self.expect(&Token::RBracket)?;
                    let span = expr.span.merge(self.previous_span());
                    expr = Expr::new(
                        ExprKind::Slice {
                            collection: Box::new(expr),
                            start: None,
                            end,
                            inclusive: false,
                        },
                        span,
                    );
                } else {
                    let index = self.parse_expr()?;

                    if self.match_token(&Token::DotDot) {
                        // [start..end]
                        let inclusive = self.previous_span().len() > 2; // ..=
                        let end = if self.check(&Token::RBracket) {
                            None
                        } else {
                            Some(Box::new(self.parse_expr()?))
                        };
                        self.expect(&Token::RBracket)?;
                        let span = expr.span.merge(self.previous_span());
                        expr = Expr::new(
                            ExprKind::Slice {
                                collection: Box::new(expr),
                                start: Some(Box::new(index)),
                                end,
                                inclusive,
                            },
                            span,
                        );
                    } else if self.match_token(&Token::DotDotEq) {
                        // [start..=end]
                        let end = Some(Box::new(self.parse_expr()?));
                        self.expect(&Token::RBracket)?;
                        let span = expr.span.merge(self.previous_span());
                        expr = Expr::new(
                            ExprKind::Slice {
                                collection: Box::new(expr),
                                start: Some(Box::new(index)),
                                end,
                                inclusive: true,
                            },
                            span,
                        );
                    } else {
                        // [index]
                        self.expect(&Token::RBracket)?;
                        let span = expr.span.merge(self.previous_span());
                        expr = Expr::new(
                            ExprKind::Index {
                                collection: Box::new(expr),
                                index: Box::new(index),
                            },
                            span,
                        );
                    }
                }
            } else {
                break;
            }
        }

        Ok(expr)
    }

    /// Parse primary expressions.
    fn parse_primary(&mut self) -> CompileResult<Expr> {
        let span = self.current_span();

        match self.peek_token().clone() {
            // Literals
            Token::Int(n) => {
                self.advance();
                Ok(Expr::literal(Literal::Int(n), span))
            }
            Token::Float(n) => {
                self.advance();
                Ok(Expr::literal(Literal::Float(n), span))
            }
            Token::String(s) => {
                self.advance();
                Ok(Expr::literal(Literal::String(s), span))
            }
            Token::Char(c) => {
                self.advance();
                Ok(Expr::literal(Literal::Char(c), span))
            }
            Token::True => {
                self.advance();
                Ok(Expr::literal(Literal::Bool(true), span))
            }
            Token::False => {
                self.advance();
                Ok(Expr::literal(Literal::Bool(false), span))
            }

            // Identifiers
            Token::Ident(name) => {
                self.advance();
                Ok(Expr::var(Ident::new(name, span)))
            }

            // Type constructors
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

                // Collect arguments
                let mut args = Vec::new();
                while self.peek_token().can_start_expr() && self.is_constructor_arg() {
                    args.push(self.parse_postfix()?);
                }

                let end = if args.is_empty() {
                    span
                } else {
                    args.last().unwrap().span
                };

                Ok(Expr::new(
                    ExprKind::Constructor { name: ident, args },
                    span.merge(end),
                ))
            }

            // Parentheses, tuples, unit
            Token::LParen => self.parse_paren_or_tuple(),

            // Lists
            Token::LBracket => self.parse_list_or_comprehension(),

            // Records
            Token::LBrace => self.parse_record_or_block(),

            // Lambda: x -> expr or \x -> expr
            Token::Backslash => {
                self.advance();
                self.parse_lambda(span)
            }

            // If expression
            Token::If => self.parse_if(),

            // Match expression
            Token::Match => self.parse_match(),

            // Let expression
            Token::Let => self.parse_let_expr(),

            // Say expression
            Token::Say => {
                self.advance();
                let value = self.parse_postfix()?;
                let end = value.span;
                Ok(Expr::new(
                    ExprKind::Say {
                        value: Box::new(value),
                    },
                    span.merge(end),
                ))
            }

            // Ask expression
            Token::Ask => {
                self.advance();
                let prompt = self.parse_postfix()?;
                let end = prompt.span;
                Ok(Expr::new(
                    ExprKind::Ask {
                        prompt: Box::new(prompt),
                    },
                    span.merge(end),
                ))
            }

            // Panic expression
            Token::Panic => {
                self.advance();
                let message = self.parse_postfix()?;
                let end = message.span;
                Ok(Expr::new(
                    ExprKind::Panic {
                        message: Box::new(message),
                    },
                    span.merge(end),
                ))
            }

            // Hole
            Token::Underscore => {
                self.advance();
                Ok(Expr::new(ExprKind::Hole, span))
            }

            _ => Err(CompileError::parser(
                span,
                format!(
                    "expected expression, found {}",
                    self.peek_token().description()
                ),
            )
            .with_note(
                "An expression produces a value, like: 42, \"hello\", x + y, if ... then ... else ...",
            )),
        }
    }

    /// Check if current token can be a constructor argument.
    fn is_constructor_arg(&self) -> bool {
        // Similar to application args, but more restrictive
        matches!(
            self.peek_token(),
            Token::Int(_)
                | Token::Float(_)
                | Token::String(_)
                | Token::Char(_)
                | Token::True
                | Token::False
                | Token::Ident(_)
                | Token::LParen
                | Token::LBracket
                | Token::LBrace
                | Token::Underscore
        )
    }

    /// Parse lambda expression.
    fn parse_lambda(&mut self, start: Span) -> CompileResult<Expr> {
        let param = self.parse_simple_pattern()?;
        self.expect(&Token::Arrow)?;
        let body = self.parse_expr()?;
        let span = start.merge(body.span);

        Ok(Expr::new(
            ExprKind::Lambda {
                param,
                body: Box::new(body),
            },
            span,
        ))
    }

    /// Parse parenthesized expression, tuple, or unit.
    fn parse_paren_or_tuple(&mut self) -> CompileResult<Expr> {
        let start = self.current_span();
        self.expect(&Token::LParen)?;

        // Unit: ()
        if self.match_token(&Token::RParen) {
            return Ok(Expr::literal(Literal::Unit, start.merge(self.previous_span())));
        }

        let first = self.parse_expr()?;

        // Check for lambda syntax: (x -> body)
        if let ExprKind::Var(ref name) = first.kind {
            if self.match_token(&Token::Arrow) {
                let body = self.parse_expr()?;
                self.expect(&Token::RParen)?;
                let span = start.merge(self.previous_span());
                return Ok(Expr::new(
                    ExprKind::Lambda {
                        param: Pattern::var(name.name.clone(), name.span),
                        body: Box::new(body),
                    },
                    span,
                ));
            }
        }

        // Tuple or parenthesized expression
        if self.match_token(&Token::Comma) {
            let mut elements = vec![first];
            loop {
                elements.push(self.parse_expr()?);
                if !self.match_token(&Token::Comma) {
                    break;
                }
            }
            self.expect(&Token::RParen)?;
            let span = start.merge(self.previous_span());
            Ok(Expr::new(ExprKind::Tuple { elements }, span))
        } else {
            // Type annotation: (expr : Type)
            if self.match_token(&Token::Colon) {
                let ty = self.parse_type_expr()?;
                self.expect(&Token::RParen)?;
                let span = start.merge(self.previous_span());
                return Ok(Expr::new(
                    ExprKind::Annotated {
                        expr: Box::new(first),
                        ty,
                    },
                    span,
                ));
            }

            self.expect(&Token::RParen)?;
            let span = start.merge(self.previous_span());
            Ok(Expr::new(ExprKind::Paren(Box::new(first)), span))
        }
    }

    /// Parse list literal or list comprehension.
    fn parse_list_or_comprehension(&mut self) -> CompileResult<Expr> {
        let start = self.current_span();
        self.expect(&Token::LBracket)?;

        // Empty list
        if self.match_token(&Token::RBracket) {
            return Ok(Expr::new(
                ExprKind::List { elements: vec![] },
                start.merge(self.previous_span()),
            ));
        }

        let first = self.parse_expr()?;

        // Check for list comprehension: [expr | x <- xs, cond]
        if self.match_token(&Token::Bar) {
            return self.parse_list_comprehension(start, first);
        }

        // Check for cons pattern: [x, ..rest]
        if self.match_token(&Token::DotDot) {
            let rest_name = self.parse_ident()?;
            self.expect(&Token::RBracket)?;
            // This is a pattern, not an expression - return an error with helpful message
            return Err(CompileError::parser(
                start.merge(self.previous_span()),
                "[x, ..rest] is a pattern, not an expression",
            )
            .with_note("Use cons (::) to build lists: x :: rest"));
        }

        // Regular list
        let mut elements = vec![first];
        while self.match_token(&Token::Comma) {
            if self.check(&Token::RBracket) {
                break; // Trailing comma
            }
            elements.push(self.parse_expr()?);
        }

        self.expect(&Token::RBracket)?;
        let span = start.merge(self.previous_span());
        Ok(Expr::new(ExprKind::List { elements }, span))
    }

    /// Parse list comprehension after the initial expression and |.
    fn parse_list_comprehension(&mut self, start: Span, element: Expr) -> CompileResult<Expr> {
        let mut generators = Vec::new();

        loop {
            if self.check(&Token::RBracket) {
                break;
            }

            // Try to parse: pattern <- expr
            if matches!(self.peek_token(), Token::Ident(_)) || self.check(&Token::Underscore) || self.check(&Token::LParen) {
                let checkpoint = self.pos;
                let pattern = self.parse_simple_pattern();

                if pattern.is_ok() && self.match_token(&Token::LeftArrow) {
                    let iterable = self.parse_expr()?;
                    generators.push(Generator::Bind {
                        pattern: pattern.unwrap(),
                        iterable,
                    });
                } else {
                    // Not a binding, must be a filter
                    self.pos = checkpoint;
                    let cond = self.parse_expr()?;
                    generators.push(Generator::Filter(cond));
                }
            } else if self.match_token(&Token::Let) {
                let pattern = self.parse_simple_pattern()?;
                self.expect(&Token::Eq)?;
                let value = self.parse_expr()?;
                generators.push(Generator::Let { pattern, value });
            } else {
                // Filter expression
                let cond = self.parse_expr()?;
                generators.push(Generator::Filter(cond));
            }

            if !self.match_token(&Token::Comma) {
                break;
            }
        }

        self.expect(&Token::RBracket)?;
        let span = start.merge(self.previous_span());

        Ok(Expr::new(
            ExprKind::ListComp {
                element: Box::new(element),
                generators,
            },
            span,
        ))
    }

    /// Parse record literal or block.
    fn parse_record_or_block(&mut self) -> CompileResult<Expr> {
        let start = self.current_span();
        self.expect(&Token::LBrace)?;

        // Empty record
        if self.match_token(&Token::RBrace) {
            return Ok(Expr::new(
                ExprKind::Record { fields: vec![] },
                start.merge(self.previous_span()),
            ));
        }

        // Check if it's a record update: { base | field: value }
        if let Token::Ident(_) = self.peek_token() {
            let checkpoint = self.pos;
            let first_name = self.parse_ident();

            if first_name.is_ok() && self.match_token(&Token::Bar) {
                // Record update
                let base = Expr::var(first_name.unwrap());
                return self.parse_record_update(start, base);
            }

            // Reset
            self.pos = checkpoint;
        }

        // Check if first item is "name:" (record) or just expression (block)
        let checkpoint = self.pos;

        if let Token::Ident(_) = self.peek_token() {
            let name = self.parse_ident();
            if name.is_ok() && self.match_token(&Token::Colon) {
                // It's a record
                self.pos = checkpoint;
                return self.parse_record(start);
            }
        }

        // It's a block
        self.pos = checkpoint;
        self.parse_block(start)
    }

    /// Parse record literal.
    fn parse_record(&mut self, start: Span) -> CompileResult<Expr> {
        let mut fields = Vec::new();

        loop {
            if self.check(&Token::RBrace) {
                break;
            }

            let name = self.parse_ident()?;

            let value = if self.match_token(&Token::Colon) {
                self.parse_expr()?
            } else {
                // Shorthand: { name } means { name: name }
                Expr::var(name.clone())
            };

            fields.push((name, value));

            if !self.match_token(&Token::Comma) {
                break;
            }
        }

        self.expect(&Token::RBrace)?;
        let span = start.merge(self.previous_span());
        Ok(Expr::new(ExprKind::Record { fields }, span))
    }

    /// Parse record update.
    fn parse_record_update(&mut self, start: Span, base: Expr) -> CompileResult<Expr> {
        let mut updates = Vec::new();

        loop {
            if self.check(&Token::RBrace) {
                break;
            }

            let name = self.parse_ident()?;
            self.expect(&Token::Colon)?;
            let value = self.parse_expr()?;

            updates.push((name, value));

            if !self.match_token(&Token::Comma) {
                break;
            }
        }

        self.expect(&Token::RBrace)?;
        let span = start.merge(self.previous_span());
        Ok(Expr::new(
            ExprKind::RecordUpdate {
                base: Box::new(base),
                updates,
            },
            span,
        ))
    }

    /// Parse block expression.
    fn parse_block(&mut self, start: Span) -> CompileResult<Expr> {
        let mut statements = Vec::new();

        while !self.check(&Token::RBrace) && !self.is_at_end() {
            if self.match_token(&Token::Let) {
                let pattern = self.parse_pattern()?;
                let type_annotation = if self.match_token(&Token::Colon) {
                    Some(self.parse_type_expr()?)
                } else {
                    None
                };
                self.expect(&Token::Eq)?;
                let value = self.parse_expr()?;
                statements.push(Statement::Let {
                    pattern,
                    type_annotation,
                    value,
                });
            } else {
                let expr = self.parse_expr()?;
                statements.push(Statement::Expr(expr));
            }

            // Optional semicolon
            self.match_token(&Token::Comma);
        }

        self.expect(&Token::RBrace)?;
        let span = start.merge(self.previous_span());

        // Last statement becomes the result if it's an expression
        let result = match statements.pop() {
            Some(Statement::Expr(e)) => Some(Box::new(e)),
            Some(stmt) => {
                statements.push(stmt);
                None
            }
            None => None,
        };

        Ok(Expr::new(ExprKind::Block { statements, result }, span))
    }

    /// Parse if expression.
    fn parse_if(&mut self) -> CompileResult<Expr> {
        let start = self.current_span();
        self.expect(&Token::If)?;

        let condition = self.parse_expr()?;
        self.expect(&Token::Then)?;
        let then_branch = self.parse_expr()?;
        self.expect(&Token::Else)?;
        let else_branch = self.parse_expr()?;

        let span = start.merge(else_branch.span);
        Ok(Expr::if_expr(condition, then_branch, else_branch))
    }

    /// Parse match expression.
    fn parse_match(&mut self) -> CompileResult<Expr> {
        let start = self.current_span();
        self.expect(&Token::Match)?;

        let scrutinee = self.parse_expr()?;

        // Optional 'with' keyword
        self.match_token(&Token::With);

        let mut arms = Vec::new();

        // Parse match arms
        while self.match_token(&Token::Bar) {
            arms.push(self.parse_match_arm()?);
        }

        if arms.is_empty() {
            return Err(CompileError::parser(
                self.current_span(),
                "expected at least one match arm",
            )
            .with_note("Match arms start with | pattern -> expression"));
        }

        let end = arms.last().unwrap().span;
        let span = start.merge(end);

        Ok(Expr::new(
            ExprKind::Match {
                scrutinee: Box::new(scrutinee),
                arms,
            },
            span,
        ))
    }

    /// Parse a single match arm.
    fn parse_match_arm(&mut self) -> CompileResult<MatchArm> {
        let start = self.current_span();
        let pattern = self.parse_pattern()?;

        // Optional guard: if condition
        let guard = if self.match_token(&Token::If) {
            Some(self.parse_expr()?)
        } else {
            None
        };

        // Arrow: -> or =>
        if !self.match_token(&Token::Arrow) && !self.match_token(&Token::FatArrow) {
            return Err(CompileError::parser(
                self.current_span(),
                "expected '->' or '=>' in match arm",
            ));
        }

        let body = self.parse_expr()?;
        let span = start.merge(body.span);

        Ok(MatchArm {
            pattern,
            guard,
            body,
            span,
        })
    }

    /// Parse let expression (let-in).
    fn parse_let_expr(&mut self) -> CompileResult<Expr> {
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

        // Check for 'in' keyword for let-in expression
        if self.match_token(&Token::In) {
            let body = self.parse_expr()?;
            let span = start.merge(body.span);

            return Ok(Expr::new(
                ExprKind::Let {
                    pattern,
                    type_annotation,
                    value: Box::new(value),
                    body: Box::new(body),
                },
                span,
            ));
        }

        // Otherwise treat as a statement - wrap in a block
        // (This path shouldn't normally be taken in parse_expr)
        let span = start.merge(value.span);
        Ok(Expr::new(
            ExprKind::Let {
                pattern,
                type_annotation,
                value: Box::new(value),
                body: Box::new(Expr::literal(Literal::Unit, span)),
            },
            span,
        ))
    }
}
