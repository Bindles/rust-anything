<!-- i18n: source=45a1d5c2 status=draft -->

# Valores e variáveis

<div class="lede">

Um programa é, em grande parte, valores se movendo de um lado para outro: números, texto, respostas
de sim ou não. Este capítulo mostra como o Rust guarda esses valores, por que as variáveis não mudam
a menos que você peça e quais são os tipos básicos.

</div>

> **O que você vai aprender.**
>
> - Como o `let` cria uma variável e por que ela é fixa por padrão.
> - Para que servem `mut`, o sombreamento (shadowing) e `const`.
> - Os tipos básicos: inteiros, números de ponto flutuante, `bool`, `char`, tuplas e arrays.
> - Como imprimir valores com `{}` e `{:?}`.

## Variáveis são fixas por padrão

Você cria uma variável com `let`. Depois que ela recebe um valor, ela o mantém.

> **Palpite primeiro.**
>
> Este programa vai compilar? Se não, do que você acha que o compilador vai reclamar?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Ele não compila. Veja o que o compilador diz, resumido às linhas importantes:

**O que o compilador diz**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Imutável* (immutable) quer dizer “que não pode mudar”. Em Rust, uma variável é imutável a menos que
você acrescente a palavra-chave `mut`. O compilador até mostra a correção: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Saída**

``` text
x is 5
x is 6
```

Por que uma linguagem faria você pedir para poder mudar? Porque a maioria das variáveis nunca
precisa mudar, e, quando você lê o código, uma variável fixa é uma coisa a menos para acompanhar. Um
`mut` no código avisa: *fique de olho nesta aqui.*

## Imprimindo valores

Você já viu `{x}` dentro de `println!`. Um nome de variável entre chaves é trocado pelo valor dessa
variável. Você também pode deixar as chaves vazias e listar os valores depois do texto.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Saída**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` quer dizer “duas casas depois da vírgula decimal”. `{:>6}` alinha à direita em um campo de
seis caracteres de largura, `{:<6}` alinha à esquerda e `{:^6}` centraliza. Você não precisa decorar
nada disso. Consulte quando precisar.

Para valores que não têm uma forma simples de texto, como tuplas e listas, use `{:?}`. O `?`
significa “formato de depuração” (debug): uma forma pensada para programadores.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Saída**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Sombreamento: uma nova variável com o mesmo nome

Você pode criar uma nova variável com `let` usando um nome que já existe. A nova *sombreia*
(shadows) a antiga: a partir dessa linha, o nome passa a significar a nova variável.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Saída**

``` text
3
```

O primeiro `spaces` é um texto. O segundo `spaces` é um número. O sombreamento permite mudar o tipo
e ainda manter um bom nome. O `mut` não consegue isso, porque uma variável `mut` mantém o mesmo tipo
a vida inteira.

> **Atenção.**
>
> `let x = 6;` não é o mesmo que `x = 6;`. A primeira cria uma variável **nova**. A segunda **muda**
> uma variável antiga e só funciona com `mut`.

## Constantes

Uma `const` é um valor fixo durante o programa inteiro. Por convenção, o nome dela fica em letras
maiúsculas, e ela precisa ter um tipo.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Saída**

``` text
3600
```

Use uma constante para um número que tem um significado, de modo que ninguém precise se perguntar de
onde veio o `3600`.

## Tipos

Todo valor tem um *tipo* (type): ele diz que espécie de coisa é o valor. Em geral o Rust descobre o
tipo por você (a *inferência de tipos*), e você também pode escrevê-lo com dois-pontos:
`let x: i32 = 5;`.

**Inteiros** são números sem parte decimal. O nome diz o tamanho: `i8`, `i16`, `i32`, `i64`, `i128`
têm sinal (podem ser negativos). `u8`, `u16`, `u32`, `u64`, `u128` não têm sinal (do zero para
cima). Se nada mais decide o tipo, um inteiro é `i32`.

**Números de ponto flutuante** (floats) são números com parte decimal: `f32` e `f64`. O padrão é
`f64`.

**`bool`** é `true` ou `false`.

**`char`** é um caractere, entre aspas simples: `'a'`, `'7'`, `'é'`, `'🦀'`. Um `char` ocupa quatro
bytes, então consegue guardar qualquer caractere Unicode.

Os tamanhos são reais, e nós os medimos (Figura 5). Um `char` ocupa quatro bytes e um `bool`, um.
Repare em `String` e `&str`: eles ocupam mais espaço do que a maioria dos números isolados, porque
também guardam onde estão os seus caracteres e quantos são (uma `String` também guarda a sua
capacidade). Veremos isso no [capítulo 4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Figura 5. Tamanho de tipos comuns em bytes, medido com std::mem::size_of. Os tipos de texto, em laranja, são maiores do que a maioria dos números porque carregam um ponteiro e um tamanho." />
<figcaption aria-hidden="true"><strong>Figura 5.</strong> Tamanho de tipos comuns em bytes, medido
com std::mem::size_of. Os tipos de texto, em laranja, são maiores do que a maioria dos números
porque carregam um ponteiro e um tamanho.</figcaption>
</figure>

### Tipos não se misturam

O Rust nunca transforma um tipo de número em outro sem avisar. Somar um `i32` e um `i64` é um erro.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**O que o compilador diz**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(O compilador imprime uma segunda mensagem parecida, sobre `i32 + i64`. Leia a primeira.) Para
converter, você diz isso com `as`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Saída**

``` text
15
44
3
```

Olhe as duas últimas linhas. O `as` pode perder informação. O `300` não cabe em um `u8`, então o
resultado dá a volta e vira `44`. O `3.99` vira `3`: as casas decimais são cortadas. Converta de
propósito e saiba o que você está deixando para trás.

> **Vem de outra linguagem?.**
>
> - **JavaScript:** lá existe um único tipo `number`. O Rust tem vários, e você escolhe. O `x | 0`
>   do JavaScript espreme um número em 32 bits, mas o valor continua sendo um `number` comum, e você
>   precisa repetir o truque depois de cada cálculo. Um `i32` do Rust tem sempre 32 bits.
> - **Python:** lá os inteiros nunca estouram. No Rust, um `i32` tem um intervalo fixo. Em uma
>   compilação de depuração (debug), passar dele interrompe o programa com um pânico. Em uma
>   compilação `--release`, o valor dá a volta em silêncio, então confira o intervalo você mesmo
>   quando isso importar.
> - **C e C++:** o Rust não tem conversões automáticas entre tipos de número. Ele também não deixa
>   você ler uma variável antes de ela ter um valor.

## Tuplas e arrays

Uma **tupla** (tuple) agrupa alguns valores que podem ter tipos diferentes. O tamanho dela é fixo.
Você acessa uma parte com um ponto e uma posição, contando a partir do zero.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Saída**

``` text
Ada is 36
Ada / 36
```

A linha `let (name, age, _) = person;` *desempacota* a tupla em três partes. O `_` quer dizer “eu
não preciso deste”.

Um **array** guarda vários valores do **mesmo** tipo, também com tamanho fixo. Você acessa um item
com colchetes, de novo a partir do zero.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Saída**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` quer dizer “cinco cópias do 0”. Arrays não crescem. Quando você precisar de uma lista que
cresce, vai usar um `Vec`, no [capítulo 8](08-collections.md).

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Estas linhas formam um programa que imprime `area = 12`. Coloque-as na ordem certa.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Experimente

