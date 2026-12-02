<!-- i18n: source=611137c1 status=draft -->

# Módulos, crates e testes

<div class="lede">

Um programa com um único arquivo e cinquenta funções é difícil de ler. Este capítulo mostra como
dividir o código em módulos e arquivos, como usar bibliotecas de outras pessoas e como escrever
testes para você poder mudar o código sem medo.

</div>

> **O que você vai aprender.**
>
> - Como `mod`, `pub` e `use` organizam o código.
> - Como dividir um programa em vários arquivos.
> - Como adicionar uma biblioteca (um *crate*) com `cargo add`.
> - Como escrever e executar testes com `cargo test`.

## Palavras que você vai ouvir

- Um **pacote** (package) é o que o `cargo new` cria: uma pasta com um `Cargo.toml`.
- Um **crate** é uma unidade de compilação: ou um programa (um *crate binário*, que começa em
  `src/main.rs`) ou uma biblioteca (um *crate de biblioteca*, que começa em `src/lib.rs`). Um pacote
  contém um ou mais crates.
- Um **módulo** (module) é um grupo de código com nome dentro de um crate.

## Módulos

Um módulo agrupa itens relacionados e decide quais deles ficam visíveis do lado de fora. Você
escreve um com `mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Saída**

``` text
planted beans
carrot
```

Os módulos formam uma árvore (Figura 16). Você caminha por ela com `::`, como pelas pastas de um
caminho de arquivo.

<figure>
<img src="figures/module-tree.svg"
alt="Figura 16. Um crate é uma árvore de módulos. O próprio crate é a raiz. Um caminho como crate::kitchen::cook dá nome a uma função descendo pela árvore." />
<figcaption aria-hidden="true"><strong>Figura 16.</strong> Um crate é uma árvore de módulos. O
próprio crate é a raiz. Um caminho como crate::kitchen::cook dá nome a uma função descendo pela
árvore.</figcaption>
</figure>

### Os itens são privados por padrão

> **Palpite primeiro.**
>
> `plant` está escrita sem `pub`. `main` fica fora do módulo `garden` e a chama. Isso compila?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**O que o compilador diz**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Os itens dentro de um módulo são privados: o código de fora não consegue alcançá-los. Acrescente
`pub` para compartilhar um. Esse é um bom padrão. Um módulo pode manter seus auxiliares escondidos e
mostrar ao resto do programa só um conjunto pequeno e arrumado de funções.

### Nomes mais curtos com use

Escrever caminhos longos cansa. O `use` traz um nome para o escopo:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Saída**

``` text
27
16
```

Você já usou `use` com `std::collections::HashMap`. Dentro de um módulo, `super::` significa “o
módulo acima de mim”, e `crate::` significa “a raiz deste crate”.

## Dividindo em arquivos

Quando um módulo cresce, dê a ele um arquivo próprio. Coloque o código em `src/garden.rs` e, em
`src/main.rs`, escreva `mod garden;` com ponto e vírgula no lugar das chaves. O Rust carrega o
arquivo para você.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      tem a linha  mod garden;
    └── garden.rs    guarda o código do módulo garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

O código é exatamente o que era dentro de `mod garden { ... }`, só que movido. As chaves viram o
arquivo, e `garden::plant` continua funcionando.

## Usando uma biblioteca

As bibliotecas do Rust se chamam crates e são compartilhadas em [crates.io](https://crates.io). Você
adiciona uma com `cargo add`. Como exemplo, vamos usar o `itertools`, uma biblioteca de métodos
extras para iteradores.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

O Cargo edita o `Cargo.toml` para você:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

O número da versão pode ser mais novo quando você ler isto, e tudo bem. Agora use a biblioteca em
`src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Saída**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

O Cargo baixou o crate e aquele de que ele depende, compilou os dois e executou o seu programa. A
primeira compilação demora mais, e as seguintes reaproveitam o trabalho. O Cargo também escreveu um
arquivo chamado `Cargo.lock`, que registra as versões exatas que ele usou, para que a sua compilação
seja a mesma amanhã.

