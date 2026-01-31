//! Type system for CompiDotSpeed.
//!
//! Implements Hindley-Milner type inference with:
//! - Full type inference (types are optional)
//! - Parametric polymorphism (generics)
//! - Algebraic data types
//! - Row polymorphism for records (optional)

mod infer;
mod ty;
mod unify;
mod env;
mod subst;

pub use infer::*;
pub use ty::*;
pub use unify::*;
pub use env::*;
pub use subst::*;

use crate::error::{CompileError, CompileResult, Diagnostics, Span};
use crate::ast::{Program, Expr, Pattern, TypeExpr};

/// Type check a program.
pub fn type_check(program: &Program) -> (TypedProgram, Diagnostics) {
    let mut checker = TypeChecker::new();
    checker.check_program(program)
}

/// Type check a single expression.
pub fn type_check_expr(expr: &Expr) -> CompileResult<(Type, Substitution)> {
    let mut checker = TypeChecker::new();
    checker.infer_expr(expr, &mut TypeEnv::new())
}

/// A type-checked program with inferred types.
#[derive(Debug, Clone)]
pub struct TypedProgram {
    /// Types of all top-level definitions
    pub definitions: indexmap::IndexMap<String, Scheme>,
    /// Types of all type constructors
    pub constructors: indexmap::IndexMap<String, Scheme>,
}

impl TypedProgram {
    pub fn new() -> Self {
        Self {
            definitions: indexmap::IndexMap::new(),
            constructors: indexmap::IndexMap::new(),
        }
    }
}

impl Default for TypedProgram {
    fn default() -> Self {
        Self::new()
    }
}

/// The main type checker.
pub struct TypeChecker {
    /// Counter for generating fresh type variables
    var_counter: u64,
    /// Accumulated diagnostics
    diagnostics: Diagnostics,
}

impl TypeChecker {
    /// Create a new type checker.
    pub fn new() -> Self {
        Self {
            var_counter: 0,
            diagnostics: Diagnostics::new(),
        }
    }

    /// Generate a fresh type variable.
    pub fn fresh_var(&mut self) -> Type {
        let var = TypeVar(self.var_counter);
        self.var_counter += 1;
        Type::Var(var)
    }

    /// Type check a complete program.
    pub fn check_program(&mut self, program: &Program) -> (TypedProgram, Diagnostics) {
        let mut typed = TypedProgram::new();
        let mut env = TypeEnv::new();

        // Add built-in types
        self.add_builtins(&mut env);

        // First pass: collect type definitions
        for item in &program.items {
            if let crate::ast::Item::TypeDef(typedef) = item {
                if let Err(e) = self.add_type_def(&mut env, &mut typed, typedef) {
                    self.diagnostics.error(e);
                }
            }
        }

        // Second pass: infer types for definitions
        for item in &program.items {
            match item {
                crate::ast::Item::Let(binding) => {
                    match self.check_let_binding(&mut env, binding) {
                        Ok((name, scheme)) => {
                            typed.definitions.insert(name.clone(), scheme.clone());
                            env.insert(name, scheme);
                        }
                        Err(e) => self.diagnostics.error(e),
                    }
                }
                crate::ast::Item::Function(func) => {
                    match self.check_function(&mut env, func) {
                        Ok((name, scheme)) => {
                            typed.definitions.insert(name.clone(), scheme.clone());
                            env.insert(name, scheme);
                        }
                        Err(e) => self.diagnostics.error(e),
                    }
                }
                crate::ast::Item::Expr(expr) => {
                    if let Err(e) = self.infer_expr(expr, &mut env) {
                        self.diagnostics.error(e);
                    }
                }
                _ => {}
            }
        }

        (typed, std::mem::take(&mut self.diagnostics))
    }

