<!-- i18n: source=71eff349 status=draft -->

# Funções e controle de fluxo

<div class="lede">

Agora você já sabe guardar valores. Este capítulo trata de fazer coisas com eles: agrupar passos em
funções, tomar decisões com `if` e repetir trabalho com laços. Ele também ensina a ideia que mais
surpreende quem está chegando: em Rust, quase tudo é uma expressão.

</div>

> **O que você vai aprender.**
>
> - Como escrever uma função com parâmetros e um valor de retorno.
> - A diferença entre uma instrução e uma expressão.
> - `if`, `loop`, `while` e `for`.
> - Por que um ponto e vírgula fora do lugar pode quebrar uma função.

## Funções

Você já escreveu uma função: `main`. Aqui está uma segunda.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Saída**

``` text
2 + 3 = 5
```

Leia a primeira linha por partes:

- `fn add` diz “uma função chamada `add`”.
- `(a: i32, b: i32)` lista os *parâmetros* (parameters). Cada um tem um nome e um tipo. Aqui o Rust
  sempre obriga você a escrever os tipos.
- `-> i32` diz que a função *retorna* (returns) um `i32`.
- O corpo é `a + b`. Não há `return` nem ponto e vírgula. Isso é de propósito, e a próxima seção
  explica por quê.

Uma função que não retorna nada não tem `->`. Você já viu isso com `main`.

## Instruções e expressões

O Rust tem dois tipos de linha.

- Uma **instrução** (statement) faz alguma coisa e não retorna valor. `let x = 5;` é uma instrução.
- Uma **expressão** (expression) calcula um valor. `a + b` é uma expressão. `5` também. Uma chamada
  como `add(2, 3)` também.

Um bloco `{ ... }` também é uma expressão. O valor dele é o valor da sua última linha, **se essa
linha não tiver ponto e vírgula**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Saída**

``` text
y is 4
```

O bloco interno cria `x`, e a última linha dele, `x + 1`, não tem ponto e vírgula, então o valor do
bloco é `4`. Esse valor vai para `y`. O corpo de uma função é um bloco, então a última expressão sem
ponto e vírgula é o valor que a função retorna. É por isso que `a + b` funcionou acima.

### A armadilha do ponto e vírgula

Acrescentar um ponto e vírgula transforma uma expressão em uma instrução, e uma instrução não tem
valor.

> **Palpite primeiro.**
>
> Esta versão de `add_one` tem um ponto e vírgula depois de `x + 1`. Ela vai compilar? O que o
> compilador vai dizer?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**O que o compilador diz**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

A função prometeu um `i32` e retornou `()`, que é o nome que o Rust dá a “nada”. O compilador aponta
para o ponto e vírgula e manda você removê-lo. Esse é um dos erros mais comuns de iniciantes, e
agora você o reconhece à primeira vista.

Você também pode sair de uma função mais cedo com `return`. Use quando quiser parar no meio:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Saída**

``` text
negative
zero
positive
```

Ignore `&'static str` por enquanto: é o tipo de um texto escrito entre aspas no código. Você vai
conhecê-lo direito nos próximos dois capítulos.

## Tomando decisões com if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Saída**

``` text
mild
```

Duas regras são diferentes de muitas linguagens:

1.  Você não precisa de parênteses em volta da condição.
2.  A condição precisa ser um `bool`. O Rust não trata um número como verdadeiro ou falso.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**O que o compilador diz**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Como o `if` é uma expressão, ele pode dar um valor. Cada ramo precisa ter o mesmo tipo:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Saída**

``` text
7 is odd
```

O sinal `%` dá o resto da divisão. Um `if` que dá um valor faz o papel do operador ternário `? :` de
outras linguagens. É só um `if` comum.

## Repetindo o trabalho

O Rust tem três laços (loops).

**`loop`** repete para sempre, até você usar `break`. Você pode dar um valor ao `break`, e então o
laço também é uma expressão.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Saída**

``` text
result is 40
```

`count += 1` é uma forma curta de escrever `count = count + 1`.

**`while`** repete enquanto uma condição for verdadeira.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Saída**

``` text
3...
2...
1...
liftoff
```

**`for`** percorre os itens de alguma coisa. É o laço que você mais vai usar.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Saída**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` é um *intervalo* (range): começa em 1 e para **antes** do 4. `1..=3` inclui o último número.
`.rev()` percorre de trás para a frente. Quando você percorre os próprios itens, como em
`for name in names`, não existe um índice para errar.

`continue` pula o resto da rodada atual e vai para a próxima. `break` sai do laço.

## Juntando tudo

Este programa imprime um número, ou uma palavra para os números divisíveis por 3 ou por 5. Ele usa
uma função, um laço e uma sequência de `if`.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Saída**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

A função retorna uma `String`, um pedaço de texto que tem dono e pode ser criado em tempo de
execução. (`String::from("fizz")` cria uma a partir de um literal entre aspas.) Vamos explicar no
[capítulo 4](04-ownership.md) por que existem dois tipos de texto. Por enquanto, repare que todos os
ramos do `if` retornam uma `String`, e nenhum termina com ponto e vírgula.

## Comentários

Tudo que vem depois de `//` é ignorado pelo compilador. Use comentários para dizer **por quê**, e
não o quê.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Saída**

``` text
90
```

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Estas linhas formam um programa que imprime `3`, `2`, `1` e depois `go!`. Coloque-as na ordem
> certa.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Experimente

> **Experimente.**
>
> 1.  No programa fizzbuzz, mude o laço para `1..=30`.
> 2.  Faça `label` retornar também `"bang"` para os números divisíveis por 7.
> 3.  Ponha um ponto e vírgula depois da última expressão de `label` e leia o erro.
> 4.  Escreva um laço `for` que imprima os números pares de 2 a 10. Use `.step_by(2)`:
>     `for i in (2..=10).step_by(2)`.

## Crie

> **Crie.**
>
> Escreva uma função `fn is_leap(year: u32) -> bool`. Um ano é bissexto se for divisível por 4,
> exceto os anos divisíveis por 100, a não ser que também sejam divisíveis por 400. Depois imprima
> se cada ano de 1896 a 1912 é bissexto.
>
> Dica: você pode combinar condições com `&&` (e), `||` (ou) e `!` (não).

## Teste-se

> **Teste-se.**
>
> 1.  Uma função termina com `a * b;`, com ponto e vírgula, e tem `-> i32`. O que o compilador diz e
>     qual é a correção?
> 2.  Qual é o valor deste bloco? `{ let a = 2; a + 1 }`
> 3.  O `for i in 1..5` inclui o 5?
> 4.  Por que o Rust recusa `if 1 { ... }`?
> 5.  *Do [capítulo 2](02-values-and-variables.md):* O que faz `let x = 5;` seguido de
>     `let x = "five";`, e por que isso funciona?
> 6.  *Do [capítulo 2](02-values-and-variables.md):* Como você cria uma variável que pode ser
>     alterada?
>
> [As respostas estão no final do livro.](answers.md#answers-03-functions-and-control-flow)

> **Resumo.**
>
> - Uma função lista parâmetros com tipo e `->` um tipo de retorno. A última expressão, sem ponto e
>   vírgula, é o valor dela.
> - Um ponto e vírgula transforma uma expressão em uma instrução que não tem valor.
> - A condição de um `if` precisa ser `bool`, e o próprio `if` pode dar um valor.
> - `loop`, `while` e `for` repetem trabalho. O `for` sobre um intervalo é a escolha mais comum.
