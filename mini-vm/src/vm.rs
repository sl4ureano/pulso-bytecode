use cadencia::{Constant, OpCode, Program};

#[derive(Debug, Clone, PartialEq)]
pub enum Value { Number(f64), Text(String), Bool(bool), Nil }

struct Frame { function: usize, ip: usize, locals: Vec<Value> }

pub struct Vm {
    program: Program,
    stack: Vec<Value>,
    globals: Vec<Value>,
    frames: Vec<Frame>,
    output: Vec<String>,
}

impl Vm {
    pub fn new(program: Program) -> Self {
        let globals = vec![Value::Nil; program.globals as usize];
        let main_locals = program.functions[0].local_count as usize;
        Self {
            program, stack: Vec::new(), globals,
            frames: vec![Frame { function: 0, ip: 0, locals: vec![Value::Nil; main_locals] }],
            output: Vec::new(),
        }
    }

    pub fn run(mut self) -> Result<Vec<String>, String> {
        loop {
            let byte = self.read_u8()?;
            match OpCode::try_from(byte)? {
                OpCode::Constant => {
                    let id = self.read_u16()? as usize;
                    let value = match self.program.constants.get(id).ok_or("constante inexistente")? {
                        Constant::Number(value) => Value::Number(*value),
                        Constant::Text(value) => Value::Text(value.clone()),
                    };
                    self.stack.push(value);
                }
                OpCode::True => self.stack.push(Value::Bool(true)),
                OpCode::False => self.stack.push(Value::Bool(false)),
                OpCode::Nil => self.stack.push(Value::Nil),
                OpCode::Add => self.binary(|a, b| match (a, b) {
                    (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                    (Value::Text(a), Value::Text(b)) => Ok(Value::Text(a + &b)),
                    _ => Err("soma exige dois números ou dois textos".into()),
                })?,
                OpCode::Subtract => self.numbers(|a, b| a - b)?,
                OpCode::Multiply => self.numbers(|a, b| a * b)?,
                OpCode::Divide => self.numbers(|a, b| a / b)?,
                OpCode::Equal => self.binary(|a, b| Ok(Value::Bool(a == b)))?,
                OpCode::Greater => self.compare(|a, b| a > b)?,
                OpCode::Less => self.compare(|a, b| a < b)?,
                OpCode::Not => { let value = self.pop()?; self.stack.push(Value::Bool(!truthy(&value))); }
                OpCode::And => self.binary(|a, b| Ok(Value::Bool(truthy(&a) && truthy(&b))))?,
                OpCode::Or => self.binary(|a, b| Ok(Value::Bool(truthy(&a) || truthy(&b))))?,
                OpCode::Negate => { let Value::Number(value) = self.pop()? else { return Err("negação exige número".into()) }; self.stack.push(Value::Number(-value)); }
                OpCode::Print => { let text = display(&self.pop()?); println!("{text}"); self.output.push(text); }
                OpCode::Pop => { self.pop()?; }
                OpCode::LoadGlobal => { let slot = self.read_u16()? as usize; self.stack.push(self.globals.get(slot).ok_or("global inválida")?.clone()); }
                OpCode::StoreGlobal => { let slot = self.read_u16()? as usize; self.globals[slot] = self.pop()?; }
                OpCode::LoadLocal => { let slot = self.read_u16()? as usize; let value = self.frame()?.locals.get(slot).ok_or("local inválida")?.clone(); self.stack.push(value); }
                OpCode::StoreLocal => { let slot = self.read_u16()? as usize; let value = self.pop()?; self.frame_mut()?.locals[slot] = value; }
                OpCode::JumpIfFalse => { let target = self.read_u32()? as usize; if !truthy(self.stack.last().ok_or("stack vazia")?) { self.frame_mut()?.ip = target; } self.pop()?; }
                OpCode::Jump => { let target = self.read_u32()? as usize; self.frame_mut()?.ip = target; }
                OpCode::Call => {
                    let function = self.read_u16()? as usize;
                    let argc = self.read_u8()? as usize;
                    let meta = self.program.functions.get(function).ok_or("função inválida")?;
                    if argc != meta.arity as usize { return Err("quantidade de argumentos incorreta".into()); }
                    let mut locals = vec![Value::Nil; meta.local_count as usize];
                    for slot in (0..argc).rev() { locals[slot] = self.pop()?; }
                    self.frames.push(Frame { function, ip: 0, locals });
                }
                OpCode::Return => {
                    let value = self.pop()?;
                    self.frames.pop();
                    if self.frames.is_empty() { return Ok(self.output); }
                    self.stack.push(value);
                }
                OpCode::Halt => return Ok(self.output),
            }
        }
    }

    fn frame(&self) -> Result<&Frame, String> { self.frames.last().ok_or("sem frame".into()) }
    fn frame_mut(&mut self) -> Result<&mut Frame, String> { self.frames.last_mut().ok_or("sem frame".into()) }
    fn read_u8(&mut self) -> Result<u8, String> {
        let frame = self.frame_mut()?;
        let function = frame.function;
        let ip = frame.ip;
        frame.ip += 1;
        self.program.functions[function].code.get(ip).copied().ok_or("fim inesperado".into())
    }
    fn read_u16(&mut self) -> Result<u16, String> { Ok(u16::from_le_bytes([self.read_u8()?, self.read_u8()?])) }
    fn read_u32(&mut self) -> Result<u32, String> { Ok(u32::from_le_bytes([self.read_u8()?, self.read_u8()?, self.read_u8()?, self.read_u8()?])) }
    fn pop(&mut self) -> Result<Value, String> { self.stack.pop().ok_or("stack vazia".into()) }
    fn binary(&mut self, operation: impl Fn(Value, Value) -> Result<Value, String>) -> Result<(), String> {
        let right = self.pop()?; let left = self.pop()?; self.stack.push(operation(left, right)?); Ok(())
    }
    fn numbers(&mut self, operation: impl Fn(f64, f64) -> f64) -> Result<(), String> {
        self.binary(|a, b| match (a, b) { (Value::Number(a), Value::Number(b)) => Ok(Value::Number(operation(a, b))), _ => Err("operação exige números".into()) })
    }
    fn compare(&mut self, operation: impl Fn(f64, f64) -> bool) -> Result<(), String> {
        self.binary(|a, b| match (a, b) { (Value::Number(a), Value::Number(b)) => Ok(Value::Bool(operation(a, b))), _ => Err("comparação exige números".into()) })
    }
}

fn truthy(value: &Value) -> bool { !matches!(value, Value::Bool(false) | Value::Nil) }
fn display(value: &Value) -> String {
    match value {
        Value::Number(value) if value.fract() == 0.0 => format!("{value:.0}"),
        Value::Number(value) => value.to_string(),
        Value::Text(value) => value.clone(),
        Value::Bool(value) => value.to_string(),
        Value::Nil => "nulo".into(),
    }
}
