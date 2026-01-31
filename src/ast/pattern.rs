//! Pattern AST nodes for pattern matching.

use super::*;
use crate::error::Span;
use serde::{Deserialize, Serialize};

/// A pattern for destructuring values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub kind: PatternKind,
    pub span: Span,
}

impl Pattern {
    pub fn new(kind: PatternKind, span: Span) -> Self {
        Self { kind, span }
    }

    // Convenience constructors

    pub fn wildcard(span: Span) -> Self {
        Self::new(PatternKind::Wildcard, span)
    }

    pub fn var(name: impl Into<String>, span: Span) -> Self {
        Self::new(PatternKind::Var(Ident::new(name, span)), span)
    }

    pub fn literal(lit: Literal, span: Span) -> Self {
        Self::new(PatternKind::Literal(lit), span)
    }

    pub fn tuple(patterns: Vec<Pattern>, span: Span) -> Self {
        Self::new(PatternKind::Tuple(patterns), span)
    }

    pub fn list(patterns: Vec<Pattern>, span: Span) -> Self {
        Self::new(PatternKind::List(patterns), span)
    }

    pub fn cons(head: Pattern, tail: Pattern, span: Span) -> Self {
        Self::new(
            PatternKind::Cons {
                head: Box::new(head),
                tail: Box::new(tail),
            },
            span,
        )
    }

    /// Check if this pattern is irrefutable (always matches).
    pub fn is_irrefutable(&self) -> bool {
        match &self.kind {
            PatternKind::Wildcard => true,
            PatternKind::Var(_) => true,
            PatternKind::Tuple(patterns) => patterns.iter().all(|p| p.is_irrefutable()),
            PatternKind::Record { fields, rest } => {
                *rest && fields.iter().all(|(_, p)| p.is_irrefutable())
            }
            PatternKind::Annotated { pattern, .. } => pattern.is_irrefutable(),
            _ => false,
        }
    }

    /// Get all variables bound by this pattern.
    pub fn bound_vars(&self) -> Vec<&Ident> {
        let mut vars = Vec::new();
        self.collect_bound_vars(&mut vars);
        vars
    }

    fn collect_bound_vars<'a>(&'a self, vars: &mut Vec<&'a Ident>) {
        match &self.kind {
            PatternKind::Wildcard => {}
            PatternKind::Var(name) => vars.push(name),
            PatternKind::Literal(_) => {}
            PatternKind::Tuple(patterns) => {
                for p in patterns {
                    p.collect_bound_vars(vars);
                }
            }
            PatternKind::List(patterns) => {
                for p in patterns {
                    p.collect_bound_vars(vars);
                }
            }
            PatternKind::Cons { head, tail } => {
                head.collect_bound_vars(vars);
                tail.collect_bound_vars(vars);
            }
            PatternKind::Record { fields, .. } => {
                for (_, p) in fields {
                    p.collect_bound_vars(vars);
                }
            }
            PatternKind::Constructor { args, .. } => {
                for p in args {
                    p.collect_bound_vars(vars);
                }
            }
            PatternKind::Or(patterns) => {
                // In an or-pattern, all branches must bind the same vars
                // Just collect from the first one
                if let Some(first) = patterns.first() {
                    first.collect_bound_vars(vars);
                }
            }
            PatternKind::Annotated { pattern, .. } => {
                pattern.collect_bound_vars(vars);
            }
        }
    }
}

/// The kind of pattern.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PatternKind {
    /// Wildcard pattern: _
    Wildcard,

    /// Variable binding: x
    Var(Ident),

    /// Literal pattern: 42, "hello", true
    Literal(Literal),

    /// Tuple pattern: (x, y, z)
    Tuple(Vec<Pattern>),

    /// List pattern: [x, y, z]
    List(Vec<Pattern>),

    /// Cons pattern: x :: xs or [x, ..rest]
    Cons {
        head: Box<Pattern>,
        tail: Box<Pattern>,
    },

    /// Record pattern: { name, age }
    Record {
        fields: Vec<(Ident, Pattern)>,
        rest: bool, // true if { ... , .. }
    },

    /// Constructor pattern: Some x, Node left right
    Constructor {
        name: Ident,
        args: Vec<Pattern>,
    },

    /// Or pattern: 0 | 1 | 2
    Or(Vec<Pattern>),

    /// Type-annotated pattern: (x : Int)
    Annotated {
        pattern: Box<Pattern>,
        ty: TypeExpr,
    },
}

impl PatternKind {
    /// Create a simple variable pattern.
    pub fn var(name: impl Into<String>) -> Self {
        PatternKind::Var(Ident::dummy(name))
    }
}

impl std::fmt::Display for Pattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            PatternKind::Wildcard => write!(f, "_"),
            PatternKind::Var(name) => write!(f, "{}", name),
            PatternKind::Literal(lit) => write!(f, "{}", lit),
            PatternKind::Tuple(patterns) => {
                write!(f, "(")?;
                for (i, p) in patterns.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", p)?;
                }
                write!(f, ")")
            }
            PatternKind::List(patterns) => {
                write!(f, "[")?;
                for (i, p) in patterns.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", p)?;
                }
                write!(f, "]")
            }
            PatternKind::Cons { head, tail } => write!(f, "{} :: {}", head, tail),
            PatternKind::Record { fields, rest } => {
                write!(f, "{{ ")?;
                for (i, (name, p)) in fields.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", name, p)?;
                }
                if *rest {
                    write!(f, ", ..")?;
                }
                write!(f, " }}")
            }
            PatternKind::Constructor { name, args } => {
                write!(f, "{}", name)?;
                for arg in args {
                    write!(f, " {}", arg)?;
                }
                Ok(())
            }
            PatternKind::Or(patterns) => {
                for (i, p) in patterns.iter().enumerate() {
                    if i > 0 {
                        write!(f, " | ")?;
                    }
                    write!(f, "{}", p)?;
                }
                Ok(())
            }
            PatternKind::Annotated { pattern, ty } => write!(f, "({} : {})", pattern, ty),
        }
    }
}
