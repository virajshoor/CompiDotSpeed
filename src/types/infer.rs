//! Type inference for expressions.

use super::{Type, TypeVar, Scheme, TypeEnv, Substitution, TypeChecker};
use super::subst::Substitute;
use super::unify::unify;
use crate::ast::*;
use crate::error::{CompileError, CompileResult, Span};

impl TypeChecker {
    /// Infer the type of an expression.
    pub fn infer_expr(&mut self, expr: &Expr, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        match &expr.kind {
            ExprKind::Literal(lit) => {
                let ty = self.infer_literal(lit);
                Ok((ty, Substitution::new()))
            }

            ExprKind::Var(ident) => {
                self.infer_var(&ident.name, expr.span, env)
            }

            ExprKind::Binary { op, left, right } => {
                self.infer_binary(*op, left, right, env)
            }

            ExprKind::Unary { op, operand } => {
                self.infer_unary(*op, operand, env)
            }

            ExprKind::App { func, arg } => {
                self.infer_application(func, arg, env)
            }

            ExprKind::Lambda { param, body } => {
                self.infer_lambda(param, body, env)
            }

            ExprKind::If { condition, then_branch, else_branch } => {
                self.infer_if(condition, then_branch, else_branch, env)
            }

            ExprKind::Match { scrutinee, arms } => {
                self.infer_match(scrutinee, arms, env)
            }

            ExprKind::Let { pattern, type_annotation, value, body } => {
                self.infer_let(pattern, type_annotation.as_ref(), value, body, env)
            }

            ExprKind::Block { statements, result } => {
                self.infer_block(statements, result.as_deref(), env)
            }

            ExprKind::List { elements } => {
                self.infer_list(elements, expr.span, env)
            }

            ExprKind::Tuple { elements } => {
                self.infer_tuple(elements, env)
            }

            ExprKind::Record { fields } => {
                self.infer_record(fields, env)
            }

            ExprKind::Field { record, field } => {
                self.infer_field_access(record, &field.name, expr.span, env)
            }

            ExprKind::Index { collection, index } => {
                self.infer_index(collection, index, expr.span, env)
            }

            ExprKind::Constructor { name, args } => {
                self.infer_constructor(&name.name, args, expr.span, env)
            }

            ExprKind::Say { value } => {
                let (_, subst) = self.infer_expr(value, env)?;
                Ok((Type::Unit, subst))
            }

            ExprKind::Ask { prompt } => {
                let (prompt_ty, subst) = self.infer_expr(prompt, env)?;
                let s2 = self.unify(&prompt_ty, &Type::String, prompt.span)?;
                Ok((Type::String, s2.compose(&subst)))
            }

            ExprKind::Panic { message } => {
                let (msg_ty, subst) = self.infer_expr(message, env)?;
                let s2 = self.unify(&msg_ty, &Type::String, message.span)?;
                // Panic returns any type (it never returns)
                Ok((self.fresh_var(), s2.compose(&subst)))
            }

            ExprKind::Annotated { expr, ty } => {
                let annotated_ty = self.type_expr_to_type(ty, &[], &[])?;
                let (inferred_ty, subst) = self.infer_expr(expr, env)?;
                let s2 = self.unify(&inferred_ty, &annotated_ty, expr.span)?;
                Ok((annotated_ty.apply(&s2), s2.compose(&subst)))
            }

            ExprKind::Paren(inner) => {
                self.infer_expr(inner, env)
            }

            ExprKind::Hole => {
                Ok((self.fresh_var(), Substitution::new()))
            }

            ExprKind::Error => {
                Ok((self.fresh_var(), Substitution::new()))
            }

            _ => {
                // For now, return a fresh variable for unsupported expressions
                Ok((self.fresh_var(), Substitution::new()))
            }
        }
    }

    /// Infer the type of a literal.
    fn infer_literal(&self, lit: &Literal) -> Type {
        match lit {
            Literal::Int(_) => Type::Int,
            Literal::Float(_) => Type::Float,
            Literal::Bool(_) => Type::Bool,
            Literal::Char(_) => Type::Char,
            Literal::String(_) => Type::String,
            Literal::Unit => Type::Unit,
        }
    }

    /// Infer the type of a variable.
    fn infer_var(&mut self, name: &str, span: Span, env: &TypeEnv) -> CompileResult<(Type, Substitution)> {
        match env.get(name) {
            Some(scheme) => {
                let ty = self.instantiate(scheme);
                Ok((ty, Substitution::new()))
            }
            None => {
                let similar = env.find_similar(name, 2);
                Err(crate::error::errors::undefined_variable(span, name, &similar))
            }
        }
    }

