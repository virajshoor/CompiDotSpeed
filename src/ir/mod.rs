//! Intermediate Representation (IR) for CompiDotSpeed.
//!
//! The IR is a lower-level representation of the program that is:
//! - Easier to optimize
//! - Closer to machine code
//! - Explicit about control flow and memory

use std::collections::HashMap;
use crate::types::Type;
use serde::{Deserialize, Serialize};

/// A unique identifier for IR values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValueId(pub u64);

impl std::fmt::Display for ValueId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "%{}", self.0)
    }
}

/// A unique identifier for basic blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockId(pub u64);

impl std::fmt::Display for BlockId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "bb{}", self.0)
    }
}

/// An IR module contains functions and global definitions.
#[derive(Debug, Clone, Default)]
pub struct Module {
    pub functions: Vec<Function>,
    pub globals: HashMap<String, Global>,
    pub string_literals: Vec<String>,
}

impl Module {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_function(&mut self, func: Function) {
        self.functions.push(func);
    }

    pub fn add_global(&mut self, name: String, global: Global) {
        self.globals.insert(name, global);
    }

    pub fn add_string(&mut self, s: String) -> usize {
        let idx = self.string_literals.len();
        self.string_literals.push(s);
        idx
    }
}

/// A global variable or constant.
#[derive(Debug, Clone)]
pub struct Global {
    pub name: String,
    pub ty: Type,
    pub initializer: Option<Constant>,
    pub is_const: bool,
}

/// An IR function.
#[derive(Debug, Clone)]
pub struct Function {
    pub name: String,
    pub params: Vec<(String, Type)>,
    pub return_type: Type,
    pub blocks: Vec<BasicBlock>,
    pub entry_block: BlockId,
    pub is_external: bool,
}

impl Function {
    pub fn new(name: String, params: Vec<(String, Type)>, return_type: Type) -> Self {
        Self {
            name,
            params,
            return_type,
            blocks: Vec::new(),
            entry_block: BlockId(0),
            is_external: false,
        }
    }

    pub fn external(name: String, params: Vec<(String, Type)>, return_type: Type) -> Self {
        Self {
            name,
            params,
            return_type,
            blocks: Vec::new(),
            entry_block: BlockId(0),
            is_external: true,
        }
    }

    pub fn add_block(&mut self, block: BasicBlock) -> BlockId {
        let id = BlockId(self.blocks.len() as u64);
        self.blocks.push(block);
        id
    }

    pub fn get_block(&self, id: BlockId) -> Option<&BasicBlock> {
        self.blocks.get(id.0 as usize)
    }

    pub fn get_block_mut(&mut self, id: BlockId) -> Option<&mut BasicBlock> {
        self.blocks.get_mut(id.0 as usize)
    }
}

/// A basic block contains a sequence of instructions ending with a terminator.
#[derive(Debug, Clone)]
pub struct BasicBlock {
    pub id: BlockId,
    pub name: String,
    pub instructions: Vec<Instruction>,
    pub terminator: Option<Terminator>,
}

impl BasicBlock {
    pub fn new(id: BlockId, name: String) -> Self {
        Self {
            id,
            name,
            instructions: Vec::new(),
            terminator: None,
        }
    }

    pub fn add_instruction(&mut self, instr: Instruction) -> ValueId {
        let id = instr.result;
        self.instructions.push(instr);
        id
    }

    pub fn set_terminator(&mut self, term: Terminator) {
        self.terminator = Some(term);
    }
}

/// An IR instruction.
#[derive(Debug, Clone)]
pub struct Instruction {
    pub result: ValueId,
    pub ty: Type,
    pub kind: InstructionKind,
}

impl Instruction {
    pub fn new(result: ValueId, ty: Type, kind: InstructionKind) -> Self {
        Self { result, ty, kind }
    }
}

/// The kind of IR instruction.
#[derive(Debug, Clone)]
pub enum InstructionKind {
    /// Load a constant value
    Const(Constant),

    /// Load a parameter
    Param(usize),

    /// Load a global
    LoadGlobal(String),

