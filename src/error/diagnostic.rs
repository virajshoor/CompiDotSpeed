//! Additional diagnostic utilities for helpful error messages.

use super::{CompileError, ErrorKind, Span, Suggestion};

/// Builder for creating detailed error messages.
pub struct DiagnosticBuilder {
    kind: ErrorKind,
    span: Span,
    message: String,
    notes: Vec<String>,
    suggestions: Vec<Suggestion>,
    labels: Vec<(Span, String)>,
}

impl DiagnosticBuilder {
    pub fn new(kind: ErrorKind, span: Span, message: impl Into<String>) -> Self {
        Self {
            kind,
            span,
            message: message.into(),
            notes: Vec::new(),
            suggestions: Vec::new(),
            labels: Vec::new(),
        }
    }

    /// Add a note to explain the error further.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    /// Add a suggestion for how to fix the error.
    pub fn suggest(mut self, message: impl Into<String>) -> Self {
        self.suggestions.push(Suggestion::new(message));
        self
    }

    /// Add a suggestion with a code replacement.
    pub fn suggest_replacement(
        mut self,
        message: impl Into<String>,
        replacement: impl Into<String>,
        span: Span,
    ) -> Self {
        self.suggestions.push(
            Suggestion::new(message)
                .with_replacement(replacement, span),
        );
        self
    }

    /// Add an additional labeled span.
    pub fn label(mut self, span: Span, message: impl Into<String>) -> Self {
        self.labels.push((span, message.into()));
        self
    }

    /// Build the final CompileError.
    pub fn build(self) -> CompileError {
        let mut error = CompileError::new(self.kind, self.span, self.message);
        error.notes = self.notes;
        error.suggestions = self.suggestions;
        error
    }
}

/// Common error constructors for helpful, context-aware errors.
pub mod errors {
    use super::*;

    // ==================== Lexer Errors ====================

    pub fn unexpected_character(span: Span, ch: char) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Lexer,
            span,
            format!("unexpected character '{}'", ch.escape_default()),
        )
        .note("The lexer doesn't recognize this character")
        .build()
    }

    pub fn unterminated_string(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Lexer,
            span,
            "unterminated string literal",
        )
        .note("Strings must end with a closing quote")
        .suggest("Add a closing \" at the end of the string")
        .build()
    }

    pub fn unterminated_comment(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Lexer,
            span,
            "unterminated multi-line comment",
        )
        .note("Multi-line comments must be closed with -}")
        .suggest("Add -} to close the comment")
        .build()
    }

    pub fn invalid_escape(span: Span, escape: char) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Lexer,
            span,
            format!("invalid escape sequence '\\{}'", escape),
        )
        .note("Valid escape sequences are: \\n, \\r, \\t, \\\\, \\\", \\', \\0, \\x.., \\u{..}")
        .build()
    }

    pub fn invalid_number(span: Span, reason: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Lexer,
            span,
            format!("invalid number literal: {}", reason),
        )
        .build()
    }

    // ==================== Parser Errors ====================

    pub fn expected_token(span: Span, expected: &str, found: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            format!("expected {}, found {}", expected, found),
        )
        .build()
    }

    pub fn expected_expression(span: Span, found: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            format!("expected an expression, found {}", found),
        )
        .note("An expression produces a value, like: 42, \"hello\", x + y, if ... then ... else ...")
        .build()
    }

    pub fn expected_pattern(span: Span, found: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            format!("expected a pattern, found {}", found),
        )
        .note("A pattern matches values, like: x, 42, (a, b), [x, ..rest], {name, age}")
        .build()
    }

    pub fn unexpected_token(span: Span, token: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            format!("unexpected token: {}", token),
        )
        .build()
    }

    pub fn missing_closing(span: Span, opening: &str, closing: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            format!("missing closing {} to match {}", closing, opening),
        )
        .build()
    }

    pub fn invalid_assignment_target(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            "invalid assignment target",
        )
        .note("You can only assign to variables, not to expressions")
        .suggest("Variables in Compi are immutable by default. Use 'let' to create a new binding")
        .build()
    }

    // ==================== Type Errors ====================

    pub fn type_mismatch(span: Span, expected: &str, found: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!("type mismatch: expected {}, found {}", expected, found),
        )
        .build()
    }

    pub fn cannot_unify(span: Span, type1: &str, type2: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!("cannot unify types {} and {}", type1, type2),
        )
        .note("These types are incompatible and cannot be used together")
        .build()
    }

    pub fn occurs_check(span: Span, var: &str, ty: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!("infinite type: {} occurs in {}", var, ty),
        )
        .note("This would create an infinite type, which is not allowed")
        .suggest("Check for recursive type definitions or circular references")
        .build()
    }

    pub fn not_a_function(span: Span, ty: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!("'{}' is not a function and cannot be called", ty),
        )
        .note("Only functions can be called with arguments")
        .build()
    }

    pub fn wrong_arity(span: Span, expected: usize, found: usize) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!(
                "wrong number of arguments: expected {}, found {}",
                expected, found
            ),
        )
        .build()
    }

    pub fn undefined_field(span: Span, field: &str, record_type: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            format!("record type {} has no field '{}'", record_type, field),
        )
        .build()
    }

    // ==================== Name Resolution Errors ====================

    pub fn undefined_variable(span: Span, name: &str, similar: &[&str]) -> CompileError {
        let mut builder = DiagnosticBuilder::new(
            ErrorKind::Name,
            span,
            format!("undefined variable '{}'", name),
        );

        if !similar.is_empty() {
            if similar.len() == 1 {
                builder = builder.suggest(format!("Did you mean '{}'?", similar[0]));
            } else {
                builder = builder.suggest(format!(
                    "Did you mean one of: {}?",
                    similar.iter().map(|s| format!("'{}'", s)).collect::<Vec<_>>().join(", ")
                ));
            }
        }

        builder.build()
    }

    pub fn undefined_type(span: Span, name: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Name,
            span,
            format!("undefined type '{}'", name),
        )
        .note("Make sure the type is defined or imported")
        .build()
    }

    pub fn duplicate_definition(span: Span, name: &str, previous: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Name,
            span,
            format!("'{}' is already defined", name),
        )
        .note(format!("Previous definition at {:?}", previous))
        .suggest("Choose a different name or remove the duplicate definition")
        .build()
    }

    pub fn not_a_constructor(span: Span, name: &str) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Name,
            span,
            format!("'{}' is not a type constructor", name),
        )
        .note("Type constructors start with an uppercase letter")
        .build()
    }

    // ==================== Pattern Matching Errors ====================

    pub fn non_exhaustive_patterns(span: Span, missing: &[String]) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Parser,
            span,
            "non-exhaustive pattern match",
        )
        .note(format!("Missing cases: {}", missing.join(", ")))
        .suggest("Add a wildcard pattern '_' to catch all remaining cases, or add the missing cases explicitly")
        .build()
    }

    pub fn unreachable_pattern(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Warning,
            span,
            "unreachable pattern",
        )
        .note("This pattern will never match because previous patterns cover all cases")
        .build()
    }

    pub fn redundant_pattern(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Warning,
            span,
            "redundant pattern",
        )
        .note("This pattern is already covered by a previous pattern")
        .build()
    }

    // ==================== Misc Errors ====================

    pub fn division_by_zero(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            "division by zero",
        )
        .note("Dividing by zero is undefined")
        .build()
    }

    pub fn integer_overflow(span: Span) -> CompileError {
        DiagnosticBuilder::new(
            ErrorKind::Type,
            span,
            "integer overflow",
        )
        .note("This computation would overflow the integer type")
        .build()
    }
}

