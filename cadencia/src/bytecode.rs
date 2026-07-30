pub const MAGIC: &[u8; 4] = b"PBC1";
pub const VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq)]
pub enum Constant {
    Number(f64),
    Text(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Function {
    pub name: String,
    pub arity: u16,
    pub local_count: u16,
    pub code: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub constants: Vec<Constant>,
    pub globals: u16,
    pub functions: Vec<Function>,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OpCode {
    Constant = 1,
    True = 2,
    False = 3,
    Nil = 4,
    Add = 5,
    Subtract = 6,
    Multiply = 7,
    Divide = 8,
    Equal = 9,
    Greater = 10,
    Less = 11,
    Not = 12,
    Negate = 13,
    Print = 14,
    Pop = 15,
    LoadGlobal = 16,
    StoreGlobal = 17,
    LoadLocal = 18,
    StoreLocal = 19,
    JumpIfFalse = 20,
    Jump = 21,
    Call = 22,
    Return = 23,
    And = 24,
    Or = 25,
    Halt = 26,
}

impl TryFrom<u8> for OpCode {
    type Error = String;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        use OpCode::*;
        Ok(match value {
            1 => Constant, 2 => True, 3 => False, 4 => Nil, 5 => Add,
            6 => Subtract, 7 => Multiply, 8 => Divide, 9 => Equal,
            10 => Greater, 11 => Less, 12 => Not, 13 => Negate,
            14 => Print, 15 => Pop, 16 => LoadGlobal, 17 => StoreGlobal,
            18 => LoadLocal, 19 => StoreLocal, 20 => JumpIfFalse,
            21 => Jump, 22 => Call, 23 => Return, 24 => And, 25 => Or, 26 => Halt,
            other => return Err(format!("opcode desconhecido: {other}")),
        })
    }
}
