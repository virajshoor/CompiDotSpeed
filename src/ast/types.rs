//! Type expression AST nodes.

use super::*;
use crate::error::Span;
use serde::{Deserialize, Serialize};

/// A type expression in the source code.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeExpr {
    pub kind: TypeExprKind,
    pub span: Span,
}

impl TypeExpr {
    pub fn new(kind: TypeExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    // Convenience constructors

    pub fn named(name: impl Into<String>, span: Span) -> Self {
        Self::new(
            TypeExprKind::Named {
                name: Ident::new(name, span),
                args: Vec::new(),
            },
            span,
        )
    }

    pub fn int(span: Span) -> Self {
        Self::named("Int", span)
    }

    pub fn float(span: Span) -> Self {
        Self::named("Float", span)
    }

    pub fn bool(span: Span) -> Self {
        Self::named("Bool", span)
    }

    pub fn string(span: Span) -> Self {
        Self::named("String", span)
    }

    pub fn unit(span: Span) -> Self {
        Self::new(TypeExprKind::Unit, span)
    }

    pub fn function(param: TypeExpr, ret: TypeExpr) -> Self {
        let span = param.span.merge(ret.span);
        Self::new(
            TypeExprKind::Function {
                param: Box::new(param),
                result: Box::new(ret),
            },
            span,
        )
    }

    pub fn tuple(elements: Vec<TypeExpr>, span: Span) -> Self {
        Self::new(TypeExprKind::Tuple(elements), span)
    }

    pub fn list(elem: TypeExpr, span: Span) -> Self {
        Self::new(TypeExprKind::List(Box::new(elem)), span)
    }

    pub fn var(name: impl Into<String>, span: Span) -> Self {
        Self::new(TypeExprKind::Var(Ident::new(name, span)), span)
    }
}

/// The kind of type expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TypeExprKind {
    /// A named type with optional type arguments: Int, List[Int], Map[String, Int]
    Named {
        name: Ident,
        args: Vec<TypeExpr>,
    },

    /// A type variable: a, b (lowercase)
    Var(Ident),

    /// A function type: a -> b
    Function {
        param: Box<TypeExpr>,
        result: Box<TypeExpr>,
    },

    /// A tuple type: (Int, String, Bool)
    Tuple(Vec<TypeExpr>),

    /// A list type: [Int]
    List(Box<TypeExpr>),

    /// A record type: { name: String, age: Int }
    Record {
        fields: Vec<(Ident, TypeExpr)>,
        rest: Option<Ident>, // For extensible records: { name: String | r }
    },

    /// The unit type: ()
    Unit,

    /// A hole for type inference: _
    Hole,
}

impl std::fmt::Display for TypeExpr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            TypeExprKind::Named { name, args } => {
                write!(f, "{}", name)?;
                if !args.is_empty() {
                    write!(f, "[")?;
                    for (i, arg) in args.iter().enumerate() {
                        if i > 0 {
                            write!(f, ", ")?;
                        }
                        write!(f, "{}", arg)?;
                    }
                    write!(f, "]")?;
                }
                Ok(())
            }
            TypeExprKind::Var(name) => write!(f, "{}", name),
            TypeExprKind::Function { param, result } => {
                // Add parens if param is a function type
                if matches!(param.kind, TypeExprKind::Function { .. }) {
                    write!(f, "({}) -> {}", param, result)
                } else {
                    write!(f, "{} -> {}", param, result)
                }
            }
            TypeExprKind::Tuple(elements) => {
                write!(f, "(")?;
                for (i, elem) in elements.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", elem)?;
                }
                write!(f, ")")
            }
            TypeExprKind::List(elem) => write!(f, "[{}]", elem),
            TypeExprKind::Record { fields, rest } => {
                write!(f, "{{ ")?;
                for (i, (name, ty)) in fields.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", name, ty)?;
                }
                if let Some(r) = rest {
                    write!(f, " | {}", r)?;
                }
                write!(f, " }}")
            }
            TypeExprKind::Unit => write!(f, "()"),
            TypeExprKind::Hole => write!(f, "_"),
        }
    }
}

/// Built-in type names.
pub mod builtin_types {
    pub const INT: &str = "Int";
    pub const FLOAT: &str = "Float";
    pub const BOOL: &str = "Bool";
    pub const CHAR: &str = "Char";
    pub const STRING: &str = "String";
    pub const UNIT: &str = "Unit";
    pub const OPTION: &str = "Option";
    pub const RESULT: &str = "Result";
    pub const LIST: &str = "List";
}

impl TypeExpr {
    /// Check if this is a simple type (no type parameters).
    pub fn is_simple(&self) -> bool {
        matches!(
            &self.kind,
            TypeExprKind::Named { args, .. } if args.is_empty()
        ) || matches!(&self.kind, TypeExprKind::Var(_) | TypeExprKind::Unit | TypeExprKind::Hole)
    }

    /// Check if this is a function type.
    pub fn is_function(&self) -> bool {
        matches!(&self.kind, TypeExprKind::Function { .. })
    }
}