    /// Add built-in types and functions to the environment.
    fn add_builtins(&mut self, env: &mut TypeEnv) {
        // Primitive types are built-in

        // Built-in functions
        // say : a -> ()
        let say_type = Scheme::new(
            vec![TypeVar(1000)],
            Type::function(Type::Var(TypeVar(1000)), Type::Unit),
        );
        env.insert("say".to_string(), say_type);

        // ask : String -> String
        let ask_type = Scheme::mono(Type::function(Type::String, Type::String));
        env.insert("ask".to_string(), ask_type);

        // Arithmetic operators: Int -> Int -> Int
        let int_binop = Scheme::mono(Type::function(
            Type::Int,
            Type::function(Type::Int, Type::Int),
        ));

        // Comparison operators: a -> a -> Bool
        let cmp_type = Scheme::new(
            vec![TypeVar(1001)],
            Type::function(
                Type::Var(TypeVar(1001)),
                Type::function(Type::Var(TypeVar(1001)), Type::Bool),
            ),
        );

        // String concatenation: String -> String -> String
        let string_concat = Scheme::mono(Type::function(
            Type::String,
            Type::function(Type::String, Type::String),
        ));

        // List functions
        // head : [a] -> Option[a]
        let head_type = Scheme::new(
            vec![TypeVar(1002)],
            Type::function(
                Type::List(Box::new(Type::Var(TypeVar(1002)))),
                Type::option(Type::Var(TypeVar(1002))),
            ),
        );
        env.insert("head".to_string(), head_type);

        // tail : [a] -> [a]
        let tail_type = Scheme::new(
            vec![TypeVar(1003)],
            Type::function(
                Type::List(Box::new(Type::Var(TypeVar(1003)))),
                Type::List(Box::new(Type::Var(TypeVar(1003)))),
            ),
        );
        env.insert("tail".to_string(), tail_type);

        // length : [a] -> Int
        let length_type = Scheme::new(
            vec![TypeVar(1004)],
            Type::function(
                Type::List(Box::new(Type::Var(TypeVar(1004)))),
                Type::Int,
            ),
        );
        env.insert("length".to_string(), length_type);

        // map : (a -> b) -> [a] -> [b]
        let map_type = Scheme::new(
            vec![TypeVar(1005), TypeVar(1006)],
            Type::function(
                Type::function(Type::Var(TypeVar(1005)), Type::Var(TypeVar(1006))),
                Type::function(
                    Type::List(Box::new(Type::Var(TypeVar(1005)))),
                    Type::List(Box::new(Type::Var(TypeVar(1006)))),
                ),
            ),
        );
        env.insert("map".to_string(), map_type);

        // filter : (a -> Bool) -> [a] -> [a]
        let filter_type = Scheme::new(
            vec![TypeVar(1007)],
            Type::function(
                Type::function(Type::Var(TypeVar(1007)), Type::Bool),
                Type::function(
                    Type::List(Box::new(Type::Var(TypeVar(1007)))),
                    Type::List(Box::new(Type::Var(TypeVar(1007)))),
                ),
            ),
        );
        env.insert("filter".to_string(), filter_type);

        // fold : (b -> a -> b) -> b -> [a] -> b
        let fold_type = Scheme::new(
            vec![TypeVar(1008), TypeVar(1009)],
            Type::function(
                Type::function(
                    Type::Var(TypeVar(1009)),
                    Type::function(Type::Var(TypeVar(1008)), Type::Var(TypeVar(1009))),
                ),
                Type::function(
                    Type::Var(TypeVar(1009)),
                    Type::function(
                        Type::List(Box::new(Type::Var(TypeVar(1008)))),
                        Type::Var(TypeVar(1009)),
                    ),
                ),
            ),
        );
        env.insert("fold".to_string(), fold_type);

        // sum : [Int] -> Int
        let sum_type = Scheme::mono(Type::function(
            Type::List(Box::new(Type::Int)),
            Type::Int,
        ));
        env.insert("sum".to_string(), sum_type);

        // to_string : a -> String
        let to_string_type = Scheme::new(
            vec![TypeVar(1010)],
            Type::function(Type::Var(TypeVar(1010)), Type::String),
        );
        env.insert("to_string".to_string(), to_string_type);

        // sqrt : Float -> Float
        let sqrt_type = Scheme::mono(Type::function(Type::Float, Type::Float));
        env.insert("sqrt".to_string(), sqrt_type);
    }

    /// Add a type definition to the environment.
    fn add_type_def(
        &mut self,
        env: &mut TypeEnv,
        typed: &mut TypedProgram,
        typedef: &crate::ast::TypeDef,
    ) -> CompileResult<()> {
        let name = &typedef.name.name;
        let type_params: Vec<TypeVar> = typedef
            .type_params
            .iter()
            .enumerate()
            .map(|(i, _)| TypeVar(2000 + i as u64))
            .collect();

        // Create the type being defined
        let defined_type = if type_params.is_empty() {
            Type::Named(name.clone(), Vec::new())
        } else {
            Type::Named(
                name.clone(),
                type_params.iter().map(|v| Type::Var(*v)).collect(),
            )
        };

        // Process variants for sum types
        match &typedef.variants {
            crate::ast::TypeBody::Sum(variants) => {
                for variant in variants {
                    let variant_name = &variant.name.name;

                    // Build constructor type
                    let mut result_type = defined_type.clone();

                    // Add field types as parameters
                    for field_ty in variant.fields.iter().rev() {
                        let param_ty = self.type_expr_to_type(field_ty, &type_params, &typedef.type_params)?;
                        result_type = Type::function(param_ty, result_type);
                    }

                    let scheme = Scheme::new(type_params.clone(), result_type);
                    typed.constructors.insert(variant_name.clone(), scheme.clone());
                    env.insert(variant_name.clone(), scheme);
                }
            }
            crate::ast::TypeBody::Record(fields) => {
                // Record types create a single constructor with the same name
                let mut result_type = defined_type.clone();

                for field in fields.iter().rev() {
                    let field_ty = self.type_expr_to_type(&field.ty, &type_params, &typedef.type_params)?;
                    result_type = Type::function(field_ty, result_type);
                }

                let scheme = Scheme::new(type_params.clone(), result_type);
                typed.constructors.insert(name.clone(), scheme.clone());
                env.insert(name.clone(), scheme);
            }
            crate::ast::TypeBody::Alias(_) => {
                // Type aliases don't create constructors
            }
        }

        Ok(())
    }

