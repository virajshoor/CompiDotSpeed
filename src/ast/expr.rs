//! Expression AST nodes.

use super::*;
use crate::error::Span;
use serde::{Deserialize, Serialize};

/// An expression node.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

impl Expr {
    pub fn new(kind: ExprKind, span: Span) -> Self {
        Self { kind, span }
    }

    pub fn dummy(kind: ExprKind) -> Self {
        Self { kind, span: Span::dummy() }
    }

    // Convenience constructors

    pub fn literal(lit: Literal, span: Span) -> Self {
        Self::new(ExprKind::Literal(lit), span)
    }

    pub fn var(name: Ident) -> Self {
        let span = name.span;
        Self::new(ExprKind::Var(name), span)
    }

    pub fn binary(op: BinOp, left: Expr, right: Expr) -> Self {
        let span = left.span.merge(right.span);
        Self::new(
            ExprKind::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            },
            span,
        )
    }

    pub fn unary(op: UnaryOp, operand: Expr) -> Self {
        let span = operand.span;
        Self::new(
            ExprKind::Unary {
                op,
                operand: Box::new(operand),
            },
            span,
        )
    }

    pub fn app(func: Expr, arg: Expr) -> Self {
        let span = func.span.merge(arg.span);
        Self::new(
            ExprKind::App {
                func: Box::new(func),
                arg: Box::new(arg),
            },
            span,
        )
    }

    pub fn if_expr(condition: Expr, then_branch: Expr, else_branch: Expr) -> Self {
        let span = condition.span.merge(else_branch.span);
        Self::new(
            ExprKind::If {
                condition: Box::new(condition),
                then_branch: Box::new(then_branch),
                else_branch: Box::new(else_branch),
            },
            span,
        )
    }
}

/// The kind of expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExprKind {
    /// A literal value: 42, "hello", true
    Literal(Literal),

    /// A variable reference: x, factorial
    Var(Ident),

    /// A binary operation: x + y
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
    },

    /// A unary operation: -x, not b
    Unary {
        op: UnaryOp,
        operand: Box<Expr>,
    },

    /// Function application: f x
    App {
        func: Box<Expr>,
        arg: Box<Expr>,
    },

    /// A lambda expression: x -> x + 1
    Lambda {
        param: Pattern,
        body: Box<Expr>,
    },

    /// An if expression: if cond then a else b
    If {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
    },

    /// A match expression: match x | 0 -> "zero" | n -> "other"
    Match {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
    },

    /// A let expression: let x = 1 in x + 1
    Let {
        pattern: Pattern,
        type_annotation: Option<TypeExpr>,
        value: Box<Expr>,
        body: Box<Expr>,
    },

    /// A block expression: { expr1; expr2; ... }
    Block {
        statements: Vec<Statement>,
        result: Option<Box<Expr>>,
    },

    /// A list literal: [1, 2, 3]
    List {
        elements: Vec<Expr>,
    },

    /// A list comprehension: [x * x | x <- xs, x > 0]
    ListComp {
        element: Box<Expr>,
        generators: Vec<Generator>,
    },

    /// A tuple: (1, "hello", true)
    Tuple {
        elements: Vec<Expr>,
    },

    /// A record literal: { name: "Alice", age: 30 }
    Record {
        fields: Vec<(Ident, Expr)>,
    },

    /// A record update: { person | age: 31 }
    RecordUpdate {
        base: Box<Expr>,
        updates: Vec<(Ident, Expr)>,
    },

    /// Field access: person.name
    Field {
        record: Box<Expr>,
        field: Ident,
    },

    /// Index access: list[0]
    Index {
        collection: Box<Expr>,
        index: Box<Expr>,
    },

    /// Slice access: list[1..3]
    Slice {
        collection: Box<Expr>,
        start: Option<Box<Expr>>,
        end: Option<Box<Expr>>,
        inclusive: bool,
    },

    /// A type constructor application: Some 42, Node left right
    Constructor {
        name: Ident,
        args: Vec<Expr>,
    },

    /// Say (print): say "Hello"
    Say {
        value: Box<Expr>,
    },

    /// Ask (input): ask "Name: "
    Ask {
        prompt: Box<Expr>,
    },

    /// Panic: panic "error message"
    Panic {
        message: Box<Expr>,
    },

    /// Type annotation: (expr : Type)
    Annotated {
        expr: Box<Expr>,
        ty: TypeExpr,
    },

    /// Parenthesized expression
    Paren(Box<Expr>),

    /// A hole for type-driven development: _
    Hole,

    /// An error node (for error recovery)
    Error,
}

/// A match arm in a match expression.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expr>,
    pub body: Expr,
    pub span: Span,
}

/// A statement in a block.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Statement {
    /// A let binding
    Let {
        pattern: Pattern,
        type_annotation: Option<TypeExpr>,
        value: Expr,
    },
    /// An expression (possibly with effects)
    Expr(Expr),
}

/// A generator in a list comprehension.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Generator {
    /// x <- list
    Bind {
        pattern: Pattern,
        iterable: Expr,
    },
    /// condition (filter)
    Filter(Expr),
    /// let x = value
    Let {
        pattern: Pattern,
        value: Expr,
    },
}

impl ExprKind {
    /// Check if this expression is a simple atom (no need for parens in application).
    pub fn is_atom(&self) -> bool {
        matches!(
            self,
            ExprKind::Literal(_)
                | ExprKind::Var(_)
                | ExprKind::List { .. }
                | ExprKind::Tuple { .. }
                | ExprKind::Record { .. }
                | ExprKind::Paren(_)
                | ExprKind::Hole
        )
    }
}

/// Helper for building expressions in tests and code generation.
pub mod builders {
    use super::*;

    pub fn int(n: i64) -> Expr {
        Expr::literal(Literal::Int(n), Span::dummy())
    }

    pub fn float(n: f64) -> Expr {
        Expr::literal(Literal::Float(n), Span::dummy())
    }

    pub fn bool(b: bool) -> Expr {
        Expr::literal(Literal::Bool(b), Span::dummy())
    }

    pub fn string(s: impl Into<String>) -> Expr {
        Expr::literal(Literal::String(s.into()), Span::dummy())
    }

    pub fn var(name: impl Into<String>) -> Expr {
        Expr::var(Ident::dummy(name))
    }

    pub fn lambda(param: impl Into<String>, body: Expr) -> Expr {
        let span = body.span;
        Expr::new(
            ExprKind::Lambda {
                param: Pattern::var(param, Span::dummy()),
                body: Box::new(body),
            },
            span,
        )
    }

    pub fn app(f: Expr, x: Expr) -> Expr {
        Expr::app(f, x)
    }

    pub fn add(a: Expr, b: Expr) -> Expr {
        Expr::binary(BinOp::Add, a, b)
    }

    pub fn sub(a: Expr, b: Expr) -> Expr {
        Expr::binary(BinOp::Sub, a, b)
    }

    pub fn mul(a: Expr, b: Expr) -> Expr {
        Expr::binary(BinOp::Mul, a, b)
    }

    pub fn div(a: Expr, b: Expr) -> Expr {
        Expr::binary(BinOp::Div, a, b)
    }

    pub fn list(elements: Vec<Expr>) -> Expr {
        Expr::new(ExprKind::List { elements }, Span::dummy())
    }

    pub fn tuple(elements: Vec<Expr>) -> Expr {
        Expr::new(ExprKind::Tuple { elements }, Span::dummy())
    }
}