> **Experimente.**
>
> 1.  Deixe o `x` do primeiro exemplo como `mut` e depois mude o `x` três vezes.
> 2.  Sombreie o `x` de modo que o primeiro seja um número e o segundo seja o texto `"five"`.
>     Imprima os dois.
> 3.  Tente `let n: u8 = 256;` e leia o erro.
> 4.  Troque `{:.2}` por `{:.0}` e por `{:.5}`. O que acontece com `3.14159`?

## Crie

> **Crie.**
>
> Escreva um programa que converta uma temperatura de Celsius para Fahrenheit. Use
> `f = c * 9.0 / 5.0 + 32.0`. Imprima `100 C = 212 F`, usando variáveis para os dois números.
>
> Dica: use `f64` e escreva os números com ponto decimal (`9.0`, não `9`), porque o Rust não mistura
> inteiros e números de ponto flutuante.

## Teste-se

> **Teste-se.**
>
> 1.  Qual palavra-chave permite mudar uma variável?
> 2.  Qual é a diferença entre `mut` e sombreamento? Quando você usaria o sombreamento?
> 3.  Qual é o tipo de `let x = 2.5;`? Qual é o tipo de `let y = 7;`?
> 4.  `let total: i32 = 5 + 2.5;` compila? Por quê?
> 5.  *Do [capítulo 1](01-hello-cargo.md):* Qual comando verifica o seu código sem gerar um
>     programa?
> 6.  O que `{:?}` faz em `println!`?
>
> [As respostas estão no final do livro.](answers.md#answers-02-values-and-variables)

> **Resumo.**
>
> - `let` cria uma variável. Ela é fixa, a menos que você acrescente `mut`.
> - O sombreamento cria uma variável nova com um nome antigo e pode mudar o tipo.
> - Inteiros (`i32`, `u8`…), números de ponto flutuante (`f64`), `bool`, `char`, tuplas e arrays são
>   os tipos básicos.
> - O Rust nunca mistura tipos de número sozinho. Use `as` e saiba o que você perde.
> - `{}` imprime texto simples. `{:?}` imprime uma forma de depuração.
