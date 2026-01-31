//! Type unification for type inference.

use super::ty::{Type, TypeVar};
use super::subst::Substitution;
use crate::error::{CompileError, CompileResult, Span};

/// Unify two types, returning a substitution that makes them equal.
pub fn unify(t1: &Type, t2: &Type, span: Span) -> CompileResult<Substitution> {
    match (t1, t2) {
        // Same types unify trivially
        (Type::Int, Type::Int) => Ok(Substitution::new()),
        (Type::Float, Type::Float) => Ok(Substitution::new()),
        (Type::Bool, Type::Bool) => Ok(Substitution::new()),
        (Type::Char, Type::Char) => Ok(Substitution::new()),
        (Type::String, Type::String) => Ok(Substitution::new()),
        (Type::Unit, Type::Unit) => Ok(Substitution::new()),

        // Type variable unification
        (Type::Var(v), t) | (t, Type::Var(v)) => {
            if t == &Type::Var(*v) {
                Ok(Substitution::new())
            } else if t.contains_var(*v) {
                // Occurs check: prevent infinite types
                Err(CompileError::type_error(
                    span,
                    format!("infinite type: {} occurs in {}", v, t),
                )
                .with_note("This would create an infinite type, which is not allowed"))
            } else {
                Ok(Substitution::single(*v, t.clone()))
            }
        }

        // Function types
        (Type::Function(p1, r1), Type::Function(p2, r2)) => {
            let s1 = unify(p1, p2, span)?;
            let r1_applied = apply_subst(r1, &s1);
            let r2_applied = apply_subst(r2, &s1);
            let s2 = unify(&r1_applied, &r2_applied, span)?;
            Ok(s2.compose(&s1))
        }

        // Tuple types
        (Type::Tuple(elems1), Type::Tuple(elems2)) => {
            if elems1.len() != elems2.len() {
                return Err(CompileError::type_error(
                    span,
                    format!(
                        "tuple size mismatch: expected {} elements, found {}",
                        elems1.len(),
                        elems2.len()
                    ),
                ));
            }

            let mut subst = Substitution::new();
            for (e1, e2) in elems1.iter().zip(elems2.iter()) {
                let e1_applied = apply_subst(e1, &subst);
                let e2_applied = apply_subst(e2, &subst);
                let s = unify(&e1_applied, &e2_applied, span)?;
                subst = s.compose(&subst);
            }
            Ok(subst)
        }

        // List types
        (Type::List(e1), Type::List(e2)) => unify(e1, e2, span),

        // Record types
        (Type::Record(fields1), Type::Record(fields2)) => {
            // For simplicity, require same fields in same order
            if fields1.len() != fields2.len() {
                return Err(CompileError::type_error(
                    span,
                    format!(
                        "record field count mismatch: expected {} fields, found {}",
                        fields1.len(),
                        fields2.len()
                    ),
                ));
            }

            let mut subst = Substitution::new();
            for ((n1, t1), (n2, t2)) in fields1.iter().zip(fields2.iter()) {
                if n1 != n2 {
                    return Err(CompileError::type_error(
                        span,
                        format!("record field name mismatch: expected '{}', found '{}'", n1, n2),
                    ));
                }

                let t1_applied = apply_subst(t1, &subst);
                let t2_applied = apply_subst(t2, &subst);
                let s = unify(&t1_applied, &t2_applied, span)?;
                subst = s.compose(&subst);
            }
            Ok(subst)
        }

        // Named types
        (Type::Named(name1, args1), Type::Named(name2, args2)) => {
            if name1 != name2 {
                return Err(CompileError::type_error(
                    span,
                    format!("type mismatch: expected {}, found {}", name1, name2),
                ));
            }

            if args1.len() != args2.len() {
                return Err(CompileError::type_error(
                    span,
                    format!(
                        "type argument count mismatch for {}: expected {}, found {}",
                        name1,
                        args1.len(),
                        args2.len()
                    ),
                ));
            }

            let mut subst = Substitution::new();
            for (a1, a2) in args1.iter().zip(args2.iter()) {
                let a1_applied = apply_subst(a1, &subst);
                let a2_applied = apply_subst(a2, &subst);
                let s = unify(&a1_applied, &a2_applied, span)?;
                subst = s.compose(&subst);
            }
            Ok(subst)
        }

        // Type mismatch
        _ => Err(CompileError::type_error(
            span,
            format!("type mismatch: expected {}, found {}", t1, t2),
        )
        .with_note("These types are incompatible")),
    }
}

/// Apply a substitution to a type.
fn apply_subst(ty: &Type, subst: &Substitution) -> Type {
    use super::subst::Substitute;
    ty.apply(subst)
}

/// Unify multiple types with a single expected type.
pub fn unify_all(types: &[Type], expected: &Type, span: Span) -> CompileResult<Substitution> {
    let mut subst = Substitution::new();
    for ty in types {
        let ty_applied = apply_subst(ty, &subst);
        let expected_applied = apply_subst(expected, &subst);
        let s = unify(&ty_applied, &expected_applied, span)?;
        subst = s.compose(&subst);
    }
    Ok(subst)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Span;

    fn dummy_span() -> Span {
        Span::dummy()
    }

    #[test]
    fn test_unify_same_types() {
        assert!(unify(&Type::Int, &Type::Int, dummy_span()).is_ok());
        assert!(unify(&Type::Bool, &Type::Bool, dummy_span()).is_ok());
    }

    #[test]
    fn test_unify_var_with_concrete() {
        let result = unify(&Type::Var(TypeVar(0)), &Type::Int, dummy_span()).unwrap();
        assert_eq!(result.get(TypeVar(0)), Some(&Type::Int));
    }

    #[test]
    fn test_unify_functions() {
        let f1 = Type::function(Type::Var(TypeVar(0)), Type::Int);
        let f2 = Type::function(Type::Bool, Type::Int);

        let result = unify(&f1, &f2, dummy_span()).unwrap();
        assert_eq!(result.get(TypeVar(0)), Some(&Type::Bool));
    }

    #[test]
    fn test_unify_mismatch() {
        let result = unify(&Type::Int, &Type::Bool, dummy_span());
        assert!(result.is_err());
    }

    #[test]
    fn test_occurs_check() {
        // a = [a] should fail
        let ty = Type::List(Box::new(Type::Var(TypeVar(0))));
        let result = unify(&Type::Var(TypeVar(0)), &ty, dummy_span());
        assert!(result.is_err());
    }
}
