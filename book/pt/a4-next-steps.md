<!-- i18n: source=8bdb175a status=draft -->

# Para onde ir agora

<div class="lede">

Você já tem o essencial do Rust. Esta página lista o que deixamos de fora de propósito, na ordem em
que a maioria das pessoas o encontra, e onde aprender cada parte.

</div>

## O que este livro deixou de fora

| Assunto                        | O que é                                                                                        | Quando você vai precisar                                             |
|--------------------------------|------------------------------------------------------------------------------------------------|----------------------------------------------------------------------|
| **Tempos de vida, em detalhe** | Structs que guardam referências, e mais de um `'a`.                                            | Quando uma struct precisa pegar emprestado em vez de ser dona.       |
| **Ponteiros inteligentes**     | `Box<T>`, `Rc<T>`, `RefCell<T>`: maneiras extras de ser dono de valores e de compartilhá-los.  | Para árvores, grafos e estado compartilhado.                         |
| **Objetos de trait**           | `Box<dyn Trait>`: escolher o tipo em tempo de execução.                                        | Uma lista de tipos diferentes que compartilham um trait.             |
| **Threads**                    | `std::thread`, canais, `Arc`, `Mutex`.                                                         | Fazer várias coisas ao mesmo tempo em uma máquina.                   |
| **Async**                      | `async` / `await` e um runtime como o Tokio.                                                   | Servidores de rede e muitas tarefas em espera.                       |
| **Macros que você escreve**    | `macro_rules!` e macros procedurais.                                                           | Eliminar código repetido que funções não resolvem.                   |
| **`unsafe`**                   | Código em que *você* promete o que o compilador não consegue verificar.                        | Conversar com bibliotecas em C e fazer trabalho raro de baixo nível. |
| **Bibliotecas de erros**       | `thiserror`, `anyhow`.                                                                         | Programas maiores com muitos tipos de erro.                          |
| **Crates úteis**               | `serde` (ler e escrever dados), `clap` (opções de linha de comando), `reqwest` (HTTP), `rand`. | A maioria dos projetos reais.                                        |

Nenhum destes assuntos exige mais do que você sabe agora para *começar*. São os próximos temas de
sempre, e você pode estudá-los na ordem que os seus projetos pedirem.

## Levando um app existente para o Rust

Se você já tem um app em TypeScript, JavaScript, Python, C, Go, Ruby ou Java e quer levá-lo para o
Rust, é para isso que existe o [Rust Anything](https://rustanything.ai). Ele planeja quais partes
portar primeiro, registra o que o original faz e confere que cada parte em Rust dá as mesmas
respostas antes de você trocar. Este livro ensina a linguagem. O Rust Anything ajuda você a
aplicá-la a uma base de código de verdade. O artigo que mencionamos em *Leia isto primeiro* descreve
a mesma ideia em uma escala bem maior: manter o antigo e o novo lado a lado e provar que são iguais.

## Livros e cursos

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, o livro oficial, muitas
  vezes chamado de “o livro”. Lemos o texto oficial enquanto escrevíamos este, e ele trata de tempos
  de vida, ponteiros inteligentes e threads em profundidade.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. O mesmo livro, com
  questionários interativos e diagramas extras de posse. A pesquisa por trás dele é descrita no
  [Apêndice E](a5-about.md). (Não conseguimos abrir este site enquanto escrevíamos, então indicamos
  o link sem tê-lo lido.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Exemplos curtos e executáveis
  de cada recurso.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Pequenos programas quebrados que você
  conserta, o que é um excelente treino para ler erros do compilador.
- **[A documentação da biblioteca padrão](https://doc.rust-lang.org/std/)**. Aprenda a lê-la cedo.
  Todo tipo e todo método estão lá, com exemplos.
- **[docs.rs](https://docs.rs)**. A documentação de todos os crates do crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Tudo sobre o `Cargo.toml` e os comandos.
- **[The Rust Playground](https://play.rust-lang.org)**. Execute um trecho no navegador, sem
  instalar nada.

## Ideias de projetos

Faça algo pequeno toda semana. Um projeto é o melhor professor, e cada um destes usa só o que você
já sabe:

1.  **Uma lista de tarefas** que salva as tarefas em um arquivo. (Structs, `Vec`, arquivos,
    `Result`.)
2.  **Um conversor de unidades** com várias unidades. (Enums, `match`, funções.)
3.  **Um jogo de adivinhação** que sorteia um número. (Um crate para números aleatórios, laços,
    entrada.)
4.  **Um resumidor de logs** que conta as linhas de erro por tipo. (`HashMap`, iteradores,
    arquivos.)
5.  **Um banco minúsculo** com contas e transferências. (Structs, `Result`, testes.)

## Maneiras de continuar aprendendo

- **Leia o Rust de outras pessoas.** Escolha um crate pequeno no [docs.rs](https://docs.rs), clique
  em *source* e leia.
- **Execute sempre o `cargo clippy`.** As sugestões dele ensinam as expressões idiomáticas da
  linguagem.
- **Volte aos [capítulos 4](04-ownership.md) e [5](05-borrowing.md) daqui a um mês.** Você vai se
  surpreender com o quanto estão mais claros.
- **Escreva os testes primeiro** para os bugs que encontrar.
- **Peça ajuda com um exemplo pequeno.** Reduza o seu problema até que o erro do compilador seja a
  única coisa que sobrou ([Apêndice A](a1-reading-errors.md)) e então poste-o com a mensagem
  completa.

Você não precisa saber tudo para escrever Rust útil. Você precisa ser capaz de ler o erro, e agora
você é.
