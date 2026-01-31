//! AST visitor pattern for traversing and transforming the AST.

use super::*;

/// A visitor that traverses the AST.
///
/// Default implementations visit all children. Override specific methods
/// to customize behavior for particular nodes.
pub trait Visitor: Sized {
    /// Visit a program.
    fn visit_program(&mut self, program: &Program) {
        for item in &program.items {
            self.visit_item(item);
        }
    }

    /// Visit a top-level item.
    fn visit_item(&mut self, item: &Item) {
        match item {
            Item::Let(binding) => self.visit_let_binding(binding),
            Item::Function(func) => self.visit_function_def(func),
            Item::TypeDef(typedef) => self.visit_type_def(typedef),
            Item::Module(module) => self.visit_module_decl(module),
            Item::Import(import) => self.visit_import_decl(import),
            Item::Expr(expr) => self.visit_expr(expr),
        }
    }

    /// Visit a let binding.
    fn visit_let_binding(&mut self, binding: &LetBinding) {
        self.visit_pattern(&binding.pattern);
        if let Some(ty) = &binding.type_annotation {
            self.visit_type_expr(ty);
        }
        self.visit_expr(&binding.value);
    }

    /// Visit a function definition.
    fn visit_function_def(&mut self, func: &FunctionDef) {
        self.visit_ident(&func.name);
        for param in &func.params {
            self.visit_pattern(param);
        }
        if let Some(ret) = &func.return_type {
            self.visit_type_expr(ret);
        }
        self.visit_expr(&func.body);
    }

    /// Visit a type definition.
    fn visit_type_def(&mut self, typedef: &TypeDef) {
        self.visit_ident(&typedef.name);
        for param in &typedef.type_params {
            self.visit_ident(param);
        }
        match &typedef.variants {
            TypeBody::Sum(variants) => {
                for variant in variants {
                    self.visit_variant(variant);
                }
            }
            TypeBody::Record(fields) => {
                for field in fields {
                    self.visit_record_field(field);
                }
            }
            TypeBody::Alias(ty) => {
                self.visit_type_expr(ty);
            }
        }
    }

    /// Visit a variant.
    fn visit_variant(&mut self, variant: &Variant) {
        self.visit_ident(&variant.name);
        for field in &variant.fields {
            self.visit_type_expr(field);
        }
    }

    /// Visit a record field.
    fn visit_record_field(&mut self, field: &RecordField) {
        self.visit_ident(&field.name);
        self.visit_type_expr(&field.ty);
    }

    /// Visit a module declaration.
    fn visit_module_decl(&mut self, module: &ModuleDecl) {
        self.visit_ident(&module.name);
    }

    /// Visit an import declaration.
    fn visit_import_decl(&mut self, import: &ImportDecl) {
        for part in &import.path {
            self.visit_ident(part);
        }
        if let ImportItems::Selected(items) = &import.items {
            for item in items {
                self.visit_ident(item);
            }
        }
        if let Some(alias) = &import.alias {
            self.visit_ident(alias);
        }
    }

