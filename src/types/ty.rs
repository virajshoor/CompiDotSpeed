//! Type representations for CompiDotSpeed.

use std::collections::HashSet;
use std::fmt;
use serde::{Deserialize, Serialize};

/// A type variable identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TypeVar(pub u64);

impl fmt::Display for TypeVar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Use letters for small numbers, t<n> for larger ones
        if self.0 < 26 {
            write!(f, "{}", (b'a' + self.0 as u8) as char)
        } else {
            write!(f, "t{}", self.0)
        }
    }
}

/// The internal representation of types.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Type {
    /// A type variable (for inference)
    Var(TypeVar),

    /// Integer type
    Int,

    /// Floating-point type
    Float,

    /// Boolean type
    Bool,

    /// Character type
    Char,

    /// String type
    String,

    /// Unit type ()
    Unit,

    /// Function type: T -> U
    Function(Box<Type>, Box<Type>),

    /// Tuple type: (T, U, V)
    Tuple(Vec<Type>),

    /// List type: [T]
    List(Box<Type>),

    /// Record type: { field1: T, field2: U }
    Record(Vec<(String, Type)>),

    /// Named type with type arguments: Option[Int], Result[Int, String]
    Named(String, Vec<Type>),
}

impl Type {
    /// Create a function type.
    pub fn function(param: Type, result: Type) -> Type {
        Type::Function(Box::new(param), Box::new(result))
    }

    /// Create an Option type.
    pub fn option(inner: Type) -> Type {
        Type::Named("Option".to_string(), vec![inner])
    }

    /// Create a Result type.
    pub fn result(ok: Type, err: Type) -> Type {
        Type::Named("Result".to_string(), vec![ok, err])
    }

    /// Get all free type variables in this type.
    pub fn free_vars(&self) -> HashSet<TypeVar> {
        let mut vars = HashSet::new();
        self.collect_free_vars(&mut vars);
        vars
    }

    fn collect_free_vars(&self, vars: &mut HashSet<TypeVar>) {
        match self {
            Type::Var(v) => {
                vars.insert(*v);
            }
            Type::Function(param, result) => {
                param.collect_free_vars(vars);
                result.collect_free_vars(vars);
            }
            Type::Tuple(elements) => {
                for elem in elements {
                    elem.collect_free_vars(vars);
                }
            }
            Type::List(elem) => {
                elem.collect_free_vars(vars);
            }
            Type::Record(fields) => {
                for (_, ty) in fields {
                    ty.collect_free_vars(vars);
                }
            }
            Type::Named(_, args) => {
                for arg in args {
                    arg.collect_free_vars(vars);
                }
            }
            _ => {}
        }
    }

    /// Check if this type contains a specific type variable.
    pub fn contains_var(&self, var: TypeVar) -> bool {
        match self {
            Type::Var(v) => *v == var,
            Type::Function(param, result) => {
                param.contains_var(var) || result.contains_var(var)
            }
            Type::Tuple(elements) => elements.iter().any(|e| e.contains_var(var)),
            Type::List(elem) => elem.contains_var(var),
            Type::Record(fields) => fields.iter().any(|(_, t)| t.contains_var(var)),
            Type::Named(_, args) => args.iter().any(|a| a.contains_var(var)),
            _ => false,
        }
    }

    /// Check if this is a concrete (non-polymorphic) type.
    pub fn is_concrete(&self) -> bool {
        self.free_vars().is_empty()
    }

    /// Check if this is a function type.
    pub fn is_function(&self) -> bool {
        matches!(self, Type::Function(_, _))
    }

    /// Extract parameter and return types from a function type.
    pub fn as_function(&self) -> Option<(&Type, &Type)> {
        match self {
            Type::Function(param, result) => Some((param, result)),
            _ => None,
        }
    }

    /// Collect all argument types from a curried function.
    pub fn uncurry(&self) -> (Vec<&Type>, &Type) {
        let mut params = Vec::new();
        let mut current = self;

        while let Type::Function(param, result) = current {
            params.push(param.as_ref());
            current = result;
        }

        (params, current)
    }
}

impl fmt::Display for Type {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Type::Var(v) => write!(f, "{}", v),
            Type::Int => write!(f, "Int"),
            Type::Float => write!(f, "Float"),
            Type::Bool => write!(f, "Bool"),
            Type::Char => write!(f, "Char"),
            Type::String => write!(f, "String"),
            Type::Unit => write!(f, "()"),
            Type::Function(param, result) => {
                // Add parens around function parameter
                if param.is_function() {
                    write!(f, "({}) -> {}", param, result)
                } else {
                    write!(f, "{} -> {}", param, result)
                }
            }
            Type::Tuple(elements) => {
                write!(f, "(")?;
                for (i, elem) in elements.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", elem)?;
                }
                write!(f, ")")
            }
            Type::List(elem) => write!(f, "[{}]", elem),
            Type::Record(fields) => {
                write!(f, "{{ ")?;
                for (i, (name, ty)) in fields.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", name, ty)?;
                }
                write!(f, " }}")
            }
            Type::Named(name, args) => {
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
        }
    }
}

/// A type scheme (polymorphic type with universally quantified variables).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scheme {
    /// Universally quantified type variables
    pub vars: Vec<TypeVar>,
    /// The underlying type
    pub ty: Type,
}

impl Scheme {
    /// Create a new type scheme.
    pub fn new(vars: Vec<TypeVar>, ty: Type) -> Self {
        Self { vars, ty }
    }

    /// Create a monomorphic scheme (no quantified variables).
    pub fn mono(ty: Type) -> Self {
        Self {
            vars: Vec::new(),
            ty,
        }
    }

    /// Get free type variables (those not bound by the scheme).
    pub fn free_vars(&self) -> HashSet<TypeVar> {
        let mut vars = self.ty.free_vars();
        for v in &self.vars {
            vars.remove(v);
        }
        vars
    }

    /// Check if this scheme is monomorphic.
    pub fn is_mono(&self) -> bool {
        self.vars.is_empty()
    }
}

impl fmt::Display for Scheme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.vars.is_empty() {
            write!(f, "{}", self.ty)
        } else {
            write!(f, "forall ")?;
            for (i, var) in self.vars.iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{}", var)?;
            }
            write!(f, ". {}", self.ty)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_type_display() {
        assert_eq!(Type::Int.to_string(), "Int");
        assert_eq!(Type::function(Type::Int, Type::Bool).to_string(), "Int -> Bool");
        assert_eq!(
            Type::Tuple(vec![Type::Int, Type::String]).to_string(),
            "(Int, String)"
        );
        assert_eq!(Type::List(Box::new(Type::Int)).to_string(), "[Int]");
    }

    #[test]
    fn test_free_vars() {
        let ty = Type::function(Type::Var(TypeVar(0)), Type::Var(TypeVar(1)));
        let vars = ty.free_vars();
        assert!(vars.contains(&TypeVar(0)));
        assert!(vars.contains(&TypeVar(1)));
    }

    #[test]
    fn test_scheme_free_vars() {
        let scheme = Scheme::new(
            vec![TypeVar(0)],
            Type::function(Type::Var(TypeVar(0)), Type::Var(TypeVar(1))),
        );
        let vars = scheme.free_vars();
        assert!(!vars.contains(&TypeVar(0))); // Bound
        assert!(vars.contains(&TypeVar(1)));  // Free
    }
}
