// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 23/11/2026 22:16
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: casting com `as` — ver GUIA_RUST.md
// Dependências..: Rust
// =============================================================================

fn main() {
    // 1°. Exemplo: inteiro para float
    let inteiro = 10;
    let int_to_float: f32 = inteiro as f32;

    // 2°. Exemplo: float para inteiro (a parte decimal é descartada)
    let float: f64 = 2.5;
    let float_to_int: i32 = float as i32;

    println!("Valor da variável inteiro: {}", inteiro);
    println!("Valor da variável int_to_float: {}", int_to_float);

    println!("Valor da variável float: {}", float);
    println!("Valor da variável float_to_int: {}", float_to_int);
}
