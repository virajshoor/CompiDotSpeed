//! CompiDotSpeed - A unique, easy-to-learn functional programming language.
//!
//! # Overview
//!
//! CompiDotSpeed is designed around three principles:
//! - **Readable like prose** - Code should read naturally
//! - **Powerful like math** - Functional constructs that compose elegantly
//! - **Helpful like a mentor** - Clear errors that teach, not punish
//!
//! # Example
//!
//! ```compi
//! -- Hello World
//! say "Hello, World!"
//!
//! -- FizzBuzz
//! fun fizzbuzz n =
//!   if n % 15 == 0 then "FizzBuzz"
//!   else if n % 3 == 0 then "Fizz"
//!   else if n % 5 == 0 then "Buzz"
//!   else to_string n
//!
//! [1..=100] |> map fizzbuzz |> each say
//! ```

pub mod error;
pub mod ast;
pub mod lexer;
pub mod parser;
pub mod types;
pub mod ir;
pub mod optimizer;
pub mod codegen;
pub mod stdlib;

// Re-export commonly used items
pub use error::{CompileError, CompileResult, Span, Diagnostics};
pub use ast::{Program, Expr, Pattern, Item};
pub use lexer::{Lexer, Token, SpannedToken};
pub use parser::{Parser, parse, parse_expr};
pub use types::{Type, TypeChecker, TypeEnv, Scheme, type_check};
pub use codegen::{Value, Interpreter};
pub use optimizer::OptLevel;

use std::path::Path;
use std::fs;

/// The compiler entry point.
pub struct Compiler {
    /// Optimization level
    pub opt_level: OptLevel,
    /// Whether to dump IR
    pub dump_ir: bool,
    /// Whether to dump AST
    pub dump_ast: bool,
}

impl Default for Compiler {
    fn default() -> Self {
        Self::new()
    }
}

impl Compiler {
    /// Create a new compiler with default settings.
    pub fn new() -> Self {
        Self {
            opt_level: OptLevel::Standard,
            dump_ir: false,
            dump_ast: false,
        }
    }

    /// Compile and run a source file.
    pub fn run_file(&self, path: &Path) -> Result<Value, String> {
        let source = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read file: {}", e))?;

        let filename = path.to_string_lossy();
        self.run(&source, &filename)
    }

    /// Compile and run source code.
    pub fn run(&self, source: &str, filename: &str) -> Result<Value, String> {
        // Parse
        let (program, diagnostics) = parse(source);

        if diagnostics.has_errors() {
            return Err(diagnostics.render_all(filename, source));
        }

        if self.dump_ast {
            eprintln!("=== AST ===");
            eprintln!("{:#?}", program);
            eprintln!();
        }

        // Type check
        let (typed, diagnostics) = type_check(&program);

        if diagnostics.has_errors() {
            return Err(diagnostics.render_all(filename, source));
        }

        // Print warnings
        if diagnostics.warning_count() > 0 {
            eprintln!("{}", diagnostics.render_all(filename, source));
        }

        // Evaluate using the simple AST-based evaluator
        let mut env = codegen::eval::Env::new();

        // Execute each item
        let mut result = Value::Unit;
        for item in &program.items {
            match item {
                Item::Let(binding) => {
                    let val = codegen::eval::eval_expr(&binding.value, &mut env)?;
                    if let ast::PatternKind::Var(ident) = &binding.pattern.kind {
                        env.define(ident.name.clone(), val);
                    }
                }
                Item::Function(func) => {
                    // Store function definition (simplified - just store as closure)
                    env.define(func.name.name.clone(), Value::Closure {
                        func: func.name.name.clone(),
                        captures: vec![],
                    });
                }
                Item::Expr(expr) => {
                    result = codegen::eval::eval_expr(expr, &mut env)?;
                }
                _ => {}
            }
        }

        Ok(result)
    }

    /// Parse and type-check source code without running it.
    pub fn check(&self, source: &str, filename: &str) -> Result<types::TypedProgram, String> {
        // Parse
        let (program, diagnostics) = parse(source);

        if diagnostics.has_errors() {
            return Err(diagnostics.render_all(filename, source));
        }

        // Type check
        let (typed, diagnostics) = type_check(&program);

        if diagnostics.has_errors() {
            return Err(diagnostics.render_all(filename, source));
        }

        Ok(typed)
    }

    /// Format source code.
    pub fn format(&self, source: &str) -> Result<String, String> {
        // Parse
        let (program, diagnostics) = parse(source);

        if diagnostics.has_errors() {
            return Err("Cannot format code with syntax errors".to_string());
        }

        // For now, just return the original
        // A real formatter would pretty-print the AST
        Ok(source.to_string())
    }
}

/// Parse source code into an AST.
pub fn compile_str(source: &str) -> Result<Program, String> {
    let (program, diagnostics) = parse(source);

    if diagnostics.has_errors() {
        Err(diagnostics.render_all("<input>", source))
    } else {
        Ok(program)
    }
}

/// Run source code and return the result.
pub fn eval(source: &str) -> Result<Value, String> {
    Compiler::new().run(source, "<eval>")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_expression() {
        let result = eval("1 + 2").unwrap();
        assert_eq!(result.as_int(), Some(3));
    }

    #[test]
    fn test_let_binding() {
        let result = eval("let x = 42 in x").unwrap();
        assert_eq!(result.as_int(), Some(42));
    }

    #[test]
    fn test_if_expression() {
        let result = eval("if true then 1 else 2").unwrap();
        assert_eq!(result.as_int(), Some(1));
    }

    #[test]
    fn test_list() {
        let result = eval("[1, 2, 3]").unwrap();
        assert!(matches!(result, Value::List(_)));
    }

    #[test]
    fn test_string_concat() {
        let result = eval(r#""Hello, " ++ "World!""#).unwrap();
        assert_eq!(result.as_string(), Some("Hello, World!"));
    }
}
