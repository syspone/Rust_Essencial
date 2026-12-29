<div align="center">

# 🦀 Curso de Rust — do Zero ao Ownership

**Meu caderno de estudos de Rust: uma aula, um exemplo executável, um capítulo no guia.**

![Rust](https://img.shields.io/badge/Rust-1.98-orange?logo=rust)
![Edition](https://img.shields.io/badge/edition-2024-blue)
![IDE](https://img.shields.io/badge/IDE-RustRover-black?logo=jetbrains)
![Aulas](https://img.shields.io/badge/aulas-8-green)
![Status](https://img.shields.io/badge/status-em%20andamento-yellow)

</div>

---

## 📌 Sobre o repositório

Este projeto acompanha o meu curso de Rust. A ideia é simples:

- **`examples/`** guarda o código de cada aula — cada arquivo é um programa
  independente, pronto para rodar.
- **[`GUIA_RUST.md`](GUIA_RUST.md)** é o material de consulta: toda explicação,
  tabela comparativa e pegadinha do compilador fica lá, organizada por capítulo.
- **Este README** é o mapa: mostra onde estou na trilha e como navegar.

> 💡 **Regra da casa:** cada exemplo abre com o cabeçalho padrão (autor, data, versão e
> a descrição `Aula: <tema> — ver GUIA_RUST.md`). A teoria mora no guia, não em
> comentários espalhados pelo código.

---

## 🚀 Começando

Pré-requisito: [rustup](https://rustup.rs) instalado.

```bash
# rodar uma aula específica
cargo run --example 03_escopo

# compilar todos os exemplos de uma vez (bom para checar se nada quebrou)
cargo build --examples
```

O nome no comando é o nome do arquivo em `examples/` **sem** o `.rs`.

No **RustRover**, basta abrir o arquivo do exemplo e clicar no ▶️ ao lado do `fn main()`.

---

## 🗺️ Trilha do curso

| # | Aula | Exemplo | Guia | Status |
|:-:|---|---|---|:-:|
| 01 | Variáveis e shadowing | [`01_variaveis.rs`](examples/01_variaveis.rs) | caps. [2](GUIA_RUST.md#2-variáveis), [3](GUIA_RUST.md#3-shadowing) | ✅ |
| 02 | Constantes e estáticos (`const` e `static`) | [`02_constantes.rs`](examples/02_constantes.rs) | cap. [4](GUIA_RUST.md#4-constantes-e-estáticos) | ✅ |
| 03 | Escopo e blocos como expressão | [`03_escopo.rs`](examples/03_escopo.rs) | cap. [5](GUIA_RUST.md#5-escopo) | ✅ |
| 04 | Tipos escalares, inteiros e overflow | [`04_tipos.rs`](examples/04_tipos.rs) | cap. [8](GUIA_RUST.md#8-tipos-escalares-e-compostos) | ✅ |
| 05 | Controle de fluxo (`if`, `loop`, `while`, `for`) | [`05_controle_fluxo.rs`](examples/05_controle_fluxo.rs) | — | 🚧 |
| 06 | Casting com `as` | [`06_casting.rs`](examples/06_casting.rs) | cap. [12](GUIA_RUST.md#12-casting-com-as) | ✅ |
| 07 | Tuplas e destructuring | [`07_Destructuring.rs`](examples/07_Destructuring.rs) | cap. [9](GUIA_RUST.md#9-tuplas-e-destructuring) | ✅ |
| 08 | Arrays, slices e matrizes | [`08_arrays.rs`](examples/08_arrays.rs) | cap. [10](GUIA_RUST.md#10-arrays) | ✅ |
| 09 | Ownership e borrowing | [`09_OwnershipBorrowing.rs`](examples/09_OwnershipBorrowing.rs) | cap. [11](GUIA_RUST.md#11-ownership-e-borrowing) | ✅ |

Capítulos transversais do guia: [como rodar](GUIA_RUST.md#1-como-rodar-os-exemplos) ·
[convenção de nomes](GUIA_RUST.md#6-convenção-de-nomes) ·
[saída no terminal](GUIA_RUST.md#7-saída-no-terminal)

### 🔭 Próximas paradas

- [x] Ownership, move e `Copy`
- [x] Referências `&` e `&mut` — as regras do borrow checker
- [x] Casting entre tipos numéricos com `as`
- [ ] Funções e retorno de valores
- [ ] Controle de fluxo: `if`, `loop`, `while`, `for`
- [ ] `String` × `&str`
- [ ] Structs e métodos
- [ ] Enums, `Option` e `match`
- [ ] Tratamento de erros com `Result` e `?`
- [ ] Coleções: `Vec`, `HashMap`
- [ ] Traits e generics
- [ ] Lifetimes

---

## 📂 Estrutura

```
Curso/
├── Cargo.toml          # pacote "Curso", edition 2024, sem dependências
├── GUIA_RUST.md        # 📖 teoria e referência, um capítulo por tema
├── README.md           # 🗺️ você está aqui
├── src/
│   └── main.rs         # binário padrão (Hello, world!)
└── examples/           # 🧪 uma aula por arquivo, cada um com seu main()
    ├── 01_variaveis.rs
    ├── 02_constantes.rs
    ├── 03_escopo.rs
    ├── 04_tipos.rs
    ├── 05_controle_fluxo.rs
    ├── 06_casting.rs
    ├── 07_Destructuring.rs
    ├── 08_arrays.rs
    └── 09_OwnershipBorrowing.rs
```

---

## ✍️ Como adicionar uma nova aula

1. Crie `examples/NN_tema.rs` (nome em minúsculas, com `_`) e copie o cabeçalho
   padrão de um exemplo existente, trocando a data e a descrição:

   ```rust
   // Descrição.....: Aula: <tema> — ver GUIA_RUST.md
   ```

2. Escreva o capítulo novo **no final** do [`GUIA_RUST.md`](GUIA_RUST.md) e
   atualize o índice e a tabela de exemplos de lá.
3. Adicione a linha na [trilha](#️-trilha-do-curso) acima e marque o item em
   _Próximas paradas_.
4. Confira que tudo compila: `cargo build --examples`.

---

## 🧠 Lembretes que o compilador já me ensinou

| Situação | O que o `rustc` diz | Saída |
|---|---|---|
| Reatribuir `let` sem `mut` | `cannot assign twice to immutable variable` | `let mut` ou shadowing |
| Usar variável fora do bloco | `cannot find value in this scope` | declarar no escopo externo |
| Índice literal fora do array | `this operation will panic at runtime` | `.get(i)` → `Option` |
| Usar `String` depois de mover | `borrow of moved value` | `&` para emprestar ou `.clone()` |
| `u8` passando de 255 | `panic` em debug | `checked_`, `wrapping_`, `saturating_` |

---

## 📚 Referências

- [The Rust Programming Language](https://doc.rust-lang.org/book/) — "o livro"
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings) — exercícios curtos
- [Documentação da std](https://doc.rust-lang.org/std/)
- [Rust Playground](https://play.rust-lang.org/) — testar código sem abrir o projeto

---

<div align="center">

Feito com 🦀 e muitas brigas com o borrow checker por **[syspone](https://github.com/syspone)**

</div>
