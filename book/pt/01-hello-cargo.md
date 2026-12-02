<!-- i18n: source=d3597609 status=draft -->

# Olá, Cargo

<div class="lede">

Neste capítulo você instala o Rust, executa o seu primeiro programa e conhece a ferramenta que vai
usar todos os dias. Você também vai quebrar o programa de propósito, para que a primeira mensagem de
erro que você vir seja amigável.

</div>

> **O que você vai aprender.**
>
> - Como instalar o Rust e conferir se ele funciona.
> - O que `fn main` e `println!` fazem.
> - Como `cargo new`, `cargo run` e `cargo check` se encaixam.
> - Como ler as primeiras linhas de um erro do compilador.

## Instale o Rust

O Rust é instalado com uma ferramenta pequena chamada `rustup`. Ela instala o compilador (`rustc`) e
a ferramenta de compilação (`cargo`), e depois os mantém atualizados.

No macOS, no Linux ou no Windows com WSL, execute isto em um terminal:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

No Windows sem WSL, baixe e execute o `rustup-init.exe` em
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). Ele pode pedir que você
instale primeiro as ferramentas de compilação C++ do Visual Studio. Siga as instruções dele.

Feche o terminal e abra um novo. Depois confira as duas ferramentas:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Saída**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Se você vir duas linhas de versão, está tudo pronto. Se vir “command not found” (“comando não
encontrado”), o terminal novo ainda não percebeu a instalação. Feche-o e abra outro.