/// Calculate edit distance between two strings (Levenshtein distance).
/// Used for suggesting similar names.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let a_len = a.chars().count();
    let b_len = b.chars().count();

    if a_len == 0 {
        return b_len;
    }
    if b_len == 0 {
        return a_len;
    }

    let mut matrix = vec![vec![0; b_len + 1]; a_len + 1];

    for i in 0..=a_len {
        matrix[i][0] = i;
    }
    for j in 0..=b_len {
        matrix[0][j] = j;
    }

    for (i, ca) in a.chars().enumerate() {
        for (j, cb) in b.chars().enumerate() {
            let cost = if ca == cb { 0 } else { 1 };
            matrix[i + 1][j + 1] = (matrix[i][j + 1] + 1)
                .min(matrix[i + 1][j] + 1)
                .min(matrix[i][j] + cost);
        }
    }

    matrix[a_len][b_len]
}

/// Find similar names from a list of candidates.
pub fn find_similar_names<'a>(name: &str, candidates: &[&'a str], max_distance: usize) -> Vec<&'a str> {
    let mut similar: Vec<_> = candidates
        .iter()
        .filter_map(|&candidate| {
            let distance = edit_distance(name, candidate);
            if distance <= max_distance && distance > 0 {
                Some((candidate, distance))
            } else {
                None
            }
        })
        .collect();

    similar.sort_by_key(|(_, d)| *d);
    similar.into_iter().map(|(s, _)| s).take(3).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edit_distance() {
        assert_eq!(edit_distance("kitten", "sitting"), 3);
        assert_eq!(edit_distance("hello", "hello"), 0);
        assert_eq!(edit_distance("", "abc"), 3);
    }

    #[test]
    fn test_find_similar() {
        let candidates = vec!["print", "println", "printf", "sprint", "write"];
        let similar = find_similar_names("prit", &candidates, 2);
        assert!(similar.contains(&"print"));
    }
}
