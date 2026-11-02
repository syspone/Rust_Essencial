// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 13/09/2026 10:01
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: escopo e blocos como expressão — ver GUIA_RUST.md (seção 5)
// Dependências..: Rust
// =============================================================================
// Rode com: cargo run --example 03_escopo

fn main() {
    // ─── 1. Escopo ──────────────────────────────────────────────────────────
    println!("--- 1. Escopo ---");

    // Variável criada dentro de { } some ao fechar o bloco.
    {
        let interna = "só existe aqui dentro";
        println!("{}", interna);
    }
    // println!("{}", interna); // erro: `interna` não existe aqui fora

    // O bloco interno enxerga as variáveis de fora.
    let esc_ex = 30;
    {
        let esc_int = esc_ex + 20;
        println!("Escopo Interno: {}", esc_int);
    }   // Fim do bloco interno
    println!("Escopo Externo {}", esc_ex);

    // ─── 2. Bloco como expressão ────────────────────────────────────────────
    println!("\n--- 2. Bloco como expressão ---");

    // Um bloco também é uma expressão: a última linha (sem `;`) vira o valor.
    let dobro = {
        let base = 21;
        base * 2
    };
    println!("Dobro: {}", dobro);
}
