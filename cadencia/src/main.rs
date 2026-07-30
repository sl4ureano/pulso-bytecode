use std::{env, fs};
use cadencia::{encode, Compiler};
use pulso::{lexer::Lexer, parser::Parser};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let source_path = env::args().nth(1).ok_or("uso: cadencia arquivo.pulso [saida.pbc]")?;
    let output_path = env::args().nth(2).unwrap_or_else(|| "program.pbc".into());
    let source = fs::read_to_string(source_path)?;
    let tokens = Lexer::new(&source).scan()?;
    let ast = Parser::new(tokens).parse()?;
    let program = Compiler::compile(&ast)?;
    fs::write(&output_path, encode(&program))?;
    println!("bytecode salvo em {output_path}");
    Ok(())
}
