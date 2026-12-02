<!-- i18n: source=ab0214e4 status=draft -->

# Projeto: um contador de palavras

<div class="lede">

Agora você sabe Rust o bastante para construir uma ferramenta de verdade. Neste capítulo vamos
escrever o `wordfreq`: um programa de linha de comando que lê um arquivo de texto e imprime as
palavras mais comuns. Vamos construí-lo em passos pequenos, testá-lo e usar quase todas as ideias do
livro.

</div>

> **O que você vai aprender.**
>
> - Como planejar um programa em partes pequenas e testáveis.
> - Como combinar `HashMap`, `Vec`, closures, `Result` e `?` em um só programa.
> - Como ler argumentos da linha de comando, arquivos e a entrada padrão.
> - Como testar a lógica separada da entrada e da saída.

## O que vamos construir

**Terminal**

``` bash
wordfreq story.txt 3
```

**Saída**

``` text
   8  the
   4  fox
   3  was
```

O primeiro argumento é um arquivo, e o segundo é quantas palavras mostrar. Se você não passar um
arquivo, o programa lê da entrada padrão (standard input), então ele também funciona em um pipe. Se
você não passar a quantidade, ele mostra cinco.

Antes de escrever qualquer código, divida o trabalho em partes. Esse é o hábito mais importante da
programação:

1.  **Contar as palavras** de um texto. Isso não precisa de arquivos, então é fácil de testar.
2.  **Escolher as mais comuns** a partir das contagens.
3.  **Obter o texto** de um arquivo ou da entrada padrão.
4.  **Imprimir** o resultado e relatar os erros.

As duas primeiras partes são lógica pura: entra texto, sai dado. As outras tocam o mundo externo.
Vamos mantê-las separadas, para que a lógica possa ser testada sem nenhum arquivo.

## Passo 1: contar as palavras

Comece um projeto:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Abra `src/main.rs`. Precisamos de uma função que receba um texto e retorne um mapa de cada palavra
para a sua contagem. O que deve valer como palavra? Vamos simplificar: dividir nos espaços em
branco, tirar a pontuação das duas pontas e ignorar maiúsculas e minúsculas. Assim, `The`, `the,` e
`THE!` são todas `the`.

> **Palpite primeiro.**
>
> Antes de ler o código, pense: qual coleção do [capítulo 8](08-collections.md) serve para “contar
> quantas vezes cada coisa aparece”? Qual método dela usamos para esse mesmo trabalho?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Saída**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Leia o corpo do laço como uma historinha:

- `raw` é um pedaço de texto como `"HAT."`. É um `&str` emprestado de `text`, então nada foi copiado
  ainda.
- `trim_matches(...)` remove caracteres das duas pontas. A closure `|c: char| !c.is_alphanumeric()`
  é verdadeira para qualquer caractere que não seja letra nem dígito, como a pontuação ([capítulo
  11](11-closures-and-iterators.md)).
- `.to_lowercase()` cria uma `String` nova, que tem dono. Precisamos que ela tenha dono, porque o
  mapa vai guardá-la.
- `if word.is_empty() { continue; }` pula uma “palavra” que era só pontuação, como `...`.
- `*counts.entry(word).or_insert(0) += 1;` é a linha de contagem do [capítulo 8](08-collections.md).
  Aqui `word` é **movida** para dentro do mapa. Depois dessa linha ela não é mais nossa ([capítulo
  4](04-ownership.md)).

Repare que a função recebe `&str`, e não `String`. Ela só lê o texto, então pega emprestado
([capítulo 5](05-borrowing.md)). Quem chama pode passar um literal, uma `String` emprestada com `&`
ou uma parte dela.

## Passo 2: escolher as mais comuns

Um `HashMap` não tem ordem, então vamos transformá-lo em um `Vec` de pares e ordenar esse vetor.
Queremos a maior contagem primeiro e, quando as contagens forem iguais, as palavras em ordem
alfabética de A a Z, para que a saída seja sempre a mesma.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Saída**

``` text
   3  b
   2  a
```

