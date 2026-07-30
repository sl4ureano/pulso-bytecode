use std::collections::BTreeMap;
use pulso::ast::{BinaryOp, Expr, FunctionDecl, Program as AstProgram, Stmt, UnaryOp};
use crate::bytecode::{Constant, Function, OpCode, Program};

pub struct Compiler {
    constants: Vec<Constant>,
    globals: BTreeMap<String, u16>,
    function_ids: BTreeMap<String, u16>,
}

struct FunctionCompiler {
    code: Vec<u8>,
    locals: BTreeMap<String, u16>,
}

impl Compiler {
    pub fn compile(ast: &AstProgram) -> Result<Program, String> {
        let mut compiler = Self {
            constants: Vec::new(), globals: BTreeMap::new(), function_ids: BTreeMap::new()
        };
        let declarations: Vec<_> = ast.statements.iter().filter_map(|stmt| {
            if let Stmt::Function(function) = stmt { Some(function.clone()) } else { None }
        }).collect();
        compiler.function_ids.insert("<main>".into(), 0);
        for function in &declarations {
            let id = compiler.function_ids.len() as u16;
            compiler.function_ids.insert(function.name.clone(), id);
        }
        let mut functions = vec![compiler.compile_main(ast)?];
        for function in &declarations { functions.push(compiler.compile_function(function)?); }
        Ok(Program { constants: compiler.constants, globals: compiler.globals.len() as u16, functions })
    }

    fn compile_main(&mut self, ast: &AstProgram) -> Result<Function, String> {
        let mut fc = FunctionCompiler { code: Vec::new(), locals: BTreeMap::new() };
        for stmt in &ast.statements {
            if !matches!(stmt, Stmt::Function(_)) { self.statement(stmt, &mut fc, true)?; }
        }
        emit(&mut fc.code, OpCode::Halt);
        Ok(Function { name: "<main>".into(), arity: 0, local_count: 0, code: fc.code })
    }

    fn compile_function(&mut self, function: &FunctionDecl) -> Result<Function, String> {
        let mut fc = FunctionCompiler { code: Vec::new(), locals: BTreeMap::new() };
        for parameter in &function.parameters {
            let slot = fc.locals.len() as u16;
            fc.locals.insert(parameter.clone(), slot);
        }
        for stmt in &function.body { self.statement(stmt, &mut fc, false)?; }
        emit(&mut fc.code, OpCode::Nil);
        emit(&mut fc.code, OpCode::Return);
        Ok(Function {
            name: function.name.clone(),
            arity: function.parameters.len() as u16,
            local_count: fc.locals.len() as u16,
            code: fc.code,
        })
    }

    fn statement(&mut self, stmt: &Stmt, fc: &mut FunctionCompiler, global: bool) -> Result<(), String> {
        match stmt {
            Stmt::Var { name, initializer } => {
                self.expression(initializer, fc)?;
                let slot = if global {
                    slot_for(&mut self.globals, name)
                } else {
                    slot_for(&mut fc.locals, name)
                };
                emit_u16(&mut fc.code, if global { OpCode::StoreGlobal } else { OpCode::StoreLocal }, slot);
            }
            Stmt::Assign { name, value } => {
                self.expression(value, fc)?;
                if let Some(slot) = fc.locals.get(name) {
                    emit_u16(&mut fc.code, OpCode::StoreLocal, *slot);
                } else {
                    let slot = slot_for(&mut self.globals, name);
                    emit_u16(&mut fc.code, OpCode::StoreGlobal, slot);
                }
            }
            Stmt::Print(expr) => { self.expression(expr, fc)?; emit(&mut fc.code, OpCode::Print); }
            Stmt::Expression(expr) => { self.expression(expr, fc)?; emit(&mut fc.code, OpCode::Pop); }
            Stmt::Block(statements) => for stmt in statements { self.statement(stmt, fc, global)?; },
            Stmt::If { condition, then_branch, else_branch } => {
                self.expression(condition, fc)?;
                let jump_false = emit_jump(&mut fc.code, OpCode::JumpIfFalse);
                self.statement(then_branch, fc, global)?;
                let jump_end = emit_jump(&mut fc.code, OpCode::Jump);
                patch_jump(&mut fc.code, jump_false);
                if let Some(other) = else_branch { self.statement(other, fc, global)?; }
                patch_jump(&mut fc.code, jump_end);
            }
            Stmt::While { condition, body } => {
                let start = fc.code.len() as u32;
                self.expression(condition, fc)?;
                let exit = emit_jump(&mut fc.code, OpCode::JumpIfFalse);
                self.statement(body, fc, global)?;
                emit_u32(&mut fc.code, OpCode::Jump, start);
                patch_jump(&mut fc.code, exit);
            }
            Stmt::Return(value) => {
                if let Some(value) = value { self.expression(value, fc)?; } else { emit(&mut fc.code, OpCode::Nil); }
                emit(&mut fc.code, OpCode::Return);
            }
            Stmt::Function(_) => {}
        }
        Ok(())
    }