    /// Binary operation
    BinaryOp {
        op: BinaryOp,
        left: ValueId,
        right: ValueId,
    },

    /// Unary operation
    UnaryOp {
        op: UnaryOp,
        operand: ValueId,
    },

    /// Function call
    Call {
        func: String,
        args: Vec<ValueId>,
    },

    /// Indirect call through a value
    CallIndirect {
        func: ValueId,
        args: Vec<ValueId>,
    },

    /// Create a closure
    MakeClosure {
        func: String,
        captures: Vec<ValueId>,
    },

    /// Create a tuple
    MakeTuple(Vec<ValueId>),

    /// Extract from tuple
    TupleGet {
        tuple: ValueId,
        index: usize,
    },

    /// Create a list
    MakeList(Vec<ValueId>),

    /// List cons
    ListCons {
        head: ValueId,
        tail: ValueId,
    },

    /// Get list head
    ListHead(ValueId),

    /// Get list tail
    ListTail(ValueId),

    /// Check if list is empty
    ListIsEmpty(ValueId),

    /// Create a record
    MakeRecord(Vec<(String, ValueId)>),

    /// Get record field
    RecordGet {
        record: ValueId,
        field: String,
    },

    /// Create a tagged variant
    MakeVariant {
        tag: usize,
        name: String,
        value: Option<ValueId>,
    },

    /// Get variant tag
    VariantTag(ValueId),

    /// Get variant value
    VariantValue(ValueId),

    /// Phi node for SSA
    Phi(Vec<(BlockId, ValueId)>),

    /// Allocate memory
    Alloc(Type),

    /// Load from memory
    Load(ValueId),

    /// Store to memory
    Store {
        ptr: ValueId,
        value: ValueId,
    },

    /// Cast between types
    Cast {
        value: ValueId,
        to_type: Type,
    },

    /// Print (for say)
    Print(ValueId),

    /// Read input (for ask)
    ReadLine,

    /// Int to string
    IntToString(ValueId),

    /// Float to string
    FloatToString(ValueId),

    /// String concatenation
    StringConcat {
        left: ValueId,
        right: ValueId,
    },

    /// String length
    StringLen(ValueId),
}

/// Binary operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    // Arithmetic
    Add,
    Sub,
    Mul,
    Div,
    Mod,

    // Comparison
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,

    // Logical
    And,
    Or,

    // Bitwise
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

/// Unary operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Neg,
    Not,
    BitNot,
}

/// Block terminators.
#[derive(Debug, Clone)]
pub enum Terminator {
    /// Return from function
    Return(Option<ValueId>),

    /// Unconditional jump
    Jump(BlockId),

    /// Conditional branch
    Branch {
        condition: ValueId,
        then_block: BlockId,
        else_block: BlockId,
    },

    /// Switch on integer value
    Switch {
        value: ValueId,
        cases: Vec<(i64, BlockId)>,
        default: BlockId,
    },

    /// Unreachable (for panic)
    Unreachable,
}

/// Constant values.
#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Int(i64),
    Float(f64),
    Bool(bool),
    Char(char),
    String(String),
    Unit,
    Null,
}

impl Constant {
    pub fn ty(&self) -> Type {
        match self {
            Constant::Int(_) => Type::Int,
            Constant::Float(_) => Type::Float,
            Constant::Bool(_) => Type::Bool,
            Constant::Char(_) => Type::Char,
            Constant::String(_) => Type::String,
            Constant::Unit => Type::Unit,
            Constant::Null => Type::Unit, // Placeholder
        }
    }
}

/// IR builder for constructing functions.
pub struct IrBuilder {
    next_value: u64,
    next_block: u64,
    current_block: Option<BlockId>,
    blocks: Vec<BasicBlock>,
}

impl IrBuilder {
    pub fn new() -> Self {
        Self {
            next_value: 0,
            next_block: 0,
            current_block: None,
            blocks: Vec::new(),
        }
    }