Você também precisa de um editor de texto. O [Visual Studio Code](https://code.visualstudio.com/)
com a extensão *rust-analyzer* é uma boa opção gratuita. Ele sublinha os erros enquanto você digita.
Qualquer editor serve para este livro.

## Seu primeiro programa

> **Palpite primeiro.**
>
> Leia este programa. Ainda não o execute. O que você espera que ele imprima? Quantas linhas de
> saída?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Salve-o em um arquivo chamado `main.rs`. Depois compile e execute:

**Terminal**

``` bash
rustc main.rs
./main
```

No Windows, execute `main.exe` em vez de `./main`.

**Saída**

``` text
Hello, Rust!
This is my first program.
```

Duas linhas, uma para cada `println!`. Se você previu isso, já está lendo Rust corretamente. Veja o
que cada parte faz.

**`fn main() { ... }`** define uma *função* chamada `main`. Uma função é um bloco de código com
nome. Todo programa em Rust começa a executar pela `main`. As chaves `{ }` marcam onde o corpo da
função começa e termina.

**`println!("...")`** imprime um texto e depois passa para uma nova linha. O `!` é importante. Ele
indica que `println!` é uma *macro*, e não uma função comum. Por enquanto, pense em uma macro como
uma função que pode fazer coisas especiais. Esta aceita um texto com lacunas `{}`, que você vai usar
em breve.

**`;`** encerra uma instrução. Quase toda linha dentro de uma função termina com ponto e vírgula.

**A indentação** é de quatro espaços. O Rust não exige, mas todo mundo usa, e a ferramenta `rustfmt`
faz isso por você.

## O Cargo faz o resto

Executar o `rustc` à mão funciona para um arquivo só. Programas de verdade têm muitos arquivos e
usam bibliotecas de outras pessoas. Para isso, você usa o `cargo`. Ele é a ferramenta de compilação,
o gerenciador de pacotes e o executor de testes do Rust, tudo em um programa (Figura 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Figura 4. Do arquivo-fonte ao programa em execução. O rustc verifica o seu código antes de produzir qualquer coisa. Se as verificações passam, você ganha um programa. Se falham, você recebe mensagens e nenhum programa." />
<figcaption aria-hidden="true"><strong>Figura 4.</strong> Do arquivo-fonte ao programa em execução.
O rustc verifica o seu código antes de produzir qualquer coisa. Se as verificações passam, você
ganha um programa. Se falham, você recebe mensagens e nenhum programa.</figcaption>
</figure>

Crie um projeto novo:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Saída**

``` text
    Creating binary (application) `hello` package
```

O Cargo criou uma pasta com esta estrutura:

``` text
hello/
├── Cargo.toml     o nome, a versão e as bibliotecas do projeto
└── src/
    └── main.rs    o seu código; ele já imprime "Hello, world!"
```

Agora execute:

**Terminal**

``` bash
cargo run
```

**Saída**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

O Cargo compilou o código, colocou o programa em uma pasta chamada `target` e o executou. O caminho
depois de `Compiling` vai ser o da sua própria pasta. Você vai usar três comandos o tempo todo:

| Comando                 | O que faz                                                                                | Quando usar                                                    |
|-------------------------|------------------------------------------------------------------------------------------|----------------------------------------------------------------|
| `cargo run`             | Compila e depois executa.                                                                | Para ver o seu programa funcionando.                           |
| `cargo check`           | Verifica o código, mas não gera um programa.                                             | Enquanto você escreve. É bem mais rápido.                      |
| `cargo build --release` | Gera, em `target/release`, um programa que demora mais para compilar e roda mais rápido. | Quando você quer compartilhar ou medir o tempo de um programa. |

> **Dica.**
>
> Pegue o hábito de executar `cargo check` a cada poucas linhas. O compilador responde em um
> instante, enquanto a mudança ainda está fresca na sua cabeça.

> **Vem de outra linguagem?.**
>
> - **Python e JavaScript:** o Rust é compilado *antecipadamente*. Você compila primeiro e depois
>   executa o resultado. Não há um laço de ler e avaliar, mas o `cargo check` dá uma resposta rápida
>   parecida.
> - **Java e C#:** não existe máquina virtual. Seu programa é código de máquina nativo.
> - **C e C++:** o `cargo` substitui de uma vez o `make`, o `cmake` e um gerenciador de pacotes. O
>   Rust não tem arquivos de cabeçalho.

## Seu primeiro erro

O compilador do Rust é rigoroso. No começo isso incomoda. Depois de uma semana, é como ter um amigo
atento lendo por cima do seu ombro. Vamos conhecê-lo.

> **Palpite primeiro.**
>
> Aqui está um programa com um erro. Onde você acha que está o erro? O que você acha que o
> compilador vai dizer?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Execute `cargo run` ou `cargo check`. Você recebe isto:

**O que o compilador diz**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Leia um erro de cima para baixo. Todo erro do Rust tem as mesmas quatro partes:

1.  **Um título.** `error: expected ';', found 'println'`. Ele diz o que deu errado.
2.  **Um lugar.** `--> src/main.rs:2:20` significa o arquivo `src/main.rs`, linha 2, coluna 20.
3.  **O código, com marcas embaixo.** O `^` aponta o ponto exato. Aqui ele fica logo depois de
    `println!("one")`, onde deveria haver um ponto e vírgula.
4.  **Uma sugestão.** `help: add ';' here`. O compilador muitas vezes diz como corrigir.

Corrija acrescentando o ponto e vírgula. Pronto. A habilidade não é evitar erros. A habilidade é ler
a primeira linha, achar o lugar e olhar o que as marcas dizem. Vamos praticar isso em todos os
capítulos.

## Experimente

> **Experimente.**
>
> 1.  Mude o texto do primeiro `println!` e execute de novo.
> 2.  Acrescente uma terceira linha que imprima o seu nome.
> 3.  Apague de propósito uma das aspas de fechamento `"` e execute `cargo check`. Leia o erro. Ele
>     é tão claro quanto o do ponto e vírgula?
> 4.  Apague o `!` depois de um dos `println`. O que o compilador sugere?

## Crie

> **Crie.**
>
> Escreva um programa que imprima um cartão de três linhas:
>
> ``` text
> Nome: <o seu nome>
> Aprendendo: Rust
> Porque: <um motivo>
> ```
>
> Comece com `cargo new card`. Você só precisa de `println!`. Se não compilar, leia a primeira linha
> do erro e olhe o número da linha.

## Teste-se

> **Teste-se.**
>
> 1.  Qual é a diferença entre `rustc` e `cargo`?
> 2.  Qual comando verifica o seu código rapidamente, sem gerar um programa?
> 3.  O que o `!` em `println!` diz a você?
> 4.  Um erro do compilador termina com `--> src/main.rs:7:5`. O que significam o `7` e o `5`?
> 5.  Por que o Rust se recusa a compilar um programa que tem um erro, mesmo pequeno?
>
> [As respostas estão no final do livro.](answers.md#answers-01-hello-cargo)

> **Resumo.**
>
> - O `rustup` instala o Rust. O `cargo new` cria um projeto. O `cargo run` o executa.
> - Todo programa começa em `fn main`. O `println!` imprime uma linha.
> - O `cargo check` é o jeito rápido de perguntar ao compilador o que ele acha.
> - Um erro do compilador tem um título, um lugar, código marcado e, muitas vezes, uma correção.
>   Leia de cima para baixo.
