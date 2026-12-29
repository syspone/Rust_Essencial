// =============================================================================
// Autor.........: Cristian Matias de Souza
// Cargo/Nível...: Analista de Dados (N3)
// Empresa.......: syspone
// Criado em.....: 19/12/2026 22:33
// Versão........: 1.0
// -----------------------------------------------------------------------------
// Descrição.....: Fundamentos/Variaveis
// Dependências..: Rust
// =============================================================================

fn main() {
    // ═════════════ PARTE A: exemplos (leia e rode) ═════════════
    // O valor não muda depois de criado.
    println!("==== Variável imutável: ====");
    let nome = "Cristian";
    println!("Nome: {nome}");

    // Com 'mut', o valor pode mudar.
    println!("\n==== Variável mutável: =====");
    let mut pontos = 10;
    pontos = pontos + 5;
    println!("Pontos: {pontos}");

    // Você escreve o tipo em vez de deixar o compilador adivinhar.
    println!("\n==== Tipo Explicito: ====");
    let preco = 9.90;
    let em_estoque: bool = false;
    println!("Preço: R$ {preco:.2} Em estoque:{em_estoque}");

    // Um novo 'let' com o mesmo nome cria outra variável.
    println!("\n==== Shadowing ====");
    let numero = 5;
    let numero = numero * 10;
    println!("Numero: {numero}");

    // De texto (&str) para número (usize).
    println!("\n==== Shadowing trocando o tipo ====");
    let espaco = "     ";
    let espaco = espaco.len();
    println!("Espaco: {espaco}");

    // Contas não entram nas chaves: calcule antes ou use {} com o valor depois.
    println!("\n===== Contas na saída: ======");
    let dobro = pontos * 2;
    println!("Dobro: {dobro}");
    println!("Triplo:{}", pontos * 3);


    // ═════════════ PARTE B: exercícios (escreva você) ═════════════
    // Escreva cada resposta logo abaixo do cabeçalho e rode de novo.
    // Em todas as saídas, use o nome da variável dentro das chaves: {variavel}.

    // B1. Crie uma variável imutável 'cidade' com o nome da sua cidade.
    //     Saída esperada: Cidade: <sua cidade>
    println!("\n===== B1. Cidade: ======");

    // B2. Crie 'copos' começando em 0. Some 1 três vezes, um 'copos += 1' por linha.
    //     Saída esperada: Copos: 3
    println!("\n===== B2. Copos: ======");

    // B3. Crie, com o tipo escrito: 'idade' (u8), 'peso' (f32) e 'inicial' (char).
    //     Imprima as três numa linha só, com o peso em 1 casa decimal ({peso:.1}).
    //     Dica: char usa aspas simples ('C'); texto usa aspas duplas ("C").
    println!("\n===== B3. Tipos explícitos: ======");

    // B4. Provoque um erro de propósito:
    //     let fruta = "maçã";
    //     fruta = "banana";
    //     Rode, leia a mensagem do compilador (erro E0384) e corrija com 'mut'.
    println!("\n===== B4. Fruta: ======");

    // B5. Shadowing: crie 'distancia' = 3 (em km). Sombreie para metros (× 1000).
    //     Saída esperada: Distância: 3000 metros
    println!("\n===== B5. Distância: ======");

    // B6. Shadowing trocando o tipo: crie 'ano' = "2026" (texto).
    //     Sombreie convertendo para i32 com .parse().unwrap() e some 1.
    //     Saída esperada: Próximo ano: 2027
    println!("\n===== B6. Ano: ======");

    // B7. Desafio: por que isto NÃO compila, mas o B6 compila?
    //     let mut texto = "abc";
    //     texto = texto.len();
    //     Rode, leia o erro (E0308) e responda num comentário com suas palavras.
    println!("\n===== B7. Desafio mut × shadowing: ======");

    // B8. Teste: escreva println!("Soma: {pontos + 1}"); e leia o erro.
    //     Depois corrija do jeito mostrado em "Contas na saída".
    println!("\n===== B8. Conta dentro das chaves: ======");
}
