//! CompiDotSpeed CLI - The friendly functional language compiler.
//!
//! Usage:
//!   compi run <file.compi>     Run a Compi program
//!   compi check <file.compi>   Type-check without running
//!   compi repl                 Start the interactive REPL
//!   compi fmt <file.compi>     Format source code
//!   compi help                 Show help

use clap::{Parser, Subcommand};
use colored::*;
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

use compidotspeed::{
    Compiler, Value, OptLevel,
    lexer::Lexer,
    parser,
    types::type_check,
    codegen::eval::{Env, eval_expr},
};

#[derive(Parser)]
#[command(name = "compi")]
#[command(author = "CompiDotSpeed Team")]
#[command(version = "0.1.0")]
#[command(about = "CompiDotSpeed - A unique, easy-to-learn functional programming language", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Source file to run (shortcut for 'run')
    #[arg(value_name = "FILE")]
    file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a Compi program
    Run {
        /// The source file to run
        file: PathBuf,

        /// Optimization level (0-3)
        #[arg(short = 'O', default_value = "2")]
        opt: u8,
    },

    /// Type-check a file without running
    Check {
        /// The source file to check
        file: PathBuf,
    },

    /// Start the interactive REPL
    Repl,

    /// Format source code
    Fmt {
        /// The source file to format
        file: PathBuf,

        /// Write to file instead of stdout
        #[arg(short, long)]
        write: bool,
    },

    /// Show tokens from lexing
    Lex {
        /// The source file to lex
        file: PathBuf,
    },

    /// Show the AST from parsing
    Parse {
        /// The source file to parse
        file: PathBuf,
    },

    /// Show language documentation
    Docs,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        Some(Commands::Run { file, opt }) => run_file(&file, opt),
        Some(Commands::Check { file }) => check_file(&file),
        Some(Commands::Repl) => run_repl(),
        Some(Commands::Fmt { file, write }) => format_file(&file, write),
        Some(Commands::Lex { file }) => lex_file(&file),
        Some(Commands::Parse { file }) => parse_file(&file),
        Some(Commands::Docs) => show_docs(),
        None => {
            if let Some(file) = cli.file {
                run_file(&file, 2)
            } else {
                run_repl()
            }
        }
    };

    if let Err(e) = result {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}

