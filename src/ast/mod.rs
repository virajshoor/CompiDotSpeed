//! Abstract Syntax Tree definitions for CompiDotSpeed.
//!
//! The AST represents the structure of a program after parsing.
//! Every node carries a Span for precise error reporting.

mod expr;
mod pattern;
mod types;
mod visit;

pub use expr::*;
pub use pattern::*;
pub use types::*;
pub use visit::*;

use crate::error::Span;
use serde::{Deserialize, Serialize};

/// A unique identifier for AST nodes.
pub type NodeId = u64;

/// A program is a sequence of top-level items.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Program {
    pub items: Vec<Item>,
    pub span: Span,
}

impl Program {
    pub fn new(items: Vec<Item>, span: Span) -> Self {
        Self { items, span }
    }
}

/// A top-level item in a program.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Item {
    /// A let binding: `let x = 42`
    Let(LetBinding),
    /// A function definition: `fun factorial n = ...`
    Function(FunctionDef),
    /// A type definition: `type Tree = ...`
    TypeDef(TypeDef),
    /// A module declaration: `module Math`
    Module(ModuleDecl),
    /// An import: `import Math`
    Import(ImportDecl),
    /// An expression (for REPL or script-style execution)
    Expr(Expr),
}

/// A let binding.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LetBinding {
    pub pattern: Pattern,
    pub type_annotation: Option<TypeExpr>,
    pub value: Expr,
    pub exported: bool,
    pub span: Span,
}

/// A function definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionDef {
    pub name: Ident,
    pub params: Vec<Pattern>,
    pub return_type: Option<TypeExpr>,
    pub body: Expr,
    pub exported: bool,
    pub span: Span,
}

/// A type definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDef {
    pub name: Ident,
    pub type_params: Vec<Ident>,
    pub variants: TypeBody,
    pub exported: bool,
    pub span: Span,
}

/// The body of a type definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TypeBody {
    /// A sum type (enum): `| A | B Int | C String Int`
    Sum(Vec<Variant>),
    /// A record type: `{ name: String, age: Int }`
    Record(Vec<RecordField>),
    /// A type alias: `= SomeOtherType`
    Alias(TypeExpr),
}

/// A variant in a sum type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub name: Ident,
    pub fields: Vec<TypeExpr>,
    pub span: Span,
}

/// A field in a record type.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecordField {
    pub name: Ident,
    pub ty: TypeExpr,
    pub span: Span,
}

/// A module declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleDecl {
    pub name: Ident,
    pub span: Span,
}

/// An import declaration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportDecl {
    pub path: Vec<Ident>,
    pub items: ImportItems,
    pub alias: Option<Ident>,
    pub span: Span,
}

/// What to import from a module.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ImportItems {
    /// Import everything
    All,
    /// Import specific items
    Selected(Vec<Ident>),
}

/// An identifier with its source location.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct Ident {
    pub name: String,
    pub span: Span,
}

impl Ident {
    pub fn new(name: impl Into<String>, span: Span) -> Self {
        Self {
            name: name.into(),
            span,
        }
    }

    pub fn dummy(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            span: Span::dummy(),
        }
    }
}

impl std::fmt::Display for Ident {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// Literal values.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Literal {
    /// Integer: 42, -17, 1_000_000
    Int(i64),
    /// Float: 3.14, -0.5, 1e10
    Float(f64),
    /// Boolean: true, false
    Bool(bool),
    /// Character: 'a', '\n'
    Char(char),
    /// String: "hello"
    String(String),
    /// Unit: ()
    Unit,
}

impl std::fmt::Display for Literal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Int(n) => write!(f, "{}", n),
            Literal::Float(n) => write!(f, "{}", n),
            Literal::Bool(b) => write!(f, "{}", b),
            Literal::Char(c) => write!(f, "'{}'", c),
            Literal::String(s) => write!(f, "\"{}\"", s),
            Literal::Unit => write!(f, "()"),
        }
    }
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinOp {
    // Arithmetic
    Add,      // +
    Sub,      // -
    Mul,      // *
    Div,      // /
    FloorDiv, // //
    Mod,      // %
    Pow,      // **

    // Comparison
    Eq,       // == or is
    NotEq,    // != or isnt
    Lt,       // <
    Gt,       // >
    LtEq,     // <=
    GtEq,     // >=

    // Logical
    And, // and or &&
    Or,  // or or ||

    // List/String
    Cons,   // ::
    Concat, // ++

    // Pipeline
    Pipe,        // |>
    ReversePipe, // <|

    // Composition
    Compose,        // >>
    ReverseCompose, // <<

    // Range
    Range,          // ..
    RangeInclusive, // ..=
}

impl BinOp {
    /// Get the precedence of this operator (higher = binds tighter).
    pub fn precedence(&self) -> u8 {
        match self {
            BinOp::Pipe | BinOp::ReversePipe => 1,
            BinOp::Or => 2,
            BinOp::And => 3,
            BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::Gt | BinOp::LtEq | BinOp::GtEq => 4,
            BinOp::Cons | BinOp::Concat => 5,
            BinOp::Range | BinOp::RangeInclusive => 6,
            BinOp::Add | BinOp::Sub => 7,
            BinOp::Mul | BinOp::Div | BinOp::FloorDiv | BinOp::Mod => 8,
            BinOp::Pow => 9,
            BinOp::Compose | BinOp::ReverseCompose => 10,
        }
    }

    /// Is this operator right-associative?
    pub fn is_right_assoc(&self) -> bool {
        matches!(self, BinOp::Pow | BinOp::Cons | BinOp::ReversePipe | BinOp::ReverseCompose)
    }
}

impl std::fmt::Display for BinOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BinOp::Add => write!(f, "+"),
            BinOp::Sub => write!(f, "-"),
            BinOp::Mul => write!(f, "*"),
            BinOp::Div => write!(f, "/"),
            BinOp::FloorDiv => write!(f, "//"),
            BinOp::Mod => write!(f, "%"),
            BinOp::Pow => write!(f, "**"),
            BinOp::Eq => write!(f, "=="),
            BinOp::NotEq => write!(f, "!="),
            BinOp::Lt => write!(f, "<"),
            BinOp::Gt => write!(f, ">"),
            BinOp::LtEq => write!(f, "<="),
            BinOp::GtEq => write!(f, ">="),
            BinOp::And => write!(f, "and"),
            BinOp::Or => write!(f, "or"),
            BinOp::Cons => write!(f, "::"),
            BinOp::Concat => write!(f, "++"),
            BinOp::Pipe => write!(f, "|>"),
            BinOp::ReversePipe => write!(f, "<|"),
            BinOp::Compose => write!(f, ">>"),
            BinOp::ReverseCompose => write!(f, "<<"),
            BinOp::Range => write!(f, ".."),
            BinOp::RangeInclusive => write!(f, "..="),
        }
    }
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnaryOp {
    Neg, // -
    Not, // not or !
}

impl std::fmt::Display for UnaryOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            UnaryOp::Neg => write!(f, "-"),
            UnaryOp::Not => write!(f, "not"),
        }
    }
}
