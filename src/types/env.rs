//! Type environment for type checking.

use std::collections::{HashMap, HashSet};
use super::ty::{Type, TypeVar, Scheme};
use super::subst::{Substitution, Substitute};

/// A type environment mapping names to type schemes.
#[derive(Debug, Clone, Default)]
pub struct TypeEnv {
    bindings: HashMap<String, Scheme>,
}

impl TypeEnv {
    /// Create a new empty environment.
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    /// Insert a binding.
    pub fn insert(&mut self, name: String, scheme: Scheme) {
        self.bindings.insert(name, scheme);
    }

    /// Look up a name.
    pub fn get(&self, name: &str) -> Option<&Scheme> {
        self.bindings.get(name)
    }

    /// Remove a binding.
    pub fn remove(&mut self, name: &str) -> Option<Scheme> {
        self.bindings.remove(name)
    }

    /// Check if a name is bound.
    pub fn contains(&self, name: &str) -> bool {
        self.bindings.contains_key(name)
    }

    /// Get all bound names.
    pub fn names(&self) -> impl Iterator<Item = &String> {
        self.bindings.keys()
    }

    /// Get all free type variables in the environment.
    pub fn free_vars(&self) -> HashSet<TypeVar> {
        let mut vars = HashSet::new();
        for scheme in self.bindings.values() {
            vars.extend(scheme.free_vars());
        }
        vars
    }

    /// Create a new environment with an additional binding.
    pub fn extend(&self, name: String, scheme: Scheme) -> Self {
        let mut new_env = self.clone();
        new_env.insert(name, scheme);
        new_env
    }

    /// Create a new environment with multiple additional bindings.
    pub fn extend_many(&self, bindings: impl IntoIterator<Item = (String, Scheme)>) -> Self {
        let mut new_env = self.clone();
        for (name, scheme) in bindings {
            new_env.insert(name, scheme);
        }
        new_env
    }

    /// Find similar names for error reporting.
    pub fn find_similar(&self, name: &str, max_distance: usize) -> Vec<&str> {
        crate::error::find_similar_names(
            name,
            &self.bindings.keys().map(|s| s.as_str()).collect::<Vec<_>>(),
            max_distance,
        )
        .into_iter()
        .collect()
    }
}

impl Substitute for TypeEnv {
    fn apply(&self, subst: &Substitution) -> Self {
        TypeEnv {
            bindings: self
                .bindings
                .iter()
                .map(|(name, scheme)| (name.clone(), scheme.apply(subst)))
                .collect(),
        }
    }
}

/// A scoped type environment that supports entering and leaving scopes.
#[derive(Debug)]
pub struct ScopedTypeEnv {
    scopes: Vec<HashMap<String, Scheme>>,
}

impl ScopedTypeEnv {
    /// Create a new scoped environment.
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    /// Create from an existing environment.
    pub fn from_env(env: &TypeEnv) -> Self {
        Self {
            scopes: vec![env.bindings.clone()],
        }
    }

    /// Enter a new scope.
    pub fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    /// Leave the current scope.
    pub fn leave_scope(&mut self) {
        if self.scopes.len() > 1 {
            self.scopes.pop();
        }
    }

    /// Insert a binding in the current scope.
    pub fn insert(&mut self, name: String, scheme: Scheme) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, scheme);
        }
    }

    /// Look up a name, searching from innermost to outermost scope.
    pub fn get(&self, name: &str) -> Option<&Scheme> {
        for scope in self.scopes.iter().rev() {
            if let Some(scheme) = scope.get(name) {
                return Some(scheme);
            }
        }
        None
    }

    /// Convert to a flat TypeEnv.
    pub fn to_env(&self) -> TypeEnv {
        let mut env = TypeEnv::new();
        for scope in &self.scopes {
            for (name, scheme) in scope {
                env.insert(name.clone(), scheme.clone());
            }
        }
        env
    }

    /// Get all free type variables.
    pub fn free_vars(&self) -> HashSet<TypeVar> {
        let mut vars = HashSet::new();
        for scope in &self.scopes {
            for scheme in scope.values() {
                vars.extend(scheme.free_vars());
            }
        }
        vars
    }
}

impl Default for ScopedTypeEnv {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_basic() {
        let mut env = TypeEnv::new();
        env.insert("x".to_string(), Scheme::mono(Type::Int));

        assert!(env.contains("x"));
        assert!(!env.contains("y"));
        assert_eq!(env.get("x").unwrap().ty, Type::Int);
    }

    #[test]
    fn test_scoped_env() {
        let mut env = ScopedTypeEnv::new();
        env.insert("x".to_string(), Scheme::mono(Type::Int));

        env.enter_scope();
        env.insert("y".to_string(), Scheme::mono(Type::Bool));
        env.insert("x".to_string(), Scheme::mono(Type::String)); // Shadow

        assert_eq!(env.get("x").unwrap().ty, Type::String);
        assert_eq!(env.get("y").unwrap().ty, Type::Bool);

        env.leave_scope();

        assert_eq!(env.get("x").unwrap().ty, Type::Int);
        assert!(env.get("y").is_none());
    }
}