fn run_file(path: &PathBuf, opt_level: u8) -> Result<(), String> {
    let compiler = Compiler {
        opt_level: match opt_level {
            0 => OptLevel::None,
            1 => OptLevel::Basic,
            2 => OptLevel::Standard,
            _ => OptLevel::Aggressive,
        },
        dump_ir: false,
        dump_ast: false,
    };

    match compiler.run_file(path) {
        Ok(Value::Unit) => Ok(()),
        Ok(val) => {
            println!("{}", val.display());
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn check_file(path: &PathBuf) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let filename = path.to_string_lossy();

    let compiler = Compiler::new();
    match compiler.check(&source, &filename) {
        Ok(typed) => {
            println!("{} All checks passed!", "Success:".green().bold());
            println!();
            println!("Definitions:");
            for (name, scheme) in &typed.definitions {
                println!("  {} : {}", name.cyan(), scheme);
            }
            if !typed.constructors.is_empty() {
                println!();
                println!("Constructors:");
                for (name, scheme) in &typed.constructors {
                    println!("  {} : {}", name.yellow(), scheme);
                }
            }
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn run_repl() -> Result<(), String> {
    println!("{}", "CompiDotSpeed REPL v0.1.0".bold());
    println!("Type {} for help, {} to quit", ":help".cyan(), ":quit".cyan());
    println!();

    let mut env = Env::new();
    let mut line_number = 1;

    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("{} ", format!("compi:{:03}>", line_number).blue());
        stdout.flush().ok();

        let mut input = String::new();
        if stdin.lock().read_line(&mut input).is_err() {
            break;
        }

        let input = input.trim();

        // Handle REPL commands
        if input.starts_with(':') {
            match input {
                ":quit" | ":q" | ":exit" => {
                    println!("Goodbye!");
                    break;
                }
                ":help" | ":h" | ":?" => {
                    print_repl_help();
                    continue;
                }
                ":clear" => {
                    env = Env::new();
                    println!("Environment cleared.");
                    continue;
                }
                ":env" => {
                    println!("(environment display not implemented)");
                    continue;
                }
                _ => {
                    println!("{} Unknown command: {}", "Error:".red(), input);
                    continue;
                }
            }
        }

        if input.is_empty() {
            continue;
        }

        // Handle multi-line input
        let mut full_input = input.to_string();
        while full_input.ends_with('\\') {
            full_input.pop(); // Remove backslash
            print!("{} ", "     ...".blue());
            stdout.flush().ok();

            let mut continuation = String::new();
            if stdin.lock().read_line(&mut continuation).is_err() {
                break;
            }
            full_input.push_str(continuation.trim());
        }

        // Parse and evaluate
        let (program, diagnostics) = parser::parse(&full_input);

        if diagnostics.has_errors() {
            eprintln!("{}", diagnostics.render_all("<repl>", &full_input));
            continue;
        }

        // Execute
        for item in &program.items {
            match item {
                compidotspeed::ast::Item::Let(binding) => {
                    match eval_expr(&binding.value, &mut env) {
                        Ok(val) => {
                            if let compidotspeed::ast::PatternKind::Var(ident) = &binding.pattern.kind {
                                println!("{} {} = {}", "let".purple(), ident.name.cyan(), val.display());
                                env.define(ident.name.clone(), val);
                            }
                        }
                        Err(e) => eprintln!("{} {}", "Error:".red(), e),
                    }
                }
                compidotspeed::ast::Item::Function(func) => {
                    println!("{} {} defined", "fun".purple(), func.name.name.cyan());
                    env.define(func.name.name.clone(), Value::Closure {
                        func: func.name.name.clone(),
                        captures: vec![],
                    });
                }
                compidotspeed::ast::Item::Expr(expr) => {
                    match eval_expr(expr, &mut env) {
                        Ok(Value::Unit) => {}
                        Ok(val) => println!("{}", val.display().green()),
                        Err(e) => eprintln!("{} {}", "Error:".red(), e),
                    }
                }
                _ => {}
            }
        }

        line_number += 1;
    }

    Ok(())
}

fn print_repl_help() {
    println!("{}", "CompiDotSpeed REPL Commands".bold().underline());
    println!();
    println!("  {}    Exit the REPL", ":quit, :q".cyan());
    println!("  {}         Show this help", ":help, :h".cyan());
    println!("  {}        Clear the environment", ":clear".cyan());
    println!("  {}          Show defined names", ":env".cyan());
    println!();
    println!("{}", "Quick Examples".bold().underline());
    println!();
    println!("  {}                     Integer arithmetic", "1 + 2 * 3".yellow());
    println!("  {}               Binding a variable", "let x = 42".yellow());
    println!("  {}            Defining a function", "let double = x -> x * 2".yellow());
    println!("  {}     Conditionals", "if x > 0 then \"positive\" else \"non-positive\"".yellow());
    println!("  {}   Lists", "[1, 2, 3] |> map (x -> x * x) |> sum".yellow());
    println!("  {}              Output", "say \"Hello, World!\"".yellow());
    println!();
    println!("Use {} at end of line for multi-line input", "\\".cyan());
}

fn format_file(path: &PathBuf, write: bool) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let compiler = Compiler::new();
    let formatted = compiler.format(&source)?;

    if write {
        std::fs::write(path, &formatted)
            .map_err(|e| format!("Failed to write file: {}", e))?;
        println!("Formatted {}", path.display());
    } else {
        print!("{}", formatted);
    }

    Ok(())
}

fn lex_file(path: &PathBuf) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let lexer = Lexer::new(&source);
    let (tokens, errors) = lexer.tokenize();

    for error in &errors {
        eprintln!("{}", error.render(&path.to_string_lossy(), &source));
    }

    println!("{}", "Tokens:".bold().underline());
    for tok in &tokens {
        let (line, col) = tok.span.line_col(&source);
        println!(
            "  {:4}:{:3}  {:15}  {}",
            line,
            col,
            format!("{:?}", tok.token).cyan(),
            tok.span.extract(&source).yellow()
        );
    }

    Ok(())
}

fn parse_file(path: &PathBuf) -> Result<(), String> {
    let source = std::fs::read_to_string(path)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    let (program, diagnostics) = parser::parse(&source);

    if diagnostics.has_errors() {
        return Err(diagnostics.render_all(&path.to_string_lossy(), &source));
    }

    println!("{}", "AST:".bold().underline());
    println!("{:#?}", program);

    Ok(())
}

fn show_docs() -> Result<(), String> {
    println!("{}", "CompiDotSpeed Language Reference".bold().underline());
    println!();
    println!("{}", "Basics".bold());
    println!("  say \"Hello!\"             -- Print to stdout");
    println!("  let x = 42               -- Bind a value");
    println!("  let double = x -> x * 2  -- Lambda function");
    println!("  fun fac n = ...          -- Named function (recursive)");
    println!();
    println!("{}", "Types".bold());
    println!("  Int, Float, Bool, Char, String  -- Primitives");
    println!("  [Int]                           -- List");
    println!("  (Int, String)                   -- Tuple");
    println!("  {{ name: String, age: Int }}      -- Record");
    println!("  Option[a], Result[a, e]         -- Sum types");
    println!();
    println!("{}", "Operators".bold());
    println!("  + - * / %   -- Arithmetic");
    println!("  == != < >   -- Comparison (also: is, isnt)");
    println!("  and or not  -- Logical (also: && || !)");
    println!("  ++          -- Concatenation");
    println!("  ::          -- List cons");
    println!("  |>          -- Pipeline");
    println!("  ..          -- Range");
    println!();
    println!("{}", "Control Flow".bold());
    println!("  if cond then a else b    -- Conditional");
    println!("  match x                  -- Pattern matching");
    println!("    | 0 -> \"zero\"");
    println!("    | n -> \"other\"");
    println!();
    println!("For full documentation, see: https://github.com/compidotspeed/docs");

    Ok(())
}
