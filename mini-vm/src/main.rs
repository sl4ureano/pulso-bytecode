use std::{env, fs};
use cadencia::decode;
use mini_vm::Vm;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args().nth(1).ok_or("uso: mini-vm program.pbc")?;
    let bytes = fs::read(path)?;
    let program = decode(&bytes)?;
    Vm::new(program).run()?;
    Ok(())
}