    /// Visit an expression.
    fn visit_expr(&mut self, expr: &Expr) {
        match &expr.kind {
            ExprKind::Literal(_) => {}
            ExprKind::Var(name) => self.visit_ident(name),
            ExprKind::Binary { left, right, .. } => {
                self.visit_expr(left);
                self.visit_expr(right);
            }
            ExprKind::Unary { operand, .. } => {
                self.visit_expr(operand);
            }
            ExprKind::App { func, arg } => {
                self.visit_expr(func);
                self.visit_expr(arg);
            }
            ExprKind::Lambda { param, body } => {
                self.visit_pattern(param);
                self.visit_expr(body);
            }
            ExprKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.visit_expr(condition);
                self.visit_expr(then_branch);
                self.visit_expr(else_branch);
            }
            ExprKind::Match { scrutinee, arms } => {
                self.visit_expr(scrutinee);
                for arm in arms {
                    self.visit_match_arm(arm);
                }
            }
            ExprKind::Let {
                pattern,
                type_annotation,
                value,
                body,
            } => {
                self.visit_pattern(pattern);
                if let Some(ty) = type_annotation {
                    self.visit_type_expr(ty);
                }
                self.visit_expr(value);
                self.visit_expr(body);
            }
            ExprKind::Block { statements, result } => {
                for stmt in statements {
                    self.visit_statement(stmt);
                }
                if let Some(result) = result {
                    self.visit_expr(result);
                }
            }
            ExprKind::List { elements } => {
                for elem in elements {
                    self.visit_expr(elem);
                }
            }
            ExprKind::ListComp { element, generators } => {
                self.visit_expr(element);
                for gen in generators {
                    self.visit_generator(gen);
                }
            }
            ExprKind::Tuple { elements } => {
                for elem in elements {
                    self.visit_expr(elem);
                }
            }
            ExprKind::Record { fields } => {
                for (name, expr) in fields {
                    self.visit_ident(name);
                    self.visit_expr(expr);
                }
            }
            ExprKind::RecordUpdate { base, updates } => {
                self.visit_expr(base);
                for (name, expr) in updates {
                    self.visit_ident(name);
                    self.visit_expr(expr);
                }
            }
            ExprKind::Field { record, field } => {
                self.visit_expr(record);
                self.visit_ident(field);
            }
            ExprKind::Index { collection, index } => {
                self.visit_expr(collection);
                self.visit_expr(index);
            }
            ExprKind::Slice {
                collection,
                start,
                end,
                ..
            } => {
                self.visit_expr(collection);
                if let Some(s) = start {
                    self.visit_expr(s);
                }
                if let Some(e) = end {
                    self.visit_expr(e);
                }
            }
            ExprKind::Constructor { name, args } => {
                self.visit_ident(name);
                for arg in args {
                    self.visit_expr(arg);
                }
            }
            ExprKind::Say { value } => {
                self.visit_expr(value);
            }
            ExprKind::Ask { prompt } => {
                self.visit_expr(prompt);
            }
            ExprKind::Panic { message } => {
                self.visit_expr(message);
            }
            ExprKind::Annotated { expr, ty } => {
                self.visit_expr(expr);
                self.visit_type_expr(ty);
            }
            ExprKind::Paren(inner) => {
                self.visit_expr(inner);
            }
            ExprKind::Hole | ExprKind::Error => {}
        }
    }

    /// Visit a match arm.
    fn visit_match_arm(&mut self, arm: &MatchArm) {
        self.visit_pattern(&arm.pattern);
        if let Some(guard) = &arm.guard {
            self.visit_expr(guard);
        }
        self.visit_expr(&arm.body);
    }

    /// Visit a statement.
    fn visit_statement(&mut self, stmt: &Statement) {
        match stmt {
            Statement::Let {
                pattern,
                type_annotation,
                value,
            } => {
                self.visit_pattern(pattern);
                if let Some(ty) = type_annotation {
                    self.visit_type_expr(ty);
                }
                self.visit_expr(value);
            }
            Statement::Expr(expr) => self.visit_expr(expr),
        }
    }

    /// Visit a generator.
    fn visit_generator(&mut self, gen: &Generator) {
        match gen {
            Generator::Bind { pattern, iterable } => {
                self.visit_pattern(pattern);
                self.visit_expr(iterable);
            }
            Generator::Filter(cond) => {
                self.visit_expr(cond);
            }
            Generator::Let { pattern, value } => {
                self.visit_pattern(pattern);
                self.visit_expr(value);
            }
        }
    }

    /// Visit a pattern.
    fn visit_pattern(&mut self, pattern: &Pattern) {
        match &pattern.kind {
            PatternKind::Wildcard => {}
            PatternKind::Var(name) => self.visit_ident(name),
            PatternKind::Literal(_) => {}
            PatternKind::Tuple(patterns) => {
                for p in patterns {
                    self.visit_pattern(p);
                }
            }
            PatternKind::List(patterns) => {
                for p in patterns {
                    self.visit_pattern(p);
                }
            }
            PatternKind::Cons { head, tail } => {
                self.visit_pattern(head);
                self.visit_pattern(tail);
            }
            PatternKind::Record { fields, .. } => {
                for (name, p) in fields {
                    self.visit_ident(name);
                    self.visit_pattern(p);
                }
            }
            PatternKind::Constructor { name, args } => {
                self.visit_ident(name);
                for arg in args {
                    self.visit_pattern(arg);
                }
            }
            PatternKind::Or(patterns) => {
                for p in patterns {
                    self.visit_pattern(p);
                }
            }
            PatternKind::Annotated { pattern, ty } => {
                self.visit_pattern(pattern);
                self.visit_type_expr(ty);
            }
        }
    }

    /// Visit a type expression.
    fn visit_type_expr(&mut self, ty: &TypeExpr) {
        match &ty.kind {
            TypeExprKind::Named { name, args } => {
                self.visit_ident(name);
                for arg in args {
                    self.visit_type_expr(arg);
                }
            }
            TypeExprKind::Var(name) => self.visit_ident(name),
            TypeExprKind::Function { param, result } => {
                self.visit_type_expr(param);
                self.visit_type_expr(result);
            }
            TypeExprKind::Tuple(elements) => {
                for elem in elements {
                    self.visit_type_expr(elem);
                }
            }
            TypeExprKind::List(elem) => {
                self.visit_type_expr(elem);
            }
            TypeExprKind::Record { fields, rest } => {
                for (name, ty) in fields {
                    self.visit_ident(name);
                    self.visit_type_expr(ty);
                }
                if let Some(r) = rest {
                    self.visit_ident(r);
                }
            }
            TypeExprKind::Unit | TypeExprKind::Hole => {}
        }
    }

    /// Visit an identifier.
    fn visit_ident(&mut self, _ident: &Ident) {
        // Default: do nothing
    }
}

