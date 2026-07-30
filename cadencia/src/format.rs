use crate::bytecode::{Constant, Function, Program, MAGIC, VERSION};

fn put_u16(out: &mut Vec<u8>, value: u16) { out.extend(value.to_le_bytes()); }
fn put_u32(out: &mut Vec<u8>, value: u32) { out.extend(value.to_le_bytes()); }
fn put_text(out: &mut Vec<u8>, text: &str) {
    put_u32(out, text.len() as u32);
    out.extend(text.as_bytes());
}

pub fn encode(program: &Program) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend(MAGIC);
    put_u16(&mut out, VERSION);
    put_u16(&mut out, program.globals);
    put_u32(&mut out, program.constants.len() as u32);
    for constant in &program.constants {
        match constant {
            Constant::Number(value) => { out.push(1); out.extend(value.to_le_bytes()); }
            Constant::Text(value) => { out.push(2); put_text(&mut out, value); }
        }
    }
    put_u16(&mut out, program.functions.len() as u16);
    for function in &program.functions {
        put_text(&mut out, &function.name);
        put_u16(&mut out, function.arity);
        put_u16(&mut out, function.local_count);
        put_u32(&mut out, function.code.len() as u32);
        out.extend(&function.code);
    }
    out
}

struct Reader<'a> { bytes: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.at.checked_add(n).ok_or("tamanho inválido")?;
        let value = self.bytes.get(self.at..end).ok_or("arquivo PBC truncado")?;
        self.at = end; Ok(value)
    }
    fn u16(&mut self) -> Result<u16, String> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }
    fn u32(&mut self) -> Result<u32, String> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }
    fn text(&mut self) -> Result<String, String> {
        let len = self.u32()? as usize;
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| "texto UTF-8 inválido".into())
    }
}

pub fn decode(bytes: &[u8]) -> Result<Program, String> {
    let mut r = Reader { bytes, at: 0 };
    if r.take(4)? != MAGIC { return Err("magic bytes não são PBC1".into()); }
    if r.u16()? != VERSION { return Err("versão PBC incompatível".into()); }
    let globals = r.u16()?;
    let mut constants = Vec::new();
    for _ in 0..r.u32()? {
        constants.push(match r.take(1)?[0] {
            1 => Constant::Number(f64::from_le_bytes(r.take(8)?.try_into().unwrap())),
            2 => Constant::Text(r.text()?),
            tag => return Err(format!("constante desconhecida: {tag}")),
        });
    }
    let mut functions = Vec::new();
    for _ in 0..r.u16()? {
        let name = r.text()?;
        let arity = r.u16()?;
        let local_count = r.u16()?;
        let code_len = r.u32()? as usize;
        functions.push(Function { name, arity, local_count, code: r.take(code_len)?.to_vec() });
    }
    if r.at != bytes.len() { return Err("bytes extras após o programa".into()); }
    Ok(Program { constants, globals, functions })
}
