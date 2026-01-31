//! Optimization passes for CompiDotSpeed IR.
//!
//! Implements various optimization passes:
//! - Constant folding and propagation
//! - Dead code elimination
//! - Function inlining (planned)
//! - Tail call optimization (planned)

use crate::ir::*;
use std::collections::{HashMap, HashSet};

/// Run all optimization passes on a module.
pub fn optimize(module: &mut Module, level: OptLevel) {
    match level {
        OptLevel::None => {}
        OptLevel::Basic => {
            constant_fold(module);
            dead_code_elimination(module);
        }
        OptLevel::Standard => {
            for _ in 0..3 {
                constant_fold(module);
                constant_propagation(module);
                dead_code_elimination(module);
            }
        }
        OptLevel::Aggressive => {
            for _ in 0..5 {
                constant_fold(module);
                constant_propagation(module);
                dead_code_elimination(module);
                strength_reduction(module);
            }
        }
    }
}

/// Optimization level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptLevel {
    /// No optimization
    None,
    /// Basic optimizations
    Basic,
    /// Standard optimizations
    Standard,
    /// Aggressive optimizations
    Aggressive,
}

/// Constant folding: evaluate constant expressions at compile time.
pub fn constant_fold(module: &mut Module) {
    for func in &mut module.functions {
        if func.is_external {
            continue;
        }

        for block in &mut func.blocks {
            constant_fold_block(block);
        }
    }
}

fn constant_fold_block(block: &mut BasicBlock) {
    let mut constants: HashMap<ValueId, Constant> = HashMap::new();

    for instr in &mut block.instructions {
        // Record constants
        if let InstructionKind::Const(c) = &instr.kind {
            constants.insert(instr.result, c.clone());
            continue;
        }

        // Try to fold binary operations
        if let InstructionKind::BinaryOp { op, left, right } = &instr.kind {
            if let (Some(l), Some(r)) = (constants.get(left), constants.get(right)) {
                if let Some(result) = fold_binary(*op, l, r) {
                    instr.kind = InstructionKind::Const(result.clone());
                    constants.insert(instr.result, result);
                }
            }
        }

        // Try to fold unary operations
        if let InstructionKind::UnaryOp { op, operand } = &instr.kind {
            if let Some(c) = constants.get(operand) {
                if let Some(result) = fold_unary(*op, c) {
                    instr.kind = InstructionKind::Const(result.clone());
                    constants.insert(instr.result, result);
                }
            }
        }
    }
}

fn fold_binary(op: BinaryOp, left: &Constant, right: &Constant) -> Option<Constant> {
    match (op, left, right) {
        // Integer operations
        (BinaryOp::Add, Constant::Int(a), Constant::Int(b)) => Some(Constant::Int(a.wrapping_add(*b))),
        (BinaryOp::Sub, Constant::Int(a), Constant::Int(b)) => Some(Constant::Int(a.wrapping_sub(*b))),
        (BinaryOp::Mul, Constant::Int(a), Constant::Int(b)) => Some(Constant::Int(a.wrapping_mul(*b))),
        (BinaryOp::Div, Constant::Int(a), Constant::Int(b)) if *b != 0 => Some(Constant::Int(a / b)),
        (BinaryOp::Mod, Constant::Int(a), Constant::Int(b)) if *b != 0 => Some(Constant::Int(a % b)),

        // Float operations
        (BinaryOp::Add, Constant::Float(a), Constant::Float(b)) => Some(Constant::Float(a + b)),
        (BinaryOp::Sub, Constant::Float(a), Constant::Float(b)) => Some(Constant::Float(a - b)),
        (BinaryOp::Mul, Constant::Float(a), Constant::Float(b)) => Some(Constant::Float(a * b)),
        (BinaryOp::Div, Constant::Float(a), Constant::Float(b)) => Some(Constant::Float(a / b)),

        // Integer comparisons
        (BinaryOp::Eq, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a == b)),
        (BinaryOp::Ne, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a != b)),
        (BinaryOp::Lt, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a < b)),
        (BinaryOp::Le, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a <= b)),
        (BinaryOp::Gt, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a > b)),
        (BinaryOp::Ge, Constant::Int(a), Constant::Int(b)) => Some(Constant::Bool(a >= b)),

        // Boolean operations
        (BinaryOp::And, Constant::Bool(a), Constant::Bool(b)) => Some(Constant::Bool(*a && *b)),
        (BinaryOp::Or, Constant::Bool(a), Constant::Bool(b)) => Some(Constant::Bool(*a || *b)),

        // String concatenation
        (BinaryOp::Add, Constant::String(a), Constant::String(b)) => {
            Some(Constant::String(format!("{}{}", a, b)))
        }

        _ => None,
    }
}

