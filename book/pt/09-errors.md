<!-- i18n: source=ea6859c1 status=draft -->

# Tratando erros

<div class="lede">

As coisas dão errado: falta um arquivo, o usuário digita “quarenta” onde devia haver um número, uma
chamada de rede falha. O Rust trata isso como parte do tipo de uma função, então você não consegue
se esquecer dos erros. Este capítulo mostra como.

</div>

> **O que você vai aprender.**
>
> - A diferença entre um bug (um pânico) e uma falha esperada (um `Result`).
> - Como o `Result<T, E>` funciona e como tratá-lo com `match`.
> - Como o operador `?` repassa um erro para quem chamou a função.
> - Quando `unwrap` e `expect` são aceitáveis.

## Dois tipos de falha

O Rust divide as falhas em dois grupos.

- **Bugs.** O programa está em um estado que deveria ser impossível: um índice depois do fim, um
  valor que devia estar lá. A resposta certa é parar, com barulho. O Rust chama isso de **pânico**
  (panic).
- **Falhas esperadas.** Um arquivo pode não existir. A entrada pode não ser um número. Isso é
  normal, e o programa deve decidir o que fazer. O Rust retorna essas falhas como um **`Result`**.

Você já encontrou pânicos: `v[99]` em uma lista curta. Também dá para causar um à mão com
`panic!("message")`, ou chamando `unwrap` em algo que falhou:

> **Palpite primeiro.**
>
> `"forty"` não é um número. O que você acha que o `parse` faz, e o que o `unwrap` faz com o
> resultado?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**O que o programa diz**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Um pânico mostra o lugar e o motivo, e o programa termina com um código de saída diferente de zero.
Isso é aceitável quando é um bug. Não é bom para algo que o usuário pode causar só digitando, e é
por isso que a próxima seção importa.

## Result: sucesso ou falha, como um valor

O `parse` não adivinha. Ele retorna um `Result`, um enum da biblioteca padrão:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` guarda o valor de sucesso, do tipo `T`. `Err(error)` guarda o erro, do tipo `E`. É a
mesma ideia do `Option` no [capítulo 7](07-enums-and-match.md), com um motivo anexado à falha. Use
`match` para tratar os dois:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Saída**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` diz ao `parse` qual tipo produzir. O pequeno `::<i32>` se chama *turbofish*
(“peixe-turbo”), e ele aparece quando o Rust não consegue descobrir o tipo sozinho.

## Retornando Result das suas próprias funções

Quando a sua própria função pode falhar, retorne um `Result`. Aqui o erro é uma simples `String`, o
que basta para um primeiro programa:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Saída**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

A assinatura `Result<u32, String>` é uma promessa para quem chama: *você vai receber uma idade, ou
vai receber uma mensagem explicando por que não.* Quem chama não consegue usar a idade sem antes
lidar com o caso `Err`.

## O operador ?

Quando uma função chama várias coisas que podem falhar, tratar cada uma com `match` vira uma
barulheira. O operador `?` faz o que é comum por você: se o valor é `Ok`, ele tira o valor de dentro
e segue em frente. Se é `Err`, ele **retorna esse erro da função atual imediatamente** (Figura 14).

<figure>
<img src="figures/result.svg"
alt="Figura 14. Três passos, e cada um pode falhar. Em cada ? o programa continua na trilha do Ok ou sai para a trilha do Err e pula o resto." />
<figcaption aria-hidden="true"><strong>Figura 14.</strong> Três passos, e cada um pode falhar. Em
cada ? o programa continua na trilha do Ok ou sai para a trilha do Err e pula o resto.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Saída**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

A linha `part.trim().parse()?` é o ponto principal. Diante de um número ruim, `sum_numbers` para
naquele momento e entrega o erro a quem a chamou. Não há `match`, e o erro não pode ser ignorado. O
`?` é a abreviação de “ou retorne o erro”. Ele também converte o erro para o tipo de erro da função,
e é por isso que `Box<dyn Error>` consegue receber qualquer erro padrão.

Você só pode usar `?` dentro de uma função que também retorna um `Result` (ou um `Option`). A `main`
não retorna nada por padrão, então isto falha:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**O que o compilador diz**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

A mensagem completa do compilador também sugere a correção: fazer a `main` retornar um `Result`. O
tipo mais usado por quem está começando é `Result<(), Box<dyn Error>>`. Leia assim: “nada em caso de
sucesso, ou *qualquer tipo de erro* em caso de falha”. O `Box<dyn Error>` é uma caixa que pode
guardar qualquer tipo de erro, então o `?` funciona com todos eles.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**O que o programa diz**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Quando a `main` retorna um `Err`, o programa o imprime e termina com um código de falha. Quando tudo
dá certo, a `main` termina com `Ok(())`: o `()` significa “nada a retornar”, e o `Ok` o embrulha.
Esse padrão é a base do projeto do [capítulo 13](13-project-wordfreq.md).