    /// Convert a type expression to an internal type.
    fn type_expr_to_type(
        &mut self,
        ty_expr: &TypeExpr,
        type_params: &[TypeVar],
        param_names: &[crate::ast::Ident],
    ) -> CompileResult<Type> {
        match &ty_expr.kind {
            crate::ast::TypeExprKind::Named { name, args } => {
                // Check if it's a type parameter
                for (i, param) in param_names.iter().enumerate() {
                    if param.name == name.name {
                        return Ok(Type::Var(type_params[i]));
                    }
                }

                // Built-in types
                let ty = match name.name.as_str() {
                    "Int" => Type::Int,
                    "Float" => Type::Float,
                    "Bool" => Type::Bool,
                    "Char" => Type::Char,
                    "String" => Type::String,
                    "Unit" => Type::Unit,
                    _ => {
                        let type_args = args
                            .iter()
                            .map(|a| self.type_expr_to_type(a, type_params, param_names))
                            .collect::<Result<Vec<_>, _>>()?;
                        Type::Named(name.name.clone(), type_args)
                    }
                };
                Ok(ty)
            }
            crate::ast::TypeExprKind::Var(name) => {
                // Check if it's a type parameter
                for (i, param) in param_names.iter().enumerate() {
                    if param.name == name.name {
                        return Ok(Type::Var(type_params[i]));
                    }
                }
                // Otherwise it's a fresh type variable
                Ok(self.fresh_var())
            }
            crate::ast::TypeExprKind::Function { param, result } => {
                let p = self.type_expr_to_type(param, type_params, param_names)?;
                let r = self.type_expr_to_type(result, type_params, param_names)?;
                Ok(Type::function(p, r))
            }
            crate::ast::TypeExprKind::Tuple(elements) => {
                let elem_types = elements
                    .iter()
                    .map(|e| self.type_expr_to_type(e, type_params, param_names))
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Type::Tuple(elem_types))
            }
            crate::ast::TypeExprKind::List(elem) => {
                let e = self.type_expr_to_type(elem, type_params, param_names)?;
                Ok(Type::List(Box::new(e)))
            }
            crate::ast::TypeExprKind::Record { fields, .. } => {
                let field_types = fields
                    .iter()
                    .map(|(name, ty)| {
                        let t = self.type_expr_to_type(ty, type_params, param_names)?;
                        Ok((name.name.clone(), t))
                    })
                    .collect::<Result<Vec<_>, CompileError>>()?;
                Ok(Type::Record(field_types))
            }
            crate::ast::TypeExprKind::Unit => Ok(Type::Unit),
            crate::ast::TypeExprKind::Hole => Ok(self.fresh_var()),
        }
    }

    /// Check a let binding.
    fn check_let_binding(
        &mut self,
        env: &mut TypeEnv,
        binding: &crate::ast::LetBinding,
    ) -> CompileResult<(String, Scheme)> {
        // Infer the type of the value
        let (value_type, subst) = self.infer_expr(&binding.value, env)?;

        // Apply substitution and generalize
        let generalized = value_type.apply(&subst);
        let scheme = self.generalize(env, &generalized);

        // Get the name from the pattern
        let name = match &binding.pattern.kind {
            crate::ast::PatternKind::Var(ident) => ident.name.clone(),
            _ => {
                // For complex patterns, use a generated name
                format!("_pattern_{}", self.var_counter)
            }
        };

        Ok((name, scheme))
    }

    /// Check a function definition.
    fn check_function(
        &mut self,
        env: &mut TypeEnv,
        func: &crate::ast::FunctionDef,
    ) -> CompileResult<(String, Scheme)> {
        let name = func.name.name.clone();

        // Create fresh type variables for parameters
        let mut param_types = Vec::new();
        let mut local_env = env.clone();

        for param in &func.params {
            let param_type = self.fresh_var();
            self.bind_pattern(&mut local_env, param, &param_type)?;
            param_types.push(param_type);
        }

        // For recursive functions, add a preliminary type to the environment
        let result_var = self.fresh_var();
        let mut func_type = result_var.clone();
        for param_type in param_types.iter().rev() {
            func_type = Type::function(param_type.clone(), func_type);
        }
        local_env.insert(name.clone(), Scheme::mono(func_type.clone()));

        // Infer the body type
        let (body_type, mut subst) = self.infer_expr(&func.body, &mut local_env)?;

        // Unify body type with result variable
        subst = self.unify(&body_type, &result_var.apply(&subst), func.body.span)?
            .compose(&subst);

        // Build final function type
        let final_type = func_type.apply(&subst);
        let scheme = self.generalize(env, &final_type);

        Ok((name, scheme))
    }

    /// Generalize a type into a scheme.
    fn generalize(&self, env: &TypeEnv, ty: &Type) -> Scheme {
        let env_vars = env.free_vars();
        let ty_vars = ty.free_vars();
        let gen_vars: Vec<TypeVar> = ty_vars.difference(&env_vars).cloned().collect();
        Scheme::new(gen_vars, ty.clone())
    }

    /// Bind a pattern to a type in the environment.
    fn bind_pattern(
        &mut self,
        env: &mut TypeEnv,
        pattern: &Pattern,
        ty: &Type,
    ) -> CompileResult<()> {
        match &pattern.kind {
            crate::ast::PatternKind::Var(ident) => {
                env.insert(ident.name.clone(), Scheme::mono(ty.clone()));
                Ok(())
            }
            crate::ast::PatternKind::Wildcard => Ok(()),
            crate::ast::PatternKind::Tuple(patterns) => {
                let elem_types: Vec<Type> = patterns.iter().map(|_| self.fresh_var()).collect();
                let tuple_ty = Type::Tuple(elem_types.clone());

                // Unify
                self.unify(ty, &tuple_ty, pattern.span)?;

                for (p, t) in patterns.iter().zip(elem_types.iter()) {
                    self.bind_pattern(env, p, t)?;
                }
                Ok(())
            }
            crate::ast::PatternKind::List(patterns) => {
                let elem_ty = self.fresh_var();
                let list_ty = Type::List(Box::new(elem_ty.clone()));

                self.unify(ty, &list_ty, pattern.span)?;

                for p in patterns {
                    self.bind_pattern(env, p, &elem_ty)?;
                }
                Ok(())
            }
            crate::ast::PatternKind::Cons { head, tail } => {
                let elem_ty = self.fresh_var();
                let list_ty = Type::List(Box::new(elem_ty.clone()));

                self.unify(ty, &list_ty, pattern.span)?;

                self.bind_pattern(env, head, &elem_ty)?;
                self.bind_pattern(env, tail, &list_ty)?;
                Ok(())
            }
            crate::ast::PatternKind::Literal(_) => Ok(()),
            crate::ast::PatternKind::Constructor { name, args } => {
                // Look up constructor type
                if let Some(scheme) = env.get(&name.name) {
                    let constructor_ty = self.instantiate(scheme);

                    // Extract argument types from constructor
                    let mut current = constructor_ty;
                    let mut arg_types = Vec::new();

                    for _ in 0..args.len() {
                        if let Type::Function(param, ret) = current {
                            arg_types.push(*param);
                            current = *ret;
                        }
                    }

                    // Unify result with expected type
                    self.unify(ty, &current, pattern.span)?;

                    // Bind arguments
                    for (p, t) in args.iter().zip(arg_types.iter()) {
                        self.bind_pattern(env, p, t)?;
                    }
                }
                Ok(())
            }
            crate::ast::PatternKind::Record { fields, .. } => {
                let field_types: Vec<(String, Type)> = fields
                    .iter()
                    .map(|(name, _)| (name.name.clone(), self.fresh_var()))
                    .collect();
                let record_ty = Type::Record(field_types.clone());

                self.unify(ty, &record_ty, pattern.span)?;

                for ((_, p), (_, t)) in fields.iter().zip(field_types.iter()) {
                    self.bind_pattern(env, p, t)?;
                }
                Ok(())
            }
            crate::ast::PatternKind::Or(patterns) => {
                // All branches must bind the same variables with the same types
                for p in patterns {
                    self.bind_pattern(env, p, ty)?;
                }
                Ok(())
            }
            crate::ast::PatternKind::Annotated { pattern, ty: type_expr } => {
                let annotated_ty = self.type_expr_to_type(type_expr, &[], &[])?;
                self.unify(ty, &annotated_ty, pattern.span)?;
                self.bind_pattern(env, pattern, &annotated_ty)
            }
        }
    }
}

impl Default for TypeChecker {
    fn default() -> Self {
        Self::new()
    }
}
