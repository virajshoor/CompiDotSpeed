//! Code generation for CompiDotSpeed.
//!
//! This module generates executable code from the IR.
//! Currently implements a simple interpreter; LLVM backend is planned.

use crate::ir::*;
use crate::types::Type;
use std::collections::HashMap;
use std::io::{self, Write};

/// A runtime value.
#[derive(Debug, Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    String(String),
    Unit,
    List(Vec<Value>),
    Tuple(Vec<Value>),
    Record(HashMap<String, Value>),
    Closure {
        func: String,
        captures: Vec<Value>,
    },
    Variant {
        tag: usize,
        name: String,
        value: Option<Box<Value>>,
    },
    Null,
}

impl Value {
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Value::Int(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_float(&self) -> Option<f64> {
        match self {
            Value::Float(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_string(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&Vec<Value>> {
        match self {
            Value::List(l) => Some(l),
            _ => None,
        }
    }

    /// Convert to a displayable string.
    pub fn display(&self) -> String {
        match self {
            Value::Int(n) => n.to_string(),
            Value::Float(f) => f.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Char(c) => format!("'{}'", c),
            Value::String(s) => s.clone(),
            Value::Unit => "()".to_string(),
            Value::List(items) => {
                let inner: Vec<_> = items.iter().map(|v| v.display()).collect();
                format!("[{}]", inner.join(", "))
            }
            Value::Tuple(items) => {
                let inner: Vec<_> = items.iter().map(|v| v.display()).collect();
                format!("({})", inner.join(", "))
            }
            Value::Record(fields) => {
                let inner: Vec<_> = fields
                    .iter()
                    .map(|(k, v)| format!("{}: {}", k, v.display()))
                    .collect();
                format!("{{ {} }}", inner.join(", "))
            }
            Value::Closure { func, .. } => format!("<closure {}>", func),
            Value::Variant { name, value, .. } => {
                if let Some(v) = value {
                    format!("{} {}", name, v.display())
                } else {
                    name.clone()
                }
            }
            Value::Null => "null".to_string(),
        }
    }
}

/// The interpreter executes IR directly.
pub struct Interpreter {
    module: Module,
    globals: HashMap<String, Value>,
    call_stack: Vec<CallFrame>,
}

struct CallFrame {
    func_name: String,
    values: HashMap<ValueId, Value>,
    params: Vec<Value>,
}

impl Interpreter {
    pub fn new(module: Module) -> Self {
        Self {
            module,
            globals: HashMap::new(),
            call_stack: Vec::new(),
        }
    }

    /// Run the main function.
    pub fn run(&mut self) -> Result<Value, String> {
        // Initialize globals
        for (name, global) in &self.module.globals {
            let value = if let Some(init) = &global.initializer {
                self.const_to_value(init)
            } else {
                Value::Null
            };
            self.globals.insert(name.clone(), value);
        }

        // Find and call main
        if let Some(main_func) = self.find_function("main") {
            self.call(&main_func.name.clone(), vec![])
        } else {
            Err("No main function found".to_string())
        }
    }

    /// Execute a function call.
    pub fn call(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        // Check for built-in functions
        match name {
            "say" => {
                if let Some(val) = args.first() {
                    println!("{}", val.display());
                }
                return Ok(Value::Unit);
            }
            "ask" => {
                if let Some(Value::String(prompt)) = args.first() {
                    print!("{}", prompt);
                    io::stdout().flush().ok();
                }
                let mut input = String::new();
                io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;
                return Ok(Value::String(input.trim().to_string()));
            }
            "length" => {
                if let Some(Value::List(l)) = args.first() {
                    return Ok(Value::Int(l.len() as i64));
                }
                if let Some(Value::String(s)) = args.first() {
                    return Ok(Value::Int(s.len() as i64));
                }
                return Err("length: expected list or string".to_string());
            }
            "head" => {
                if let Some(Value::List(l)) = args.first() {
                    return Ok(l.first().cloned().map(|v| {
                        Value::Variant {
                            tag: 0,
                            name: "Some".to_string(),
                            value: Some(Box::new(v)),
                        }
                    }).unwrap_or(Value::Variant {
                        tag: 1,
                        name: "None".to_string(),
                        value: None,
                    }));
                }
                return Err("head: expected list".to_string());
            }
            "tail" => {
                if let Some(Value::List(l)) = args.first() {
                    return Ok(Value::List(l.iter().skip(1).cloned().collect()));
                }
                return Err("tail: expected list".to_string());
            }
            "sum" => {
                if let Some(Value::List(l)) = args.first() {
                    let total: i64 = l.iter()
                        .filter_map(|v| v.as_int())
                        .sum();
                    return Ok(Value::Int(total));
                }
                return Err("sum: expected list of integers".to_string());
            }
            "to_string" => {
                if let Some(val) = args.first() {
                    return Ok(Value::String(val.display()));
                }
                return Ok(Value::String(String::new()));
            }
            "sqrt" => {
                if let Some(Value::Float(f)) = args.first() {
                    return Ok(Value::Float(f.sqrt()));
                }
                if let Some(Value::Int(n)) = args.first() {
                    return Ok(Value::Float((*n as f64).sqrt()));
                }
                return Err("sqrt: expected number".to_string());
            }
            _ => {}
        }

        let func = self.find_function(name)
            .ok_or_else(|| format!("Function not found: {}", name))?
            .clone();

        if func.is_external {
            return Err(format!("Cannot call external function: {}", name));
        }

        // Set up call frame
        self.call_stack.push(CallFrame {
            func_name: name.to_string(),
            values: HashMap::new(),
            params: args,
        });

        // Execute blocks starting from entry
        let result = self.execute_function(&func)?;

        self.call_stack.pop();
        Ok(result)
    }

    fn execute_function(&mut self, func: &Function) -> Result<Value, String> {
        let mut current_block = func.entry_block;

        loop {
            let block = func.get_block(current_block)
                .ok_or_else(|| format!("Block not found: {}", current_block))?
                .clone();

            // Execute instructions
            for instr in &block.instructions {
                let value = self.execute_instruction(&instr.kind)?;
                self.set_value(instr.result, value);
            }

            // Execute terminator
            match block.terminator.as_ref().ok_or("Block has no terminator")? {
                Terminator::Return(val) => {
                    return Ok(val.map(|v| self.get_value(v)).unwrap_or(Value::Unit));
                }
                Terminator::Jump(target) => {
                    current_block = *target;
                }
                Terminator::Branch { condition, then_block, else_block } => {
                    let cond = self.get_value(*condition);
                    current_block = if cond.as_bool().unwrap_or(false) {
                        *then_block
                    } else {
                        *else_block
                    };
                }
                Terminator::Switch { value, cases, default } => {
                    let val = self.get_value(*value).as_int().unwrap_or(0);
                    current_block = cases
                        .iter()
                        .find(|(n, _)| *n == val)
                        .map(|(_, b)| *b)
                        .unwrap_or(*default);
                }
                Terminator::Unreachable => {
                    return Err("Reached unreachable code".to_string());
                }
            }
        }
    }

    fn execute_instruction(&mut self, kind: &InstructionKind) -> Result<Value, String> {
        match kind {
            InstructionKind::Const(c) => Ok(self.const_to_value(c)),

            InstructionKind::Param(idx) => {
                let frame = self.call_stack.last().ok_or("No call frame")?;
                frame.params.get(*idx).cloned().ok_or_else(|| format!("Parameter {} not found", idx))
            }

            InstructionKind::LoadGlobal(name) => {
                self.globals.get(name).cloned().ok_or_else(|| format!("Global not found: {}", name))
            }

            InstructionKind::BinaryOp { op, left, right } => {
                let l = self.get_value(*left);
                let r = self.get_value(*right);
                self.execute_binary(*op, l, r)
            }

            InstructionKind::UnaryOp { op, operand } => {
                let val = self.get_value(*operand);
                self.execute_unary(*op, val)
            }

            InstructionKind::Call { func, args } => {
                let arg_values: Vec<_> = args.iter().map(|a| self.get_value(*a)).collect();
                self.call(func, arg_values)
            }

            InstructionKind::CallIndirect { func, args } => {
                let func_val = self.get_value(*func);
                if let Value::Closure { func: func_name, captures } = func_val {
                    let mut all_args = captures;
                    all_args.extend(args.iter().map(|a| self.get_value(*a)));
                    self.call(&func_name, all_args)
                } else {
                    Err("Cannot call non-closure".to_string())
                }
            }

            InstructionKind::MakeClosure { func, captures } => {
                let cap_vals: Vec<_> = captures.iter().map(|c| self.get_value(*c)).collect();
                Ok(Value::Closure {
                    func: func.clone(),
                    captures: cap_vals,
                })
            }

            InstructionKind::MakeTuple(elems) => {
                let vals: Vec<_> = elems.iter().map(|e| self.get_value(*e)).collect();
                Ok(Value::Tuple(vals))
            }

            InstructionKind::TupleGet { tuple, index } => {
                let t = self.get_value(*tuple);
                if let Value::Tuple(elems) = t {
                    elems.get(*index).cloned().ok_or_else(|| "Tuple index out of bounds".to_string())
                } else {
                    Err("Expected tuple".to_string())
                }
            }

            InstructionKind::MakeList(elems) => {
                let vals: Vec<_> = elems.iter().map(|e| self.get_value(*e)).collect();
                Ok(Value::List(vals))
            }

            InstructionKind::ListCons { head, tail } => {
                let h = self.get_value(*head);
                let t = self.get_value(*tail);
                if let Value::List(mut l) = t {
                    l.insert(0, h);
                    Ok(Value::List(l))
                } else {
                    Err("Expected list".to_string())
                }
            }

            InstructionKind::ListHead(list) => {
                if let Value::List(l) = self.get_value(*list) {
                    l.first().cloned().ok_or_else(|| "Empty list".to_string())
                } else {
                    Err("Expected list".to_string())
                }
            }

            InstructionKind::ListTail(list) => {
                if let Value::List(l) = self.get_value(*list) {
                    Ok(Value::List(l.into_iter().skip(1).collect()))
                } else {
                    Err("Expected list".to_string())
                }
            }

            InstructionKind::ListIsEmpty(list) => {
                if let Value::List(l) = self.get_value(*list) {
                    Ok(Value::Bool(l.is_empty()))
                } else {
                    Err("Expected list".to_string())
                }
            }

            InstructionKind::MakeRecord(fields) => {
                let record: HashMap<_, _> = fields
                    .iter()
                    .map(|(name, val)| (name.clone(), self.get_value(*val)))
                    .collect();
                Ok(Value::Record(record))
            }

            InstructionKind::RecordGet { record, field } => {
                if let Value::Record(r) = self.get_value(*record) {
                    r.get(field).cloned().ok_or_else(|| format!("Field not found: {}", field))
                } else {
                    Err("Expected record".to_string())
                }
            }

            InstructionKind::MakeVariant { tag, name, value } => {
                let val = value.map(|v| Box::new(self.get_value(v)));
                Ok(Value::Variant {
                    tag: *tag,
                    name: name.clone(),
                    value: val,
                })
            }

            InstructionKind::VariantTag(v) => {
                if let Value::Variant { tag, .. } = self.get_value(*v) {
                    Ok(Value::Int(tag as i64))
                } else {
                    Err("Expected variant".to_string())
                }
            }

            InstructionKind::VariantValue(v) => {
                if let Value::Variant { value, .. } = self.get_value(*v) {
                    value.map(|v| *v).ok_or_else(|| "Variant has no value".to_string())
                } else {
                    Err("Expected variant".to_string())
                }
            }

            InstructionKind::Print(val) => {
                let v = self.get_value(*val);
                println!("{}", v.display());
                Ok(Value::Unit)
            }

            InstructionKind::ReadLine => {
                let mut input = String::new();
                io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;
                Ok(Value::String(input.trim().to_string()))
            }

            InstructionKind::IntToString(val) => {
                let v = self.get_value(*val);
                Ok(Value::String(v.display()))
            }

            InstructionKind::FloatToString(val) => {
                let v = self.get_value(*val);
                Ok(Value::String(v.display()))
            }

            InstructionKind::StringConcat { left, right } => {
                let l = self.get_value(*left);
                let r = self.get_value(*right);
                match (l, r) {
                    (Value::String(a), Value::String(b)) => Ok(Value::String(a + &b)),
                    _ => Err("Expected strings".to_string()),
                }
            }

            InstructionKind::StringLen(val) => {
                if let Value::String(s) = self.get_value(*val) {
                    Ok(Value::Int(s.len() as i64))
                } else {
                    Err("Expected string".to_string())
                }
            }

            _ => Ok(Value::Unit),
        }
    }

    fn execute_binary(&self, op: BinaryOp, left: Value, right: Value) -> Result<Value, String> {
        match (op, &left, &right) {
            // Integer arithmetic
            (BinaryOp::Add, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (BinaryOp::Sub, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
            (BinaryOp::Mul, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (BinaryOp::Div, Value::Int(a), Value::Int(b)) if *b != 0 => Ok(Value::Int(a / b)),
            (BinaryOp::Mod, Value::Int(a), Value::Int(b)) if *b != 0 => Ok(Value::Int(a % b)),

            // Float arithmetic
            (BinaryOp::Add, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (BinaryOp::Sub, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (BinaryOp::Mul, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (BinaryOp::Div, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a / b)),

            // Comparisons
            (BinaryOp::Eq, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a == b)),
            (BinaryOp::Ne, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a != b)),
            (BinaryOp::Lt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
            (BinaryOp::Le, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
            (BinaryOp::Gt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
            (BinaryOp::Ge, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),

            (BinaryOp::Eq, Value::String(a), Value::String(b)) => Ok(Value::Bool(a == b)),
            (BinaryOp::Ne, Value::String(a), Value::String(b)) => Ok(Value::Bool(a != b)),

            (BinaryOp::Eq, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
            (BinaryOp::Ne, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a != b)),

            // Boolean
            (BinaryOp::And, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(*a && *b)),
            (BinaryOp::Or, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(*a || *b)),

            // String concatenation
            (BinaryOp::Add, Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),

            _ => Err(format!("Invalid binary operation: {:?} {:?} {:?}", left, op, right)),
        }
    }

    fn execute_unary(&self, op: UnaryOp, val: Value) -> Result<Value, String> {
        match (op, &val) {
            (UnaryOp::Neg, Value::Int(n)) => Ok(Value::Int(-n)),
            (UnaryOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
            (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
            (UnaryOp::BitNot, Value::Int(n)) => Ok(Value::Int(!n)),
            _ => Err(format!("Invalid unary operation: {:?} {:?}", op, val)),
        }
    }

    fn const_to_value(&self, c: &Constant) -> Value {
        match c {
            Constant::Int(n) => Value::Int(*n),
            Constant::Float(f) => Value::Float(*f),
            Constant::Bool(b) => Value::Bool(*b),
            Constant::Char(c) => Value::Char(*c),
            Constant::String(s) => Value::String(s.clone()),
            Constant::Unit => Value::Unit,
            Constant::Null => Value::Null,
        }
    }

    fn find_function(&self, name: &str) -> Option<&Function> {
        self.module.functions.iter().find(|f| f.name == name)
    }

    fn get_value(&self, id: ValueId) -> Value {
        self.call_stack
            .last()
            .and_then(|frame| frame.values.get(&id))
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn set_value(&mut self, id: ValueId, value: Value) {
        if let Some(frame) = self.call_stack.last_mut() {
            frame.values.insert(id, value);
        }
    }
}

/// Simple AST-based interpreter for quick execution.
pub mod eval {
    use crate::ast::*;
    use crate::types::TypeEnv;
    use super::Value;
    use std::collections::HashMap;
    use std::io::{self, Write};

    /// Environment for evaluation.
    pub struct Env {
        bindings: Vec<HashMap<String, Value>>,
    }

    impl Env {
        pub fn new() -> Self {
            Self {
                bindings: vec![HashMap::new()],
            }
        }

        pub fn enter_scope(&mut self) {
            self.bindings.push(HashMap::new());
        }

        pub fn leave_scope(&mut self) {
            if self.bindings.len() > 1 {
                self.bindings.pop();
            }
        }

        pub fn define(&mut self, name: String, value: Value) {
            if let Some(scope) = self.bindings.last_mut() {
                scope.insert(name, value);
            }
        }

        pub fn get(&self, name: &str) -> Option<Value> {
            for scope in self.bindings.iter().rev() {
                if let Some(v) = scope.get(name) {
                    return Some(v.clone());
                }
            }
            None
        }
    }

    impl Default for Env {
        fn default() -> Self {
            Self::new()
        }
    }

    /// Evaluate an expression directly.
    pub fn eval_expr(expr: &Expr, env: &mut Env) -> Result<Value, String> {
        match &expr.kind {
            ExprKind::Literal(lit) => Ok(match lit {
                Literal::Int(n) => Value::Int(*n),
                Literal::Float(f) => Value::Float(*f),
                Literal::Bool(b) => Value::Bool(*b),
                Literal::Char(c) => Value::Char(*c),
                Literal::String(s) => Value::String(s.clone()),
                Literal::Unit => Value::Unit,
            }),

            ExprKind::Var(ident) => {
                env.get(&ident.name)
                    .ok_or_else(|| format!("Undefined variable: {}", ident.name))
            }

            ExprKind::Binary { op, left, right } => {
                let l = eval_expr(left, env)?;
                let r = eval_expr(right, env)?;
                eval_binary(*op, l, r)
            }

            ExprKind::Unary { op, operand } => {
                let v = eval_expr(operand, env)?;
                eval_unary(*op, v)
            }

            ExprKind::If { condition, then_branch, else_branch } => {
                let cond = eval_expr(condition, env)?;
                if cond.as_bool().unwrap_or(false) {
                    eval_expr(then_branch, env)
                } else {
                    eval_expr(else_branch, env)
                }
            }

            ExprKind::Let { pattern, value, body, .. } => {
                let val = eval_expr(value, env)?;
                env.enter_scope();
                bind_pattern(pattern, val, env)?;
                let result = eval_expr(body, env);
                env.leave_scope();
                result
            }

            ExprKind::Lambda { param, body } => {
                // For simplicity, return a closure representation
                Ok(Value::Closure {
                    func: format!("lambda_{}", expr.span.start),
                    captures: vec![],
                })
            }

            ExprKind::List { elements } => {
                let vals: Result<Vec<_>, _> = elements.iter().map(|e| eval_expr(e, env)).collect();
                Ok(Value::List(vals?))
            }

            ExprKind::Tuple { elements } => {
                let vals: Result<Vec<_>, _> = elements.iter().map(|e| eval_expr(e, env)).collect();
                Ok(Value::Tuple(vals?))
            }

            ExprKind::Record { fields } => {
                let mut record = HashMap::new();
                for (name, expr) in fields {
                    let val = eval_expr(expr, env)?;
                    record.insert(name.name.clone(), val);
                }
                Ok(Value::Record(record))
            }

            ExprKind::Field { record, field } => {
                let rec = eval_expr(record, env)?;
                if let Value::Record(r) = rec {
                    r.get(&field.name).cloned()
                        .ok_or_else(|| format!("Field not found: {}", field.name))
                } else {
                    Err("Expected record".to_string())
                }
            }

            ExprKind::Say { value } => {
                let val = eval_expr(value, env)?;
                println!("{}", val.display());
                Ok(Value::Unit)
            }

            ExprKind::Ask { prompt } => {
                let p = eval_expr(prompt, env)?;
                if let Value::String(s) = p {
                    print!("{}", s);
                    io::stdout().flush().ok();
                }
                let mut input = String::new();
                io::stdin().read_line(&mut input).map_err(|e| e.to_string())?;
                Ok(Value::String(input.trim().to_string()))
            }

            ExprKind::Panic { message } => {
                let msg = eval_expr(message, env)?;
                Err(format!("panic: {}", msg.display()))
            }

            ExprKind::Constructor { name, args } => {
                let vals: Result<Vec<_>, _> = args.iter().map(|e| eval_expr(e, env)).collect();
                let vals = vals?;

                // Handle Option and Result constructors
                match name.name.as_str() {
                    "Some" => Ok(Value::Variant {
                        tag: 0,
                        name: "Some".to_string(),
                        value: vals.first().cloned().map(Box::new),
                    }),
                    "None" => Ok(Value::Variant {
                        tag: 1,
                        name: "None".to_string(),
                        value: None,
                    }),
                    "Ok" => Ok(Value::Variant {
                        tag: 0,
                        name: "Ok".to_string(),
                        value: vals.first().cloned().map(Box::new),
                    }),
                    "Err" => Ok(Value::Variant {
                        tag: 1,
                        name: "Err".to_string(),
                        value: vals.first().cloned().map(Box::new),
                    }),
                    _ => Ok(Value::Variant {
                        tag: 0,
                        name: name.name.clone(),
                        value: vals.first().cloned().map(Box::new),
                    }),
                }
            }

            ExprKind::Paren(inner) => eval_expr(inner, env),

            _ => Ok(Value::Unit),
        }
    }

    fn bind_pattern(pattern: &Pattern, value: Value, env: &mut Env) -> Result<(), String> {
        match &pattern.kind {
            PatternKind::Var(ident) => {
                env.define(ident.name.clone(), value);
                Ok(())
            }
            PatternKind::Wildcard => Ok(()),
            PatternKind::Tuple(patterns) => {
                if let Value::Tuple(vals) = value {
                    for (p, v) in patterns.iter().zip(vals) {
                        bind_pattern(p, v, env)?;
                    }
                    Ok(())
                } else {
                    Err("Expected tuple".to_string())
                }
            }
            _ => Ok(()),
        }
    }

    fn eval_binary(op: BinOp, left: Value, right: Value) -> Result<Value, String> {
        match (op, &left, &right) {
            (BinOp::Add, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a + b)),
            (BinOp::Sub, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
            (BinOp::Mul, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a * b)),
            (BinOp::Div, Value::Int(a), Value::Int(b)) if *b != 0 => Ok(Value::Int(a / b)),
            (BinOp::Mod, Value::Int(a), Value::Int(b)) if *b != 0 => Ok(Value::Int(a % b)),
            (BinOp::Pow, Value::Int(a), Value::Int(b)) => Ok(Value::Int(a.pow(*b as u32))),

            (BinOp::Add, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (BinOp::Sub, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (BinOp::Mul, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (BinOp::Div, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a / b)),

            (BinOp::Eq, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a == b)),
            (BinOp::NotEq, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a != b)),
            (BinOp::Lt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
            (BinOp::LtEq, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
            (BinOp::Gt, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
            (BinOp::GtEq, Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),

            (BinOp::Eq, Value::String(a), Value::String(b)) => Ok(Value::Bool(a == b)),
            (BinOp::NotEq, Value::String(a), Value::String(b)) => Ok(Value::Bool(a != b)),

            (BinOp::And, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(*a && *b)),
            (BinOp::Or, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(*a || *b)),

            (BinOp::Concat, Value::String(a), Value::String(b)) => Ok(Value::String(format!("{}{}", a, b))),
            (BinOp::Concat, Value::List(a), Value::List(b)) => {
                let mut result = a.clone();
                result.extend(b.clone());
                Ok(Value::List(result))
            }

            (BinOp::Cons, head, Value::List(tail)) => {
                let mut result = vec![head.clone()];
                result.extend(tail.clone());
                Ok(Value::List(result))
            }

            _ => Err(format!("Invalid binary operation")),
        }
    }

    fn eval_unary(op: UnaryOp, val: Value) -> Result<Value, String> {
        match (op, &val) {
            (UnaryOp::Neg, Value::Int(n)) => Ok(Value::Int(-n)),
            (UnaryOp::Neg, Value::Float(f)) => Ok(Value::Float(-f)),
            (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
            _ => Err(format!("Invalid unary operation")),
        }
    }
}
