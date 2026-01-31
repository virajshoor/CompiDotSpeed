//! Source location tracking for error reporting.
//!
//! Every AST node carries a Span that points back to the original source code,
//! enabling precise error messages with code snippets.

use std::fmt;
use std::ops::Range;
use serde::{Deserialize, Serialize};

/// A span represents a range of characters in source code.
///
/// Spans are used to track where each piece of syntax came from,
/// so we can point to the exact location when reporting errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Span {
    /// Byte offset of the start (inclusive)
    pub start: usize,
    /// Byte offset of the end (exclusive)
    pub end: usize,
}

impl Span {
    /// Create a new span from start and end byte offsets.
    pub fn new(start: usize, end: usize) -> Self {
        debug_assert!(start <= end, "Span start must be <= end");
        Self { start, end }
    }

    /// Create a dummy span for generated code or when location is unknown.
    pub fn dummy() -> Self {
        Self { start: 0, end: 0 }
    }

    /// Create a span that covers a single character.
    pub fn single(pos: usize) -> Self {
        Self { start: pos, end: pos + 1 }
    }

    /// Check if this span is a dummy span.
    pub fn is_dummy(&self) -> bool {
        self.start == 0 && self.end == 0
    }

    /// Get the length of the span in bytes.
    pub fn len(&self) -> usize {
        self.end - self.start
    }

    /// Check if the span is empty.
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// Create a span that covers both this span and another.
    pub fn merge(&self, other: Span) -> Span {
        Span {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }

    /// Create a span from the end of this span to the start of another.
    pub fn between(&self, other: Span) -> Span {
        Span {
            start: self.end,
            end: other.start,
        }
    }

    /// Create a span that extends this span to the end of another.
    pub fn to(&self, other: Span) -> Span {
        Span {
            start: self.start,
            end: other.end,
        }
    }

    /// Convert to a Range for use with slicing.
    pub fn as_range(&self) -> Range<usize> {
        self.start..self.end
    }

    /// Extract the source text covered by this span.
    pub fn extract<'a>(&self, source: &'a str) -> &'a str {
        &source[self.start..self.end.min(source.len())]
    }

    /// Get line and column numbers (1-indexed) for the start position.
    pub fn line_col(&self, source: &str) -> (usize, usize) {
        let mut line = 1;
        let mut col = 1;

        for (i, c) in source.char_indices() {
            if i >= self.start {
                break;
            }
            if c == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }

        (line, col)
    }

    /// Get the line number (1-indexed) for the start position.
    pub fn line(&self, source: &str) -> usize {
        self.line_col(source).0
    }

    /// Get the column number (1-indexed) for the start position.
    pub fn column(&self, source: &str) -> usize {
        self.line_col(source).1
    }
}

impl From<Range<usize>> for Span {
    fn from(range: Range<usize>) -> Self {
        Span::new(range.start, range.end)
    }
}

impl From<Span> for Range<usize> {
    fn from(span: Span) -> Self {
        span.start..span.end
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}..{}", self.start, self.end)
    }
}

/// A value with an associated source span.
///
/// This is commonly used to attach location information to AST nodes
/// and other compiler data structures.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Spanned<T> {
    pub node: T,
    pub span: Span,
}

impl<T> Spanned<T> {
    /// Create a new spanned value.
    pub fn new(node: T, span: Span) -> Self {
        Self { node, span }
    }

    /// Create a spanned value with a dummy span.
    pub fn dummy(node: T) -> Self {
        Self { node, span: Span::dummy() }
    }

    /// Map the inner value while preserving the span.
    pub fn map<U, F: FnOnce(T) -> U>(self, f: F) -> Spanned<U> {
        Spanned {
            node: f(self.node),
            span: self.span,
        }
    }

    /// Get a reference to the inner value.
    pub fn inner(&self) -> &T {
        &self.node
    }

    /// Get a mutable reference to the inner value.
    pub fn inner_mut(&mut self) -> &mut T {
        &mut self.node
    }

    /// Unwrap the spanned value, discarding the span.
    pub fn into_inner(self) -> T {
        self.node
    }
}

impl<T: fmt::Display> fmt::Display for Spanned<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.node)
    }
}

/// Extension trait for adding spans to values.
pub trait WithSpan: Sized {
    /// Attach a span to this value.
    fn with_span(self, span: Span) -> Spanned<Self> {
        Spanned::new(self, span)
    }

    /// Attach a span covering a range of bytes.
    fn spanned(self, start: usize, end: usize) -> Spanned<Self> {
        Spanned::new(self, Span::new(start, end))
    }
}

// Implement WithSpan for all types
impl<T> WithSpan for T {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_span_basics() {
        let span = Span::new(5, 10);
        assert_eq!(span.len(), 5);
        assert!(!span.is_empty());
        assert!(!span.is_dummy());
    }

    #[test]
    fn test_span_merge() {
        let a = Span::new(5, 10);
        let b = Span::new(15, 20);
        let merged = a.merge(b);
        assert_eq!(merged.start, 5);
        assert_eq!(merged.end, 20);
    }

    #[test]
    fn test_line_col() {
        let source = "line1\nline2\nline3";
        let span = Span::new(6, 11); // "line2"
        assert_eq!(span.line_col(source), (2, 1));
    }

    #[test]
    fn test_extract() {
        let source = "hello world";
        let span = Span::new(6, 11);
        assert_eq!(span.extract(source), "world");
    }
}
