// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 13/09/2026 10:01
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Aula: ownership e borrowing — ver GUIA_RUST.md
// Dependências..: Rust
// =============================================================================

fn main() {
    {
        println!("--- 1. 🏠 Ownership (posse) ---");

        let nome = String::from("Cristian"); // `nome` passa a ser dono da String
        println!("{nome}");
    } // aqui `nome` sai do escopo e a String é apagada da memória

    // println!("{nome}"); // ❌ erro: `nome` não existe mais aqui

    // ******** Exemplo 2: A posse se move (move)
    println!("--- 2. Posse se (move) ---");
    let a = String::from("Cristian");
    let b = a;
    println!("{b}"); //
    // println!("{a}"); // ❌ erro: "value borrowed here after move"

    // ******** Exemplo 3: Passar para uma função também move
    println!("--- 3. Função também move ---");
    let s = String::from("olá");
    imprimir(s); // a posse de `s` foi para a função
    // println!("{s}"); // ❌ erro: `s` já não é dona de nada
}

// Função auxiliar do Exemplo 3: recebe a POSSE da String
fn imprimir(texto: String) {
    println!("{texto}");
} // `texto` é apagado aqui, junto com a String
