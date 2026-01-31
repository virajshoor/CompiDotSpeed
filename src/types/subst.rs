//! Type substitutions for type inference.

use std::collections::HashMap;
use super::ty::{Type, TypeVar, Scheme};

/// A substitution mapping type variables to types.
#[derive(Debug, Clone, Default)]
pub struct Substitution {
    mappings: HashMap<TypeVar, Type>,
}

impl Substitution {
    /// Create an empty substitution.
    pub fn new() -> Self {
        Self {
            mappings: HashMap::new(),
        }
    }

    /// Create a substitution from a single mapping.
    pub fn single(var: TypeVar, ty: Type) -> Self {
        let mut s = Self::new();
        s.mappings.insert(var, ty);
        s
    }

    /// Insert a mapping.
    pub fn insert(&mut self, var: TypeVar, ty: Type) {
        self.mappings.insert(var, ty);
    }

    /// Look up a type variable.
    pub fn get(&self, var: TypeVar) -> Option<&Type> {
        self.mappings.get(&var)
    }

    /// Check if the substitution is empty.
    pub fn is_empty(&self) -> bool {
        self.mappings.is_empty()
    }

    /// Compose two substitutions: (s1 `compose` s2) applies s2 first, then s1.
    pub fn compose(&self, other: &Substitution) -> Substitution {
        let mut result = Substitution::new();

        // Apply self to all types in other
        for (var, ty) in &other.mappings {
            result.mappings.insert(*var, ty.apply(self));
        }

        // Add all mappings from self that aren't in other
        for (var, ty) in &self.mappings {
            result.mappings.entry(*var).or_insert_with(|| ty.clone());
        }

        result
    }

    /// Get an iterator over the mappings.
    pub fn iter(&self) -> impl Iterator<Item = (&TypeVar, &Type)> {
        self.mappings.iter()
    }
}

/// Trait for types that can have substitutions applied.
pub trait Substitute {
    /// Apply a substitution to this value.
    fn apply(&self, subst: &Substitution) -> Self;
}

impl Substitute for Type {
    fn apply(&self, subst: &Substitution) -> Self {
        match self {
            Type::Var(v) => {
                if let Some(ty) = subst.get(*v) {
                    // Apply recursively in case the substitution contains variables
                    ty.apply(subst)
                } else {
                    self.clone()
                }
            }
            Type::Function(param, result) => {
                Type::function(param.apply(subst), result.apply(subst))
            }
            Type::Tuple(elements) => {
                Type::Tuple(elements.iter().map(|e| e.apply(subst)).collect())
            }
            Type::List(elem) => {
                Type::List(Box::new(elem.apply(subst)))
            }
            Type::Record(fields) => {
                Type::Record(
                    fields
                        .iter()
                        .map(|(name, ty)| (name.clone(), ty.apply(subst)))
                        .collect(),
                )
            }
            Type::Named(name, args) => {
                Type::Named(
                    name.clone(),
                    args.iter().map(|a| a.apply(subst)).collect(),
                )
            }
            // Primitive types don't contain type variables
            _ => self.clone(),
        }
    }
}

impl Substitute for Scheme {
    fn apply(&self, subst: &Substitution) -> Self {
        // Remove bound variables from the substitution
        let mut filtered = subst.clone();
        for var in &self.vars {
            filtered.mappings.remove(var);
        }

        Scheme::new(self.vars.clone(), self.ty.apply(&filtered))
    }
}

impl<T: Substitute> Substitute for Vec<T> {
    fn apply(&self, subst: &Substitution) -> Self {
        self.iter().map(|t| t.apply(subst)).collect()
    }
}

impl<T: Substitute> Substitute for Option<T> {
    fn apply(&self, subst: &Substitution) -> Self {
        self.as_ref().map(|t| t.apply(subst))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_simple() {
        let subst = Substitution::single(TypeVar(0), Type::Int);
        let ty = Type::Var(TypeVar(0));
        assert_eq!(ty.apply(&subst), Type::Int);
    }

    #[test]
    fn test_apply_function() {
        let subst = Substitution::single(TypeVar(0), Type::Int);
        let ty = Type::function(Type::Var(TypeVar(0)), Type::Var(TypeVar(1)));
        let result = ty.apply(&subst);

        match result {
            Type::Function(param, _) => {
                assert_eq!(*param, Type::Int);
            }
            _ => panic!("Expected function type"),
        }
    }

    #[test]
    fn test_compose() {
        let s1 = Substitution::single(TypeVar(0), Type::Int);
        let s2 = Substitution::single(TypeVar(1), Type::Var(TypeVar(0)));

        let composed = s1.compose(&s2);

        // TypeVar(1) should map to Int (through TypeVar(0))
        let ty = Type::Var(TypeVar(1));
        assert_eq!(ty.apply(&composed), Type::Int);
    }
}
