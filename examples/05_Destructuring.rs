// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 13/09/2026 10:01
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: destructuring de tuplas — ver GUIA_RUST.md
// Dependências..: Rust
// =============================================================================
// Rode com: cargo run --example 05_Destructuring

fn main() {
    // tupla
    let mut numbers = (1, 2, 3);            // mut permite alterar os campos depois
    numbers.0 = 50;                         // muta o campo 0, não redeclara a tupla
    println!("{:?}", numbers);

    let (a, b, c) = numbers;
    println!("a: {}, b: {}, c: {}", a, b, c);
}