    fn expression(&mut self, expr: &Expr, fc: &mut FunctionCompiler) -> Result<(), String> {
        match expr {
            Expr::Number(value) => { let id = self.constant(Constant::Number(*value)); emit_u16(&mut fc.code, OpCode::Constant, id); }
            Expr::String(value) => { let id = self.constant(Constant::Text(value.clone())); emit_u16(&mut fc.code, OpCode::Constant, id); }
            Expr::Bool(true) => emit(&mut fc.code, OpCode::True),
            Expr::Bool(false) => emit(&mut fc.code, OpCode::False),
            Expr::Variable(name) => {
                if let Some(slot) = fc.locals.get(name) { emit_u16(&mut fc.code, OpCode::LoadLocal, *slot); }
                else if let Some(slot) = self.globals.get(name) { emit_u16(&mut fc.code, OpCode::LoadGlobal, *slot); }
                else { return Err(format!("variável não declarada: {name}")); }
            }
            Expr::Unary { operator, right } => {
                self.expression(right, fc)?;
                emit(&mut fc.code, match operator { UnaryOp::Negate => OpCode::Negate, UnaryOp::Not => OpCode::Not });
            }
            Expr::Binary { left, operator, right } => {
                self.expression(left, fc)?;
                self.expression(right, fc)?;
                
                match operator {
                    BinaryOp::Add => emit(&mut fc.code, OpCode::Add),
                    BinaryOp::Subtract => emit(&mut fc.code, OpCode::Subtract),
                    BinaryOp::Multiply => emit(&mut fc.code, OpCode::Multiply),
                    BinaryOp::Divide => emit(&mut fc.code, OpCode::Divide),
                    BinaryOp::Equal => emit(&mut fc.code, OpCode::Equal),
                    BinaryOp::NotEqual => {
                        emit(&mut fc.code, OpCode::Equal);
                        emit(&mut fc.code, OpCode::Not);
                    }
                    BinaryOp::Greater => emit(&mut fc.code, OpCode::Greater),
                    BinaryOp::Less => emit(&mut fc.code, OpCode::Less),
                    BinaryOp::GreaterEqual => {
                        emit(&mut fc.code, OpCode::Less);
                        emit(&mut fc.code, OpCode::Not);
                    }
                    BinaryOp::LessEqual => {
                        emit(&mut fc.code, OpCode::Greater);
                        emit(&mut fc.code, OpCode::Not);
                    }
                    BinaryOp::And => emit(&mut fc.code, OpCode::And),
                    BinaryOp::Or => emit(&mut fc.code, OpCode::Or),
                }
            }
            Expr::Call { name, arguments } => {
                for argument in arguments { self.expression(argument, fc)?; }
                let function = *self.function_ids.get(name).ok_or_else(|| format!("função desconhecida: {name}"))?;
                emit(&mut fc.code, OpCode::Call);
                fc.code.extend(function.to_le_bytes());
                fc.code.push(arguments.len() as u8);
            }
        }
        Ok(())
    }

    fn constant(&mut self, value: Constant) -> u16 {
        if let Some(index) = self.constants.iter().position(|item| item == &value) { return index as u16; }
        self.constants.push(value);
        (self.constants.len() - 1) as u16
    }
}

fn slot_for(map: &mut BTreeMap<String, u16>, name: &str) -> u16 {
    if let Some(slot) = map.get(name) { *slot } else {
        let slot = map.len() as u16; map.insert(name.into(), slot); slot
    }
}
fn emit(code: &mut Vec<u8>, op: OpCode) { code.push(op as u8); }
fn emit_u16(code: &mut Vec<u8>, op: OpCode, value: u16) { emit(code, op); code.extend(value.to_le_bytes()); }
fn emit_u32(code: &mut Vec<u8>, op: OpCode, value: u32) { emit(code, op); code.extend(value.to_le_bytes()); }
fn emit_jump(code: &mut Vec<u8>, op: OpCode) -> usize { emit(code, op); let at = code.len(); code.extend(0u32.to_le_bytes()); at }
fn patch_jump(code: &mut [u8], at: usize) { let target = code.len() as u32; code[at..at + 4].copy_from_slice(&target.to_le_bytes()); }
