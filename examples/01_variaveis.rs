// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 13/09/2026 10:01
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: variáveis e shadowing — ver GUIA_RUST.md (seções 2 e 3)
// Dependências..: Rust
// =============================================================================
// Rode com: cargo run --example 01_variaveis

fn main() {
    // ─── 1. Variáveis (let) ─────────────────────────────────────────────────
    println!("--- 1. Variáveis ---");

    // Imutável por padrão; o compilador infere o tipo (aqui, i32).
    let idade = 25;
    println!("Idade: {}", idade);

    // ********** idade = 26; // erro de compilação: não dá para reatribuir sem `mut`

    // Com `mut` o valor pode mudar.
    let mut contador = 0;
    contador += 1;
    contador += 1;
    println!("Contador: {}", contador);

    // Tipo explícito (anotação opcional em `let`).
    let altura: f32 = 1.75;
    let ativo: bool = true;
    let letra: char = 'R';
    let saudacao: &str = "Olá";
    println!("Altura: {}  Ativo: {}  Letra: {}  Saudação: {}", altura, ativo, letra, saudacao);

    // Tipo pelo sufixo do número; `_` só separa os milhares para leitura.
    let grande = 1_000_000u64;
    let pequeno = 200u8;
    println!("Grande: {}  Pequeno: {}", grande, pequeno);

    // Declarar agora e atribuir uma única vez depois (continua imutável).
    // O literal 1_000 não cabe em u8 (máximo 255), que é o tipo de `pequeno`; por isso foi reduzido para 100.
    let resultado: i32;
    if pequeno > 100 {
        resultado = 1;
    } else {
        resultado = 0;
    }
    println!("Resultado: {}", resultado);

    // Prefixo `_` avisa ao compilador que não usar a variável é intencional.
    let _nao_usada = 99;

    // ─── 2. Shadowing ───────────────────────────────────────────────────────
    println!("\n--- 2. Shadowing ---");

    // Um novo `let` com o mesmo nome cria outra variável — pode até mudar o tipo.
    let valor = "42"; // &str
    let valor: i32 = valor.parse().unwrap(); // i32
    let valor = valor * 2;
    println!("Valor: {}", valor);
}