    /// Create a new basic block.
    pub fn create_block(&mut self, name: &str) -> BlockId {
        let id = BlockId(self.next_block);
        self.next_block += 1;
        self.blocks.push(BasicBlock::new(id, name.to_string()));
        id
    }

    /// Set the current block for instruction insertion.
    pub fn set_block(&mut self, block: BlockId) {
        self.current_block = Some(block);
    }

    /// Get the current block.
    pub fn current_block(&self) -> Option<BlockId> {
        self.current_block
    }

    /// Generate a fresh value ID.
    pub fn fresh_value(&mut self) -> ValueId {
        let id = ValueId(self.next_value);
        self.next_value += 1;
        id
    }

    /// Add an instruction to the current block.
    pub fn add_instruction(&mut self, ty: Type, kind: InstructionKind) -> ValueId {
        let result = self.fresh_value();
        let instr = Instruction::new(result, ty, kind);

        if let Some(block_id) = self.current_block {
            if let Some(block) = self.blocks.get_mut(block_id.0 as usize) {
                block.add_instruction(instr);
            }
        }

        result
    }

    /// Set the terminator of the current block.
    pub fn set_terminator(&mut self, term: Terminator) {
        if let Some(block_id) = self.current_block {
            if let Some(block) = self.blocks.get_mut(block_id.0 as usize) {
                block.set_terminator(term);
            }
        }
    }

    /// Emit a constant.
    pub fn const_int(&mut self, value: i64) -> ValueId {
        self.add_instruction(Type::Int, InstructionKind::Const(Constant::Int(value)))
    }

    pub fn const_float(&mut self, value: f64) -> ValueId {
        self.add_instruction(Type::Float, InstructionKind::Const(Constant::Float(value)))
    }

    pub fn const_bool(&mut self, value: bool) -> ValueId {
        self.add_instruction(Type::Bool, InstructionKind::Const(Constant::Bool(value)))
    }

    pub fn const_string(&mut self, value: String) -> ValueId {
        self.add_instruction(Type::String, InstructionKind::Const(Constant::String(value)))
    }

    pub fn const_unit(&mut self) -> ValueId {
        self.add_instruction(Type::Unit, InstructionKind::Const(Constant::Unit))
    }

    /// Emit a binary operation.
    pub fn binary(&mut self, op: BinaryOp, left: ValueId, right: ValueId, ty: Type) -> ValueId {
        self.add_instruction(ty, InstructionKind::BinaryOp { op, left, right })
    }

    /// Emit a unary operation.
    pub fn unary(&mut self, op: UnaryOp, operand: ValueId, ty: Type) -> ValueId {
        self.add_instruction(ty, InstructionKind::UnaryOp { op, operand })
    }

    /// Emit a function call.
    pub fn call(&mut self, func: &str, args: Vec<ValueId>, ret_ty: Type) -> ValueId {
        self.add_instruction(ret_ty, InstructionKind::Call {
            func: func.to_string(),
            args,
        })
    }

    /// Emit a print instruction.
    pub fn print(&mut self, value: ValueId) -> ValueId {
        self.add_instruction(Type::Unit, InstructionKind::Print(value))
    }

    /// Finalize and return the built blocks.
    pub fn finish(self) -> Vec<BasicBlock> {
        self.blocks
    }
}

impl Default for IrBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Display for debugging.
impl std::fmt::Display for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (name, global) in &self.globals {
            writeln!(f, "@{}: {} = {:?}", name, global.ty, global.initializer)?;
        }

        for func in &self.functions {
            if func.is_external {
                writeln!(f, "declare {} ({:?}) -> {}", func.name, func.params, func.return_type)?;
            } else {
                writeln!(f, "define {} ({:?}) -> {} {{", func.name, func.params, func.return_type)?;
                for block in &func.blocks {
                    writeln!(f, "  {}:", block.name)?;
                    for instr in &block.instructions {
                        writeln!(f, "    {} = {:?}", instr.result, instr.kind)?;
                    }
                    if let Some(term) = &block.terminator {
                        writeln!(f, "    {:?}", term)?;
                    }
                }
                writeln!(f, "}}")?;
            }
        }

        Ok(())
    }
}
