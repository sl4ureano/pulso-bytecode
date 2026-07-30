# Pulso Bytecode

Continuação direta do projeto Pulso. O lexer, os tokens, o parser e a AST vêm do
projeto `https://github.com/sl4ureano/pulso`. A **Cadência** transforma a AST em um arquivo PBC1 e o `mini-vm` executa esse arquivo.

```bash
cargo run -p cadencia -- examples/programa.pulso program.pbc
cargo run -p mini-vm -- program.pbc
```
