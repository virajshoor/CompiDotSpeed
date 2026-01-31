//! Lexer for CompiDotSpeed.
//!
//! The lexer (tokenizer) converts source code into a stream of tokens.
//! It provides excellent error messages for invalid input.

mod token;

pub use token::*;

use crate::error::{CompileError, CompileResult, Span};
use logos::Logos;

/// The lexer state, used for custom error handling.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct LexerState {
    /// Current nesting level for comments
    pub comment_depth: usize,
}

/// A token with its source location.
#[derive(Debug, Clone, PartialEq)]
pub struct SpannedToken {
    pub token: Token,
    pub span: Span,
}

impl SpannedToken {
    pub fn new(token: Token, span: Span) -> Self {
        Self { token, span }
    }
}

/// The lexer produces a stream of tokens from source code.
pub struct Lexer<'src> {
    source: &'src str,
    inner: logos::Lexer<'src, Token>,
    peeked: Option<SpannedToken>,
    errors: Vec<CompileError>,
}

impl<'src> Lexer<'src> {
    /// Create a new lexer for the given source code.
    pub fn new(source: &'src str) -> Self {
        Self {
            source,
            inner: Token::lexer(source),
            peeked: None,
            errors: Vec::new(),
        }
    }

    /// Get the source code being lexed.
    pub fn source(&self) -> &'src str {
        self.source
    }

    /// Tokenize the entire source and return all tokens and errors.
    pub fn tokenize(mut self) -> (Vec<SpannedToken>, Vec<CompileError>) {
        let mut tokens = Vec::new();

        loop {
            match self.next_token() {
                Some(tok) => {
                    if tok.token == Token::Eof {
                        tokens.push(tok);
                        break;
                    }
                    tokens.push(tok);
                }
                None => break,
            }
        }

        (tokens, self.errors)
    }

    /// Get the next token.
    pub fn next_token(&mut self) -> Option<SpannedToken> {
        if let Some(tok) = self.peeked.take() {
            return Some(tok);
        }

        loop {
            let token = self.inner.next();
            let span = Span::from(self.inner.span());

            match token {
                Some(Ok(Token::Comment)) => {
                    // Skip single-line comments
                    continue;
                }
                Some(Ok(Token::MultiLineCommentStart)) => {
                    // Handle multi-line comments
                    if let Err(e) = self.skip_multiline_comment(span) {
                        self.errors.push(e);
                    }
                    continue;
                }
                Some(Ok(Token::Whitespace)) | Some(Ok(Token::Newline)) => {
                    // Skip whitespace
                    continue;
                }
                Some(Ok(tok)) => {
                    return Some(SpannedToken::new(tok, span));
                }
                Some(Err(())) => {
                    // Lexer error - try to recover and report
                    let text = self.inner.slice();
                    let error = self.make_error(span, text);
                    self.errors.push(error);
                    continue;
                }
                None => {
                    // End of input
                    let eof_span = Span::new(self.source.len(), self.source.len());
                    return Some(SpannedToken::new(Token::Eof, eof_span));
                }
            }
        }
    }

    /// Peek at the next token without consuming it.
    pub fn peek(&mut self) -> Option<&SpannedToken> {
        if self.peeked.is_none() {
            self.peeked = self.next_token();
        }
        self.peeked.as_ref()
    }

    /// Get any accumulated errors.
    pub fn errors(&self) -> &[CompileError] {
        &self.errors
    }

    /// Take the accumulated errors.
    pub fn take_errors(&mut self) -> Vec<CompileError> {
        std::mem::take(&mut self.errors)
    }

    /// Skip a multi-line comment, handling nesting.
    fn skip_multiline_comment(&mut self, start_span: Span) -> CompileResult<()> {
        let mut depth = 1;

        while depth > 0 {
            match self.inner.next() {
                Some(Ok(Token::MultiLineCommentStart)) => {
                    depth += 1;
                }
                Some(Ok(Token::MultiLineCommentEnd)) => {
                    depth -= 1;
                }
                Some(Err(())) | Some(Ok(_)) => {
                    // Keep going
                }
                None => {
                    // Unterminated comment
                    return Err(CompileError::lexer(
                        start_span,
                        "unterminated multi-line comment",
                    )
                    .with_note("Multi-line comments must be closed with -}")
                    .with_suggestion(crate::error::Suggestion::new(
                        "Add -} to close the comment",
                    )));
                }
            }
        }

        Ok(())
    }

    /// Create an error for an unrecognized character or token.
    fn make_error(&self, span: Span, text: &str) -> CompileError {
        let ch = text.chars().next().unwrap_or('\0');

        // Check for common mistakes and provide helpful messages
        if ch == '#' {
            return CompileError::lexer(span, "unexpected '#'")
                .with_note("Comments in Compi start with -- not #")
                .with_suggestion(crate::error::Suggestion::new(
                    "Use -- for single-line comments or {- -} for multi-line",
                ));
        }

        if ch == ';' {
            return CompileError::lexer(span, "unexpected ';'")
                .with_note("Semicolons are optional in Compi")
                .with_suggestion(crate::error::Suggestion::new(
                    "You can remove the semicolon - expressions are separated by newlines",
                ));
        }

        if ch == '$' {
            return CompileError::lexer(span, "unexpected '$'")
                .with_note("Variable names in Compi don't need a $ prefix")
                .with_suggestion(crate::error::Suggestion::new(
                    "Just use the variable name directly: x instead of $x",
                ));
        }

        if ch == '@' {
            return CompileError::lexer(span, "unexpected '@'")
                .with_note("Decorators/annotations aren't supported yet");
        }

        // Generic error for other characters
        CompileError::lexer(
            span,
            format!("unexpected character '{}'", ch.escape_default()),
        )
        .with_note("This character isn't valid in Compi source code")
    }
}