    /// Instantiate a type scheme with fresh type variables.
    pub fn instantiate(&mut self, scheme: &Scheme) -> Type {
        let mut subst = Substitution::new();
        for var in &scheme.vars {
            subst.insert(*var, self.fresh_var());
        }
        scheme.ty.apply(&subst)
    }

    /// Infer the type of a binary operation.
    fn infer_binary(&mut self, op: BinOp, left: &Expr, right: &Expr, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let (left_ty, s1) = self.infer_expr(left, env)?;
        let mut env_applied = env.apply(&s1);
        let (right_ty, s2) = self.infer_expr(right, &mut env_applied)?;
        let s = s2.compose(&s1);

        let result_ty = match op {
            // Arithmetic: Int -> Int -> Int (or Float -> Float -> Float)
            BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::FloorDiv | BinOp::Mod | BinOp::Pow => {
                let s3 = self.unify(&left_ty.apply(&s), &right_ty.apply(&s), left.span)?;
                (left_ty.apply(&s3.compose(&s)), s3.compose(&s))
            }

            // Comparison: a -> a -> Bool
            BinOp::Eq | BinOp::NotEq | BinOp::Lt | BinOp::Gt | BinOp::LtEq | BinOp::GtEq => {
                let s3 = self.unify(&left_ty.apply(&s), &right_ty.apply(&s), left.span)?;
                (Type::Bool, s3.compose(&s))
            }

            // Logical: Bool -> Bool -> Bool
            BinOp::And | BinOp::Or => {
                let s3 = self.unify(&left_ty.apply(&s), &Type::Bool, left.span)?;
                let s4 = self.unify(&right_ty.apply(&s3.compose(&s)), &Type::Bool, right.span)?;
                (Type::Bool, s4.compose(&s3).compose(&s))
            }

            // Cons: a -> [a] -> [a]
            BinOp::Cons => {
                let elem_ty = left_ty.apply(&s);
                let list_ty = Type::List(Box::new(elem_ty.clone()));
                let s3 = self.unify(&right_ty.apply(&s), &list_ty, right.span)?;
                (list_ty.apply(&s3), s3.compose(&s))
            }

            // Concat: [a] -> [a] -> [a] or String -> String -> String
            BinOp::Concat => {
                let s3 = self.unify(&left_ty.apply(&s), &right_ty.apply(&s), left.span)?;
                (left_ty.apply(&s3.compose(&s)), s3.compose(&s))
            }

            // Range: Int -> Int -> [Int]
            BinOp::Range | BinOp::RangeInclusive => {
                let s3 = self.unify(&left_ty.apply(&s), &Type::Int, left.span)?;
                let s4 = self.unify(&right_ty.apply(&s3.compose(&s)), &Type::Int, right.span)?;
                (Type::List(Box::new(Type::Int)), s4.compose(&s3).compose(&s))
            }

            // Pipeline and composition are handled at a higher level
            _ => (self.fresh_var(), s),
        };

        Ok(result_ty)
    }

    /// Infer the type of a unary operation.
    fn infer_unary(&mut self, op: UnaryOp, operand: &Expr, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let (operand_ty, s1) = self.infer_expr(operand, env)?;

        let (result_ty, s2) = match op {
            UnaryOp::Neg => {
                // Numeric negation
                (operand_ty.apply(&s1), s1)
            }
            UnaryOp::Not => {
                let s2 = self.unify(&operand_ty.apply(&s1), &Type::Bool, operand.span)?;
                (Type::Bool, s2.compose(&s1))
            }
        };

        Ok((result_ty, s2))
    }

    /// Infer the type of function application.
    fn infer_application(&mut self, func: &Expr, arg: &Expr, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let (func_ty, s1) = self.infer_expr(func, env)?;
        let (arg_ty, s2) = self.infer_expr(arg, &mut env.apply(&s1))?;
        let s = s2.compose(&s1);

        let result_ty = self.fresh_var();
        let expected_func_ty = Type::function(arg_ty.apply(&s), result_ty.clone());
        let s3 = self.unify(&func_ty.apply(&s), &expected_func_ty, func.span)?;

        Ok((result_ty.apply(&s3), s3.compose(&s)))
    }

    /// Infer the type of a lambda expression.
    fn infer_lambda(&mut self, param: &Pattern, body: &Expr, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let param_ty = self.fresh_var();

        // Extend environment with parameter
        let mut local_env = env.clone();
        self.bind_pattern(&mut local_env, param, &param_ty)?;

        let (body_ty, s1) = self.infer_expr(body, &mut local_env)?;

        let func_ty = Type::function(param_ty.apply(&s1), body_ty);
        Ok((func_ty, s1))
    }