A função nova é `top_n`. Vamos olhar as suas partes.

- `counts: HashMap<...>` recebe o mapa **por valor**. Essa função é a última a usar o mapa, então
  ela fica com a posse, e `into_iter()` tira os pares de dentro dele sem copiá-los.
- `.sort_by(|a, b| ...)` ordena com uma closure. `b.1.cmp(&a.1)` compara as contagens com `b`
  primeiro, o que inverte a ordem, então a maior contagem vem na frente. `.then(...)` só é usado
  quando as contagens são iguais, e aí ele compara as palavras, com `a` antes de `b`.
- `truncate(n)` corta a lista para no máximo `n` itens. Se houver menos, não faz nada.

Os pares são tuplas `(String, usize)`. O `.0` é a palavra e o `.1` é a contagem ([capítulo
2](02-values-and-variables.md)).

## Passo 3: testar a lógica

As duas funções são puras, o que facilita os testes. Vamos acrescentar um módulo de testes no fim
([capítulo 12](12-modules-crates-tests.md)). Cada teste chama uma função com uma entrada pequena e
confere a resposta.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Saída**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Tudo verde. O teste do meio é o mais interessante: ele confere um caso fácil de esquecer, uma
entrada feita só de pontuação. Quando você encontrar um bug mais tarde, acrescente primeiro um teste
como esse.

## Passo 4: arquivos, argumentos e erros

Agora o mundo externo. Precisamos ler os argumentos da linha de comando, obter o texto de um arquivo
ou da entrada padrão e relatar os problemas com educação. Cada uma dessas coisas pode falhar, então
vamos retornar um `Result` de `main` e usar `?` ([capítulo 9](09-errors.md)).

Troque a `main` por esta:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Leia devagar. Ele usa muita coisa que você já conhece.

- `env::args()` dá um iterador sobre as palavras da linha de comando. A primeira é o nome do próprio
  programa, então `.skip(1)` a descarta. `args.next()` pega a próxima como um `Option<String>`:
  `Some` se a pessoa digitou, `None` se não digitou.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` lê a quantidade opcional. Se a
  pessoa digitou algo que não é um número, `?` retorna o erro de `main`. Se não digitou nada, o
  padrão é 5.
- `match path { ... }` escolhe de onde vem o texto. `fs::read_to_string(path)?` lê um arquivo
  inteiro para uma `String`, e `?` cuida de um arquivo que não existe. Sem arquivo,
  `io::read_to_string(io::stdin())?` lê tudo o que chega pelo pipe.
- O laço `for` imprime cada par. `{count:>4}` alinha a contagem à direita em quatro colunas.
- `Ok(())` diz: deu tudo certo, e não há nada para retornar.

Acrescente as linhas `use` no topo, e aqui está o programa inteiro:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Os comentários com `///` são *comentários de documentação* (doc comments): eles descrevem o item que
vem logo abaixo, e as ferramentas podem transformá-los em documentação.

## Passo 5: experimente

Crie um arquivo de texto pequeno chamado `story.txt` na pasta do projeto:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Agora execute com uma quantidade, sem ela e por um pipe:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Saída**

``` text
   8  the
   4  fox
   3  was
```

