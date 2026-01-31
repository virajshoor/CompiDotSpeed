# CompiDotSpeed

## Overview
CompiDotSpeed is a compiler for a custom functional programming language written in Rust, targeting native machine code. This project aims to create a fun, educational compiler that explores functional programming paradigms while producing efficient executables.

## Language Design
The compiler will support a functional programming language with:
- First-class functions and closures
- Immutable data structures by default
- Pattern matching
- Algebraic data types
- Expression-based syntax (everything returns a value)

## Target Output
Native executables via LLVM backend, supporting x86-64 and ARM architectures.

## Core Features

### Type System
- Strong static typing with Hindley-Milner type inference
- Parametric polymorphism (generics)
- Algebraic data types (sum and product types)
- Type checking and inference during compilation

### Error Reporting
- Precise source location tracking (line, column)
- Colored diagnostic messages
- Helpful suggestions for common mistakes
- Context-aware error messages with code snippets

### Optimizations
- Constant folding and propagation
- Dead code elimination
- Tail call optimization (critical for functional languages)
- Inline expansion for small functions
- Pattern match compilation optimization

### Standard Library
- Core data structures (List, Map, Set, Option, Result)
- String manipulation
- I/O operations
- Mathematical functions
- Functional utilities (map, filter, fold, compose)

## Architecture

### Pipeline Stages
1. **Lexer** - Tokenize source code
2. **Parser** - Build abstract syntax tree (AST)
3. **Type Checker** - Infer and verify types
4. **Desugaring** - Transform high-level constructs
5. **Optimization** - IR-level transformations
6. **Code Generation** - LLVM IR emission
7. **Linking** - Produce final executable

### Technology Stack
- **Language**: Rust
- **Parser**: Likely hand-written recursive descent or using `nom`/`chumsky`
- **Backend**: LLVM via `inkwell` crate
- **Testing**: Cargo test framework with snapshot testing

## Project Structure
```
src/
├── lexer/          # Tokenization
├── parser/         # AST construction
├── ast/            # AST definitions
├── types/          # Type system and inference
├── ir/             # Intermediate representation
├── codegen/        # LLVM code generation
├── optimizer/      # Optimization passes
├── error/          # Error reporting infrastructure
└── stdlib/         # Standard library definitions

examples/           # Example programs in the language
tests/              # Integration tests
docs/               # Documentation
```

## Development Milestones

### Phase 1: Foundation
- [x] Lexer for basic tokens
- [ ] Parser for simple expressions
- [ ] Basic type checking
- [ ] Simple LLVM code generation for arithmetic

### Phase 2: Core Language
- [ ] Functions and closures
- [ ] Let bindings and pattern matching
- [ ] Algebraic data types
- [ ] Type inference engine

### Phase 3: Advanced Features
- [ ] Standard library implementation
- [ ] Error recovery in parser
- [ ] Beautiful error messages
- [ ] Basic optimizations

### Phase 4: Polish
- [ ] Advanced optimizations
- [ ] Complete standard library
- [ ] Documentation and examples
- [ ] Performance benchmarking

## Example Program
```
// Factorial using pattern matching and recursion
let factorial = fn n =>
  match n with
  | 0 -> 1
  | n -> n * factorial (n - 1)

// Map function
let map = fn f -> fn list =>
  match list with
  | [] -> []
  | x :: xs -> f x :: map f xs

// Main entry point
let main =
  let numbers = [1, 2, 3, 4, 5]
  let squares = map (fn x -> x * x) numbers
  print squares
```

## Goals
- Learn compiler construction techniques
- Explore type inference algorithms
- Practice systems programming in Rust
- Create something fun and usable
- Experiment with functional language design

## Resources
- "Crafting Interpreters" by Robert Nystrom
- "Types and Programming Languages" by Benjamin Pierce
- "Engineering a Compiler" by Cooper & Torczon
- LLVM documentation
- Rust compiler source code for inspiration