    /// Infer the type of an if expression.
    fn infer_if(
        &mut self,
        condition: &Expr,
        then_branch: &Expr,
        else_branch: &Expr,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let (cond_ty, s1) = self.infer_expr(condition, env)?;
        let s2 = self.unify(&cond_ty.apply(&s1), &Type::Bool, condition.span)?;
        let s = s2.compose(&s1);

        let (then_ty, s3) = self.infer_expr(then_branch, &mut env.apply(&s))?;
        let s = s3.compose(&s);

        let (else_ty, s4) = self.infer_expr(else_branch, &mut env.apply(&s))?;
        let s = s4.compose(&s);

        let s5 = self.unify(&then_ty.apply(&s), &else_ty.apply(&s), then_branch.span)?;
        let s = s5.compose(&s);

        Ok((then_ty.apply(&s), s))
    }

    /// Infer the type of a match expression.
    fn infer_match(&mut self, scrutinee: &Expr, arms: &[MatchArm], env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let (scrutinee_ty, mut subst) = self.infer_expr(scrutinee, env)?;

        let result_ty = self.fresh_var();

        for arm in arms {
            // Bind pattern variables
            let mut arm_env = env.apply(&subst);
            self.bind_pattern(&mut arm_env, &arm.pattern, &scrutinee_ty.apply(&subst))?;

            // Check guard if present
            if let Some(guard) = &arm.guard {
                let (guard_ty, s) = self.infer_expr(guard, &mut arm_env)?;
                let s2 = self.unify(&guard_ty, &Type::Bool, guard.span)?;
                subst = s2.compose(&s).compose(&subst);
            }

            // Infer body type
            let (body_ty, s) = self.infer_expr(&arm.body, &mut arm_env)?;
            subst = s.compose(&subst);

            // Unify with result type
            let s2 = self.unify(&body_ty.apply(&subst), &result_ty.apply(&subst), arm.body.span)?;
            subst = s2.compose(&subst);
        }

        Ok((result_ty.apply(&subst), subst))
    }

    /// Infer the type of a let expression.
    fn infer_let(
        &mut self,
        pattern: &Pattern,
        type_annotation: Option<&TypeExpr>,
        value: &Expr,
        body: &Expr,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let (value_ty, s1) = self.infer_expr(value, env)?;

        // Apply type annotation if present
        let value_ty = if let Some(ann) = type_annotation {
            let ann_ty = self.type_expr_to_type(ann, &[], &[])?;
            let s2 = self.unify(&value_ty.apply(&s1), &ann_ty, ann.span)?;
            ann_ty.apply(&s2)
        } else {
            value_ty.apply(&s1)
        };

        // Extend environment
        let mut local_env = env.apply(&s1);
        self.bind_pattern(&mut local_env, pattern, &value_ty)?;

        let (body_ty, s2) = self.infer_expr(body, &mut local_env)?;
        Ok((body_ty, s2.compose(&s1)))
    }

    /// Infer the type of a block.
    fn infer_block(
        &mut self,
        statements: &[Statement],
        result: Option<&Expr>,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let mut local_env = env.clone();
        let mut subst = Substitution::new();

        for stmt in statements {
            match stmt {
                Statement::Let { pattern, type_annotation, value } => {
                    let (value_ty, s) = self.infer_expr(value, &mut local_env)?;
                    subst = s.compose(&subst);

                    let value_ty = if let Some(ann) = type_annotation {
                        let ann_ty = self.type_expr_to_type(ann, &[], &[])?;
                        let s2 = self.unify(&value_ty.apply(&subst), &ann_ty, ann.span)?;
                        subst = s2.compose(&subst);
                        ann_ty.apply(&subst)
                    } else {
                        value_ty.apply(&subst)
                    };

                    self.bind_pattern(&mut local_env, pattern, &value_ty)?;
                }
                Statement::Expr(expr) => {
                    let (_, s) = self.infer_expr(expr, &mut local_env)?;
                    subst = s.compose(&subst);
                }
            }
        }

        let result_ty = if let Some(result) = result {
            let (ty, s) = self.infer_expr(result, &mut local_env)?;
            subst = s.compose(&subst);
            ty
        } else {
            Type::Unit
        };

        Ok((result_ty.apply(&subst), subst))
    }

