// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 02/11/2026
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: constantes e estáticos — ver GUIA_RUST.md (seção 4)
// Dependências..: Rust
// =============================================================================
// Rode com: cargo run --example 02_constantes

// ─── Globais: declaradas fora de qualquer função ────────────────────────────
// Tipo obrigatório e nome em SCREAMING_SNAKE_CASE.
const PI: f64 = 3.14159; // const: copiada em cada lugar onde é usada
const MAX_ALUNOS: usize = 40;

static TOTAL: i32 = 30; // static: um único endereço fixo na memória
static NOME_CURSO: &str = "Rust do Zero";

fn main() {
    // ─── 1. Constantes e estáticos ──────────────────────────────────────────
    println!("--- 1. Constantes e estáticos ---");

    // Globais (declaradas no topo do arquivo).
    println!("Curso: {}  |  Total: {}", NOME_CURSO, TOTAL);
    println!("PI: {}  |  Máximo de alunos: {}", PI, MAX_ALUNOS);

    // const local: só existe dentro desta função.
    const DESCONTO: f64 = 0.10;
    let preco = 100.0;
    let preco_final = preco * (1.0 - DESCONTO);
    println!("Preço final: {}", preco_final);

    // let × const
    let nome = "code"; // let: tipo inferido, snake_case
    const MEU_PASSARALHO: &str = "xibata"; // const: tipo obrigatório, SCREAMING_SNAKE_CASE
    println!("Nome: {}", nome);

    // A const é copiada em cada uso: as duas linhas geram o mesmo código no binário.
    println!("Nome da Empresa: {}", MEU_PASSARALHO);
    println!("Nome da Empresa: {}", "xibata");
}