impl<'src> Iterator for Lexer<'src> {
    type Item = SpannedToken;

    fn next(&mut self) -> Option<Self::Item> {
        let tok = self.next_token()?;
        if tok.token == Token::Eof {
            None
        } else {
            Some(tok)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lex(source: &str) -> Vec<Token> {
        Lexer::new(source)
            .tokenize()
            .0
            .into_iter()
            .map(|t| t.token)
            .filter(|t| *t != Token::Eof)
            .collect()
    }

    #[test]
    fn test_basic_tokens() {
        assert_eq!(lex("42"), vec![Token::Int(42)]);
        assert_eq!(lex("3.14"), vec![Token::Float(3.14)]);
        assert_eq!(lex("true"), vec![Token::True]);
        assert_eq!(lex("false"), vec![Token::False]);
    }

    #[test]
    fn test_operators() {
        assert_eq!(
            lex("+ - * /"),
            vec![Token::Plus, Token::Minus, Token::Star, Token::Slash]
        );
        assert_eq!(
            lex("|> <|"),
            vec![Token::Pipe, Token::ReversePipe]
        );
    }

    #[test]
    fn test_keywords() {
        assert_eq!(
            lex("let fun if then else match"),
            vec![
                Token::Let,
                Token::Fun,
                Token::If,
                Token::Then,
                Token::Else,
                Token::Match
            ]
        );
    }

    #[test]
    fn test_identifiers() {
        assert_eq!(
            lex("foo bar_baz camelCase"),
            vec![
                Token::Ident("foo".to_string()),
                Token::Ident("bar_baz".to_string()),
                Token::Ident("camelCase".to_string())
            ]
        );
    }

    #[test]
    fn test_strings() {
        assert_eq!(
            lex(r#""hello""#),
            vec![Token::String("hello".to_string())]
        );
        assert_eq!(
            lex(r#""hello\nworld""#),
            vec![Token::String("hello\nworld".to_string())]
        );
    }

    #[test]
    fn test_comments() {
        assert_eq!(
            lex("42 -- this is a comment"),
            vec![Token::Int(42)]
        );
    }

    #[test]
    fn test_friendly_operators() {
        assert_eq!(lex("and"), vec![Token::And]);
        assert_eq!(lex("or"), vec![Token::Or]);
        assert_eq!(lex("not"), vec![Token::Not]);
        assert_eq!(lex("is"), vec![Token::Is]);
        assert_eq!(lex("isnt"), vec![Token::Isnt]);
    }
}