/// A mutable visitor that can transform the AST.
pub trait VisitorMut: Sized {
    /// Visit and potentially transform a program.
    fn visit_program(&mut self, program: &mut Program) {
        for item in &mut program.items {
            self.visit_item(item);
        }
    }

    /// Visit and potentially transform an item.
    fn visit_item(&mut self, item: &mut Item) {
        match item {
            Item::Let(binding) => self.visit_let_binding(binding),
            Item::Function(func) => self.visit_function_def(func),
            Item::TypeDef(typedef) => self.visit_type_def(typedef),
            Item::Module(module) => self.visit_module_decl(module),
            Item::Import(import) => self.visit_import_decl(import),
            Item::Expr(expr) => self.visit_expr(expr),
        }
    }

    fn visit_let_binding(&mut self, binding: &mut LetBinding) {
        self.visit_pattern(&mut binding.pattern);
        if let Some(ty) = &mut binding.type_annotation {
            self.visit_type_expr(ty);
        }
        self.visit_expr(&mut binding.value);
    }

    fn visit_function_def(&mut self, func: &mut FunctionDef) {
        for param in &mut func.params {
            self.visit_pattern(param);
        }
        if let Some(ret) = &mut func.return_type {
            self.visit_type_expr(ret);
        }
        self.visit_expr(&mut func.body);
    }

    fn visit_type_def(&mut self, _typedef: &mut TypeDef) {
        // Override as needed
    }

    fn visit_module_decl(&mut self, _module: &mut ModuleDecl) {
        // Override as needed
    }

    fn visit_import_decl(&mut self, _import: &mut ImportDecl) {
        // Override as needed
    }

    fn visit_expr(&mut self, expr: &mut Expr) {
        match &mut expr.kind {
            ExprKind::Binary { left, right, .. } => {
                self.visit_expr(left);
                self.visit_expr(right);
            }
            ExprKind::Unary { operand, .. } => {
                self.visit_expr(operand);
            }
            ExprKind::App { func, arg } => {
                self.visit_expr(func);
                self.visit_expr(arg);
            }
            ExprKind::Lambda { param, body } => {
                self.visit_pattern(param);
                self.visit_expr(body);
            }
            ExprKind::If {
                condition,
                then_branch,
                else_branch,
            } => {
                self.visit_expr(condition);
                self.visit_expr(then_branch);
                self.visit_expr(else_branch);
            }
            ExprKind::Match { scrutinee, arms } => {
                self.visit_expr(scrutinee);
                for arm in arms {
                    self.visit_pattern(&mut arm.pattern);
                    if let Some(guard) = &mut arm.guard {
                        self.visit_expr(guard);
                    }
                    self.visit_expr(&mut arm.body);
                }
            }
            ExprKind::Let {
                pattern,
                type_annotation,
                value,
                body,
            } => {
                self.visit_pattern(pattern);
                if let Some(ty) = type_annotation {
                    self.visit_type_expr(ty);
                }
                self.visit_expr(value);
                self.visit_expr(body);
            }
            ExprKind::Block { statements, result } => {
                for stmt in statements {
                    match stmt {
                        Statement::Let { pattern, type_annotation, value } => {
                            self.visit_pattern(pattern);
                            if let Some(ty) = type_annotation {
                                self.visit_type_expr(ty);
                            }
                            self.visit_expr(value);
                        }
                        Statement::Expr(e) => self.visit_expr(e),
                    }
                }
                if let Some(result) = result {
                    self.visit_expr(result);
                }
            }
            ExprKind::List { elements } | ExprKind::Tuple { elements } => {
                for elem in elements {
                    self.visit_expr(elem);
                }
            }
            ExprKind::Record { fields } => {
                for (_, expr) in fields {
                    self.visit_expr(expr);
                }
            }
            ExprKind::Field { record, .. } => {
                self.visit_expr(record);
            }
            ExprKind::Index { collection, index } => {
                self.visit_expr(collection);
                self.visit_expr(index);
            }
            ExprKind::Say { value } | ExprKind::Ask { prompt: value } | ExprKind::Panic { message: value } => {
                self.visit_expr(value);
            }
            ExprKind::Paren(inner) => {
                self.visit_expr(inner);
            }
            ExprKind::Annotated { expr, ty } => {
                self.visit_expr(expr);
                self.visit_type_expr(ty);
            }
            _ => {}
        }
    }

    fn visit_pattern(&mut self, _pattern: &mut Pattern) {
        // Override as needed
    }

    fn visit_type_expr(&mut self, _ty: &mut TypeExpr) {
        // Override as needed
    }
}
