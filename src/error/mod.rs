//! Error handling and diagnostic infrastructure for CompiDotSpeed.
//!
//! This module provides beautiful, helpful error messages that teach rather than punish.
//! Errors include source locations, code snippets, and suggestions for fixes.

mod diagnostic;
mod span;

pub use diagnostic::*;
pub use span::*;

use ariadne::{Color, Label, Report, ReportKind, Source};
use std::fmt;
use thiserror::Error;

/// The result type used throughout the compiler.
pub type CompileResult<T> = Result<T, CompileError>;

/// A compile-time error with full diagnostic information.
#[derive(Debug, Clone)]
pub struct CompileError {
    pub kind: ErrorKind,
    pub span: Span,
    pub message: String,
    pub notes: Vec<String>,
    pub suggestions: Vec<Suggestion>,
}

impl CompileError {
    pub fn new(kind: ErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self {
            kind,
            span,
            message: message.into(),
            notes: Vec::new(),
            suggestions: Vec::new(),
        }
    }

    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn with_suggestion(mut self, suggestion: Suggestion) -> Self {
        self.suggestions.push(suggestion);
        self
    }

    /// Create a lexer error
    pub fn lexer(span: Span, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Lexer, span, message)
    }

    /// Create a parser error
    pub fn parser(span: Span, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Parser, span, message)
    }

    /// Create a type error
    pub fn type_error(span: Span, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Type, span, message)
    }

    /// Create a name resolution error
    pub fn name_error(span: Span, message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Name, span, message)
    }

    /// Create an internal compiler error
    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(ErrorKind::Internal, Span::dummy(), message)
    }

    /// Render this error to a string with colors and source context.
    pub fn render(&self, filename: &str, source: &str) -> String {
        let mut output = Vec::new();

        let report = Report::build(self.report_kind(), filename, self.span.start)
            .with_message(&self.message)
            .with_label(
                Label::new((filename, self.span.start..self.span.end))
                    .with_message(&self.label_message())
                    .with_color(self.color()),
            );

        // Add notes
        let report = self.notes.iter().fold(report, |r, note| {
            r.with_note(note)
        });

        // Add suggestions
        let report = self.suggestions.iter().fold(report, |r, suggestion| {
            r.with_help(&suggestion.message)
        });

        report
            .finish()
            .write((filename, Source::from(source)), &mut output)
            .unwrap();

        String::from_utf8(output).unwrap()
    }

    fn report_kind(&self) -> ReportKind {
        match self.kind {
            ErrorKind::Internal => ReportKind::Error,
            ErrorKind::Lexer => ReportKind::Error,
            ErrorKind::Parser => ReportKind::Error,
            ErrorKind::Type => ReportKind::Error,
            ErrorKind::Name => ReportKind::Error,
            ErrorKind::Warning => ReportKind::Warning,
        }
    }

    fn color(&self) -> Color {
        match self.kind {
            ErrorKind::Internal => Color::Red,
            ErrorKind::Lexer => Color::Red,
            ErrorKind::Parser => Color::Red,
            ErrorKind::Type => Color::Magenta,
            ErrorKind::Name => Color::Yellow,
            ErrorKind::Warning => Color::Yellow,
        }
    }

    fn label_message(&self) -> String {
        match self.kind {
            ErrorKind::Lexer => "invalid token here".to_string(),
            ErrorKind::Parser => "unexpected syntax".to_string(),
            ErrorKind::Type => "type mismatch".to_string(),
            ErrorKind::Name => "not found".to_string(),
            ErrorKind::Warning => "warning".to_string(),
            ErrorKind::Internal => "internal error".to_string(),
        }
    }
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for CompileError {}

/// The category of error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Internal compiler error (bug in the compiler)
    Internal,
    /// Lexer/tokenization error
    Lexer,
    /// Parser/syntax error
    Parser,
    /// Type checking error
    Type,
    /// Name resolution error (undefined variable, etc.)
    Name,
    /// Warning (non-fatal)
    Warning,
}