(O `--` avisa ao `cargo` que o que vem depois pertence ao *seu* programa, e não ao `cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Saída**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Saída**

``` text
   2  be
   2  to
   1  not
   1  or
```

Os empates ficam em ordem de A a Z, então `be` vem antes de `to`, e `not` vem antes de `or`. Esse é
o comportamento que testamos.

Agora veja como é um erro, para uma quantidade inválida e para um arquivo que não existe:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Saída**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Os dois falham de forma limpa, com uma mensagem e um código de saída diferente de zero, e nada entra
em pânico. As mensagens não são muito amigáveis, o que é uma boa primeira melhoria para você mesmo
fazer (veja *Crie* abaixo).

## Retoques finais

Duas ferramentas deixam o seu código com a cara do código de todo mundo. Execute-as antes de
compartilhar um projeto:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

O `cargo fmt` formata o seu código do jeito padrão. O `cargo clippy` é um linter: ele lê o seu
código e sugere melhorias, muitas vezes com uma explicação. O programa deste capítulo passa nos dois
sem nenhuma mensagem.

Quando você quiser um programa mais rápido para compartilhar com outras pessoas, compile em modo
release:

**Terminal**

``` bash
cargo build --release
```

O resultado fica em `target/release/wordfreq`. Você pode copiar esse único arquivo para outro
computador do mesmo tipo (mesmo sistema operacional e mesma CPU), sem o Rust instalado.

## Olhe para trás: o que você usou

Este programa pequeno usou boa parte do livro:

| Ideia                            | Onde apareceu                                    | Capítulo |
|----------------------------------|--------------------------------------------------|----------|
| Funções, `if`, `for`, `continue` | `count_words`                                    | 3        |
| Empréstimo com `&str`            | o parâmetro `text`                               | 5        |
| Posse e movimentos               | `word` movida para o mapa, `counts` para `top_n` | 4        |
| Tuplas                           | `(String, usize)`                                | 2        |
| `HashMap`, `Vec`, `String`       | os dados                                         | 8        |
| `Option` e `match`               | os argumentos                                    | 7        |
| `Result`, `?`, `Box<dyn Error>`  | `main`                                           | 9        |
| Closures, ordenação              | `trim_matches`, `sort_by`                        | 11       |
| `mod tests`, `assert_eq!`        | os testes                                        | 12       |

## Crie

> **Crie.**
>
> Escolha um ou mais itens e faça um de cada vez, executando os testes depois de cada um.
>
> 1.  **Um erro mais amigável.** Se o arquivo não puder ser aberto, imprima
>     `could not read 'missing.txt'` no lugar do erro bruto. (Dica: use `match` em
>     `fs::read_to_string(&path)` e `std::process::exit(1)` depois de imprimir no erro padrão com
>     `eprintln!`.)
> 2.  **Um tamanho mínimo.** Acrescente um terceiro argumento, o tamanho mínimo da palavra, e ignore
>     as palavras mais curtas. Escreva o teste primeiro.
> 3.  **Mostre uma porcentagem.** Para cada palavra, imprima também que porcentagem de todas as
>     palavras ela representa. Você vai precisar do total.
> 4.  **Palavras mais longas.** Acrescente uma função `longest_words(counts, n)` e um teste para
>     ela.
> 5.  **Uma struct.** Troque as tuplas por `struct WordCount { word: String, count: usize }`, com
>     `#[derive(Debug, PartialEq)]`. Atualize os testes.

## Teste-se

> **Teste-se.**
>
> 1.  Por que `count_words` é uma boa função para testar, em comparação com `main`?
> 2.  Por que `count_words` recebe `&str` e não `String`?
> 3.  O que `.then(...)` faz na closure de `sort_by`?
> 4.  O que `Ok(())` significa no fim de `main`?
> 5.  O que aconteceria se a pessoa passasse um arquivo que não existe? Qual linha decide isso?
> 6.  *Do [capítulo 5](05-borrowing.md):* O que significa uma função pegar um valor emprestado?
> 7.  *Do [capítulo 4](04-ownership.md):* Depois de `*counts.entry(word).or_insert(0) += 1;`, você
>     ainda pode usar `word`? Por quê?
>
> [As respostas estão no final do livro.](answers.md#answers-13-project-wordfreq)

> **Resumo.**
>
> - Divida um programa em lógica pura (fácil de testar) e entrada/saída (mantida fina).
> - Planeje em passos pequenos e execute o código depois de cada um.
> - `main` pode retornar `Result<(), Box<dyn Error>>`, para que `?` funcione com arquivos e números.
> - Os testes protegem a lógica. `cargo fmt` e `cargo clippy` mantêm o código arrumado.
> - Agora você conhece o núcleo do Rust. Os apêndices trazem um guia de campo, um guia de consulta
>   rápida, um glossário e os próximos passos.