> **Atenção.**
>
> Um crate é código de outra pessoa, rodando com os mesmos direitos que o seu. Prefira crates muito
> usados e mantidos, leia a documentação deles em [docs.rs](https://docs.rs) e mantenha curta a sua
> lista de dependências.

## Testes

Um teste é uma função que verifica se outro código funciona. O Rust tem testes embutidos, sem
biblioteca extra. Você marca uma função com `#[test]` e usa `assert_eq!(left, right)` para comparar.
Um teste passa se terminar e falha se entrar em pânico.

É comum colocar os testes em um módulo no fim do mesmo arquivo, marcado com `#[cfg(test)]` para que
ele só seja compilado quando você testa:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` traz para dentro dos testes tudo o que está no módulo acima. Execute-os com:

**Terminal**

``` bash
cargo test
```

**Saída**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(O `cargo test` imprime mais algumas linhas sobre a compilação e sobre onde estão os testes. Estas
são as que importam.) Agora quebre um de propósito. Mude o valor esperado do segundo teste para
`-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**O que o compilador diz**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Uma boa mensagem de falha diz o nome do teste, a linha e os dois valores. Repare que um teste que
falha não interrompe os outros. Corrija o número, execute de novo, e a linha fica verde.

> **Dica.**
>
> Escreva um teste quando encontrar um bug: primeiro escreva um teste que falha por causa do bug e
> depois corrija o código até ele passar. Assim o bug nunca volta em silêncio. Mais adiante neste
> livro, o maior exemplo é o [capítulo 13](13-project-wordfreq.md), em que os testes nos dão
> confiança para mudar o código.

Você também pode testar que algo dá errado, com `#[should_panic]`, e os testes podem retornar um
`Result`, para você usar `?` dentro deles. Por enquanto, `assert_eq!` e `assert!` cobrem a maioria
das necessidades.

> **Vem de outra linguagem?.**
>
> - **JavaScript:** `cargo test` é como o Jest ou o Vitest, só que embutido. **Python:** é como o
>   `pytest`, com o teste ao lado do código.
> - **Java:** `mod tests` é como uma classe JUnit no mesmo arquivo. **Go:** é a mesma ideia do
>   `go test`.
> - **npm, pip, Maven:** o `Cargo.toml` é o `package.json`, e o `Cargo.lock` é o
>   `package-lock.json`.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa tem um módulo com uma função pública, que `main` chama por meio de um `use`. Coloque
> as linhas em ordem.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Experimente

> **Experimente.**
>
> 1.  Tire o `pub` de `garden::vegetables` e leia o erro.
> 2.  Acrescente um `#[test]` para `cube` (dentro do exemplo do módulo) e execute `cargo test`.
> 3.  Execute `cargo add fastrand` em um projeto novo e veja o que mudou no `Cargo.toml`.
> 4.  Escreva um teste que você espera que falhe e leia a mensagem de falha inteira.

## Crie

> **Crie.**
>
> Crie um projeto com um módulo `temperature` que tenha duas funções públicas, `c_to_f` e `f_to_c`,
> do [capítulo 2](02-values-and-variables.md). Mova o módulo para um arquivo próprio. Acrescente um
> módulo de testes que verifique que `c_to_f(100.0) == 212.0` e que converter de ida e volta dá o
> mesmo valor (para um valor exato em ponto flutuante, como `0.0`).

## Teste-se

> **Teste-se.**
>
> 1.  Qual é a diferença entre um pacote, um crate e um módulo?
> 2.  Os itens de um módulo são públicos ou privados por padrão? Como você muda isso?
> 3.  O que o `use` faz?
> 4.  Qual comando adiciona uma biblioteca ao seu projeto?
> 5.  O que `#[cfg(test)]` faz?
> 6.  *Do [capítulo 10](10-traits-and-generics.md):* O que é uma restrição de trait (trait bound)?
> 7.  *Do [capítulo 11](11-closures-and-iterators.md):* O que `.collect()` faz?
>
> [As respostas estão no final do livro.](answers.md#answers-12-modules-crates-tests)

> **Resumo.**
>
> - Um pacote contém crates. Um crate é uma árvore de módulos. Os caminhos usam `::`.
> - Os itens são privados até você escrever `pub`. O `use` encurta os caminhos.
> - `mod nome;` carrega um módulo de `nome.rs`.
> - `cargo add` adiciona uma biblioteca. O `Cargo.lock` fixa as versões exatas.
> - `#[test]` e `assert_eq!` escrevem um teste. `cargo test` executa todos.