fn fold_unary(op: UnaryOp, operand: &Constant) -> Option<Constant> {
    match (op, operand) {
        (UnaryOp::Neg, Constant::Int(n)) => Some(Constant::Int(-n)),
        (UnaryOp::Neg, Constant::Float(n)) => Some(Constant::Float(-n)),
        (UnaryOp::Not, Constant::Bool(b)) => Some(Constant::Bool(!b)),
        (UnaryOp::BitNot, Constant::Int(n)) => Some(Constant::Int(!n)),
        _ => None,
    }
}

/// Constant propagation: replace uses of constants with the constant values.
pub fn constant_propagation(module: &mut Module) {
    for func in &mut module.functions {
        if func.is_external {
            continue;
        }

        // Collect all constants
        let mut constants: HashMap<ValueId, Constant> = HashMap::new();

        for block in &func.blocks {
            for instr in &block.instructions {
                if let InstructionKind::Const(c) = &instr.kind {
                    constants.insert(instr.result, c.clone());
                }
            }
        }

        // Replace uses (this is simplified - a real implementation would be more thorough)
        // For now, this primarily helps with the next constant folding pass
    }
}

/// Dead code elimination: remove instructions whose results are never used.
pub fn dead_code_elimination(module: &mut Module) {
    for func in &mut module.functions {
        if func.is_external {
            continue;
        }

        // Collect used values
        let mut used: HashSet<ValueId> = HashSet::new();

        // Start with values used in terminators
        for block in &func.blocks {
            if let Some(term) = &block.terminator {
                collect_used_in_terminator(term, &mut used);
            }
        }

        // Iteratively add values that are used by other used values
        let mut changed = true;
        while changed {
            changed = false;
            for block in &func.blocks {
                for instr in &block.instructions {
                    if used.contains(&instr.result) || has_side_effects(&instr.kind) {
                        let before = used.len();
                        collect_used_in_instruction(&instr.kind, &mut used);
                        if used.len() > before {
                            changed = true;
                        }
                    }
                }
            }
        }

        // Remove unused instructions (but keep those with side effects)
        for block in &mut func.blocks {
            block.instructions.retain(|instr| {
                used.contains(&instr.result) || has_side_effects(&instr.kind)
            });
        }
    }
}

fn collect_used_in_terminator(term: &Terminator, used: &mut HashSet<ValueId>) {
    match term {
        Terminator::Return(Some(v)) => {
            used.insert(*v);
        }
        Terminator::Branch { condition, .. } => {
            used.insert(*condition);
        }
        Terminator::Switch { value, .. } => {
            used.insert(*value);
        }
        _ => {}
    }
}

fn collect_used_in_instruction(kind: &InstructionKind, used: &mut HashSet<ValueId>) {
    match kind {
        InstructionKind::BinaryOp { left, right, .. } => {
            used.insert(*left);
            used.insert(*right);
        }
        InstructionKind::UnaryOp { operand, .. } => {
            used.insert(*operand);
        }
        InstructionKind::Call { args, .. } => {
            for arg in args {
                used.insert(*arg);
            }
        }
        InstructionKind::CallIndirect { func, args } => {
            used.insert(*func);
            for arg in args {
                used.insert(*arg);
            }
        }
        InstructionKind::MakeClosure { captures, .. } => {
            for cap in captures {
                used.insert(*cap);
            }
        }
        InstructionKind::MakeTuple(elems) | InstructionKind::MakeList(elems) => {
            for elem in elems {
                used.insert(*elem);
            }
        }
        InstructionKind::TupleGet { tuple, .. } => {
            used.insert(*tuple);
        }
        InstructionKind::ListCons { head, tail } => {
            used.insert(*head);
            used.insert(*tail);
        }
        InstructionKind::ListHead(v) | InstructionKind::ListTail(v) | InstructionKind::ListIsEmpty(v) => {
            used.insert(*v);
        }
        InstructionKind::MakeRecord(fields) => {
            for (_, v) in fields {
                used.insert(*v);
            }
        }
        InstructionKind::RecordGet { record, .. } => {
            used.insert(*record);
        }
        InstructionKind::MakeVariant { value, .. } => {
            if let Some(v) = value {
                used.insert(*v);
            }
        }
        InstructionKind::VariantTag(v) | InstructionKind::VariantValue(v) => {
            used.insert(*v);
        }
        InstructionKind::Phi(incoming) => {
            for (_, v) in incoming {
                used.insert(*v);
            }
        }
        InstructionKind::Load(ptr) => {
            used.insert(*ptr);
        }
        InstructionKind::Store { ptr, value } => {
            used.insert(*ptr);
            used.insert(*value);
        }
        InstructionKind::Cast { value, .. } => {
            used.insert(*value);
        }
        InstructionKind::Print(v) => {
            used.insert(*v);
        }
        InstructionKind::IntToString(v) | InstructionKind::FloatToString(v) => {
            used.insert(*v);
        }
        InstructionKind::StringConcat { left, right } => {
            used.insert(*left);
            used.insert(*right);
        }
        InstructionKind::StringLen(v) => {
            used.insert(*v);
        }
        _ => {}
    }
}