## Transformando um Option em um Result

Às vezes você tem um `Option` e quer um erro com um motivo. O `ok_or` faz isso:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Saída**

``` text
Ok("hello")
Err("the text is empty")
```

## Lendo a entrada

Um programa de verdade recebe o texto do usuário. Este lê uma linha e tenta transformá-la em um
número. Você não consegue executá-lo aqui no livro, porque ele fica esperando por você, mas pode
executá-lo por conta própria com `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

O `read_line` também retorna um `Result`, porque a leitura pode falhar. Aqui usamos `expect`, que
derruba o programa com a nossa mensagem. Para um programinha, isso é aceitável. Uma ferramenta da
qual as pessoas dependem usaria `?`. A linha `read_line(&mut input)` empresta a nossa `String` como
um `&mut`, e o `read_line` acrescenta a ela o texto digitado (o [capítulo 5](05-borrowing.md) de
novo).

## Quando o unwrap é aceitável?

`unwrap()` e `expect("why this cannot fail")` transformam um erro em pânico. Use-os:

- **em exemplos e experimentos rápidos**, onde quebrar não tem problema,
- **em testes**, onde o pânico é a forma de um teste falhar,
- **quando você sabe que a falha é impossível**, como ao converter um literal que você acabou de
  escrever: `"42".parse::<i32>().unwrap()`.

Se usar `expect`, escreva o *motivo* pelo qual a chamada deveria funcionar. Quando ela falha, você
descobre no que o autor acreditava:

``` text
the list should not be empty
```

Não os use para nada que um usuário, um arquivo ou a rede possam errar. Para esses casos, retorne um
`Result` e use `?`.

> **Vem de outra linguagem?.**
>
> - **JavaScript, Python, Java, C#:** as exceções sobem pela pilha de chamadas, e em Python,
>   JavaScript e C# a assinatura da função não avisa. (As exceções verificadas do Java avisam, mas
>   só algumas delas.) No Rust, a possibilidade de falha está no tipo de retorno, e o `?` é um jeito
>   visível, de um só caractere, de repassá-la.
> - **Go:** `Result` e `?` são a mesma ideia de `val, err := ...; if err != nil { return err }`, com
>   a verificação embutida no tipo.
> - **C:** acabaram os códigos de retorno `-1` que ninguém confere. Um `Result` ignorado gera um
>   aviso do compilador.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Esta função lê um número de um texto e o dobra, ou retorna o erro de conversão. Coloque as linhas
> em ordem.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Experimente

> **Experimente.**
>
> 1.  Em `parse_age`, acrescente uma segunda regra: uma idade menor que 1 também é um erro.
> 2.  Em `sum_numbers`, acrescente um número grande demais para um `i32`, como `99999999999`, e leia
>     o erro. É do mesmo tipo que `InvalidDigit`?
> 3.  Troque o `?` por `.unwrap()` em `sum_numbers` e chame a função com `"1, x"`. O que muda?
> 4.  Faça a `main` retornar `Result<(), Box<dyn Error>>` e use `?` em uma das chamadas.

## Crie

> **Crie.**
>
> Escreva `fn divide(a: f64, b: f64) -> Result<f64, String>`, que retorna um erro quando `b` é zero.
> Chame-a com alguns pares e imprima cada resposta ou mensagem.
>
> Depois escreva `fn average(numbers: &[f64]) -> Result<f64, String>`, que retorna um erro para uma
> fatia vazia e, nos outros casos, a média. Dica: `numbers.iter().sum::<f64>()`.

## Teste-se

> **Teste-se.**
>
> 1.  Qual é a diferença entre um pânico e um `Result`? Dê um exemplo de cada.
> 2.  Quais são as duas variantes de `Result<T, E>`?
> 3.  O que o `?` faz diante de um `Err`? E diante de um `Ok`?
> 4.  Por que o `?` não compila dentro de uma `main` que não retorna nada?
> 5.  Cite um lugar onde o `unwrap` é aceitável e um onde não é.
> 6.  *Do [capítulo 7](07-enums-and-match.md):* Qual é a diferença entre `Option` e `Result`?
> 7.  *Do [capítulo 8](08-collections.md):* O que `v.get(99)` retorna para uma lista curta?
>
> [As respostas estão no final do livro.](answers.md#answers-09-errors)

> **Resumo.**
>
> - Um pânico é para bugs. Um `Result<T, E>` é para as falhas que você espera.
> - O `match` trata `Ok` e `Err`. O `?` repassa um `Err` para quem chamou e abre um `Ok`.
> - Uma função que usa `?` precisa retornar um `Result`. Para a `main`, use
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` e `expect` entram em pânico. Guarde-os para testes, experimentos e casos impossíveis.