    /// Infer the type of a list.
    fn infer_list(&mut self, elements: &[Expr], span: Span, env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        if elements.is_empty() {
            let elem_ty = self.fresh_var();
            return Ok((Type::List(Box::new(elem_ty)), Substitution::new()));
        }

        let (first_ty, mut subst) = self.infer_expr(&elements[0], env)?;

        for elem in &elements[1..] {
            let (elem_ty, s) = self.infer_expr(elem, &mut env.apply(&subst))?;
            subst = s.compose(&subst);

            let s2 = self.unify(&first_ty.apply(&subst), &elem_ty.apply(&subst), elem.span)?;
            subst = s2.compose(&subst);
        }

        Ok((Type::List(Box::new(first_ty.apply(&subst))), subst))
    }

    /// Infer the type of a tuple.
    fn infer_tuple(&mut self, elements: &[Expr], env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let mut elem_types = Vec::new();
        let mut subst = Substitution::new();

        for elem in elements {
            let (elem_ty, s) = self.infer_expr(elem, &mut env.apply(&subst))?;
            subst = s.compose(&subst);
            elem_types.push(elem_ty.apply(&subst));
        }

        Ok((Type::Tuple(elem_types), subst))
    }

    /// Infer the type of a record.
    fn infer_record(&mut self, fields: &[(Ident, Expr)], env: &mut TypeEnv) -> CompileResult<(Type, Substitution)> {
        let mut field_types = Vec::new();
        let mut subst = Substitution::new();

        for (name, expr) in fields {
            let (field_ty, s) = self.infer_expr(expr, &mut env.apply(&subst))?;
            subst = s.compose(&subst);
            field_types.push((name.name.clone(), field_ty.apply(&subst)));
        }

        Ok((Type::Record(field_types), subst))
    }

    /// Infer the type of field access.
    fn infer_field_access(
        &mut self,
        record: &Expr,
        field: &str,
        span: Span,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let (record_ty, subst) = self.infer_expr(record, env)?;

        match &record_ty.apply(&subst) {
            Type::Record(fields) => {
                for (name, ty) in fields {
                    if name == field {
                        return Ok((ty.clone(), subst));
                    }
                }
                Err(CompileError::type_error(
                    span,
                    format!("record has no field '{}'", field),
                ))
            }
            _ => Err(CompileError::type_error(
                span,
                format!("cannot access field '{}' on non-record type", field),
            )),
        }
    }

    /// Infer the type of index access.
    fn infer_index(
        &mut self,
        collection: &Expr,
        index: &Expr,
        span: Span,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let (coll_ty, s1) = self.infer_expr(collection, env)?;
        let (index_ty, s2) = self.infer_expr(index, &mut env.apply(&s1))?;
        let subst = s2.compose(&s1);

        // Index should be Int
        let s3 = self.unify(&index_ty.apply(&subst), &Type::Int, index.span)?;
        let subst = s3.compose(&subst);

        // Determine element type
        match &coll_ty.apply(&subst) {
            Type::List(elem) => Ok((elem.as_ref().clone(), subst)),
            Type::String => Ok((Type::Char, subst)),
            _ => Err(CompileError::type_error(
                span,
                format!("cannot index into type {}", coll_ty.apply(&subst)),
            )),
        }
    }

    /// Infer the type of a constructor application.
    fn infer_constructor(
        &mut self,
        name: &str,
        args: &[Expr],
        span: Span,
        env: &mut TypeEnv,
    ) -> CompileResult<(Type, Substitution)> {
        let scheme = env.get(name).ok_or_else(|| {
            CompileError::name_error(span, format!("undefined constructor '{}'", name))
        })?;

        let mut constructor_ty = self.instantiate(scheme);
        let mut subst = Substitution::new();

        for arg in args {
            let (arg_ty, s) = self.infer_expr(arg, &mut env.apply(&subst))?;
            subst = s.compose(&subst);

            // Extract parameter and result from constructor type
            match constructor_ty.apply(&subst) {
                Type::Function(param, result) => {
                    let s2 = self.unify(&arg_ty.apply(&subst), &param, arg.span)?;
                    subst = s2.compose(&subst);
                    constructor_ty = *result;
                }
                _ => {
                    return Err(CompileError::type_error(
                        arg.span,
                        format!("too many arguments to constructor '{}'", name),
                    ));
                }
            }
        }

        Ok((constructor_ty.apply(&subst), subst))
    }

    /// Wrapper for unification with error handling.
    pub fn unify(&mut self, t1: &Type, t2: &Type, span: Span) -> CompileResult<Substitution> {
        unify(t1, t2, span)
    }
}