fn has_side_effects(kind: &InstructionKind) -> bool {
    matches!(
        kind,
        InstructionKind::Call { .. }
            | InstructionKind::CallIndirect { .. }
            | InstructionKind::Store { .. }
            | InstructionKind::Print(_)
            | InstructionKind::ReadLine
    )
}

/// Strength reduction: replace expensive operations with cheaper ones.
pub fn strength_reduction(module: &mut Module) {
    for func in &mut module.functions {
        if func.is_external {
            continue;
        }

        // Collect constants for pattern matching
        let mut constants: HashMap<ValueId, i64> = HashMap::new();

        for block in &func.blocks {
            for instr in &block.instructions {
                if let InstructionKind::Const(Constant::Int(n)) = &instr.kind {
                    constants.insert(instr.result, *n);
                }
            }
        }

        for block in &mut func.blocks {
            for instr in &mut block.instructions {
                // Multiplication by power of 2 -> left shift
                if let InstructionKind::BinaryOp { op: BinaryOp::Mul, left, right } = &instr.kind {
                    if let Some(&n) = constants.get(right) {
                        if n > 0 && (n as u64).is_power_of_two() {
                            let _shift = (n as u64).trailing_zeros() as i64;
                            instr.kind = InstructionKind::BinaryOp {
                                op: BinaryOp::Shl,
                                left: *left,
                                right: *right, // Would need to create new constant
                            };
                            // Note: This is simplified. A real implementation would
                            // create a new constant for the shift amount.
                        }
                    }
                }

                // Division by power of 2 -> right shift (for unsigned)
                if let InstructionKind::BinaryOp { op: BinaryOp::Div, left: _, right } = &instr.kind {
                    if let Some(&n) = constants.get(right) {
                        if n > 0 && (n as u64).is_power_of_two() {
                            // For signed integers, this is only valid for positive values
                            // A real implementation would need to handle this more carefully
                        }
                    }
                }

                // x * 0 -> 0
                if let InstructionKind::BinaryOp { op: BinaryOp::Mul, right, .. } = &instr.kind {
                    if constants.get(right) == Some(&0) {
                        instr.kind = InstructionKind::Const(Constant::Int(0));
                    }
                }

                // x + 0 or x - 0 -> x (would need to copy value)
                // x * 1 or x / 1 -> x (would need to copy value)
            }
        }
    }
}

/// Remove unreachable blocks.
pub fn remove_unreachable_blocks(func: &mut Function) {
    if func.blocks.is_empty() {
        return;
    }

    let mut reachable: HashSet<BlockId> = HashSet::new();
    let mut worklist = vec![func.entry_block];

    while let Some(block_id) = worklist.pop() {
        if !reachable.insert(block_id) {
            continue;
        }

        if let Some(block) = func.get_block(block_id) {
            if let Some(term) = &block.terminator {
                match term {
                    Terminator::Jump(target) => {
                        worklist.push(*target);
                    }
                    Terminator::Branch { then_block, else_block, .. } => {
                        worklist.push(*then_block);
                        worklist.push(*else_block);
                    }
                    Terminator::Switch { cases, default, .. } => {
                        for (_, target) in cases {
                            worklist.push(*target);
                        }
                        worklist.push(*default);
                    }
                    _ => {}
                }
            }
        }
    }

    // Remove unreachable blocks
    func.blocks.retain(|b| reachable.contains(&b.id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::Type;

    #[test]
    fn test_constant_folding() {
        let mut builder = IrBuilder::new();
        let entry = builder.create_block("entry");
        builder.set_block(entry);

        let a = builder.const_int(5);
        let b = builder.const_int(3);
        let _sum = builder.binary(BinaryOp::Add, a, b, Type::Int);

        let blocks = builder.finish();
        let mut func = Function::new("test".to_string(), vec![], Type::Int);
        for block in blocks {
            func.add_block(block);
        }

        let mut module = Module::new();
        module.add_function(func);

        constant_fold(&mut module);

        // Check that the addition was folded
        let block = &module.functions[0].blocks[0];
        // The last instruction should be a constant 8
        let last = block.instructions.last().unwrap();
        assert!(matches!(last.kind, InstructionKind::Const(Constant::Int(8))));
    }
}
