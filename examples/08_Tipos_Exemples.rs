// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 01/11/2026
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Exemplos dos principais tipos de dados em Rust
// Dependências..: Rust
// =============================================================================

use std::mem::size_of;

// --------- Tipos criados por voçê ----------
struct Produto {
    nome: String,
    preco: f64,
    em_estoque: bool,
}

enum Status{
    Ativo,
    Inativo,
    Bloqueado {motivo: String},                     // Uma variavel pode carregar dados
}

fn descrever(status: &Status) -> String{
    match status  {
        Status::Ativo => String::from("Ativo"),
        Status::Inativo => String::from("Inativo"),
        Status::Bloqueado {motivo} => format!("bloqueado: {}", motivo),
    }
}




fn main() {

}