impl fmt::Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErrorKind::Internal => write!(f, "internal error"),
            ErrorKind::Lexer => write!(f, "lexer error"),
            ErrorKind::Parser => write!(f, "syntax error"),
            ErrorKind::Type => write!(f, "type error"),
            ErrorKind::Name => write!(f, "name error"),
            ErrorKind::Warning => write!(f, "warning"),
        }
    }
}

/// A suggestion for fixing an error.
#[derive(Debug, Clone)]
pub struct Suggestion {
    pub message: String,
    pub replacement: Option<String>,
    pub span: Option<Span>,
}

impl Suggestion {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            replacement: None,
            span: None,
        }
    }

    pub fn with_replacement(mut self, replacement: impl Into<String>, span: Span) -> Self {
        self.replacement = Some(replacement.into());
        self.span = Some(span);
        self
    }
}

/// Collection of errors accumulated during compilation.
#[derive(Debug, Default)]
pub struct Diagnostics {
    errors: Vec<CompileError>,
    warnings: Vec<CompileError>,
}

impl Diagnostics {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn error(&mut self, error: CompileError) {
        if error.kind == ErrorKind::Warning {
            self.warnings.push(error);
        } else {
            self.errors.push(error);
        }
    }

    pub fn warning(&mut self, warning: CompileError) {
        self.warnings.push(warning);
    }

    pub fn has_errors(&self) -> bool {
        !self.errors.is_empty()
    }

    pub fn error_count(&self) -> usize {
        self.errors.len()
    }

    pub fn warning_count(&self) -> usize {
        self.warnings.len()
    }

    pub fn render_all(&self, filename: &str, source: &str) -> String {
        let mut output = String::new();

        for error in &self.errors {
            output.push_str(&error.render(filename, source));
            output.push('\n');
        }

        for warning in &self.warnings {
            output.push_str(&warning.render(filename, source));
            output.push('\n');
        }

        output
    }

    pub fn into_result<T>(self, value: T) -> CompileResult<T> {
        if self.has_errors() {
            Err(self.errors.into_iter().next().unwrap())
        } else {
            Ok(value)
        }
    }

    pub fn errors(&self) -> &[CompileError] {
        &self.errors
    }

    pub fn warnings(&self) -> &[CompileError] {
        &self.warnings
    }
}

/// Helpful error messages for common mistakes.
pub mod suggestions {
    use super::*;

    /// Suggest fix for confusing `=` with `==`
    pub fn assignment_in_condition(span: Span) -> Suggestion {
        Suggestion::new("Did you mean `==` for comparison? Use `is` or `==` to compare values")
            .with_replacement("==", span)
    }

    /// Suggest similar names for undefined variables
    pub fn similar_name(name: &str, suggestions: &[&str]) -> Suggestion {
        if suggestions.is_empty() {
            Suggestion::new(format!("'{}' is not defined in this scope", name))
        } else if suggestions.len() == 1 {
            Suggestion::new(format!("Did you mean '{}'?", suggestions[0]))
        } else {
            Suggestion::new(format!(
                "Did you mean one of: {}?",
                suggestions.join(", ")
            ))
        }
    }

    /// Suggest adding type annotation
    pub fn needs_type_annotation() -> Suggestion {
        Suggestion::new("Consider adding a type annotation to help the compiler infer the correct type")
    }

    /// Suggest using Option for nullable values
    pub fn use_option() -> Suggestion {
        Suggestion::new("Use Option[T] instead of null - try Some(value) or None")
    }

    /// Suggest using Result for fallible operations
    pub fn use_result() -> Suggestion {
        Suggestion::new("Use Result[T, E] for operations that can fail - try Ok(value) or Err(error)")
    }

    /// Suggest pattern must be exhaustive
    pub fn non_exhaustive_pattern(missing: &[String]) -> Suggestion {
        Suggestion::new(format!(
            "Pattern matching is not exhaustive. Missing cases: {}",
            missing.join(", ")
        ))
    }
}
