<!-- i18n: source=73d54996 status=draft -->

# Closures e iteradores

<div class="lede">

Laços com contadores e `if`s funcionam, e muita gente que programa em Rust prefere um estilo mais
curto: descrever o que deve acontecer com uma lista, passo a passo, e deixar o Rust fazer o laço.
Esse estilo usa duas ideias: pequenas funções sem nome, chamadas closures, e iteradores.

</div>

> **O que você vai aprender.**
>
> - O que é uma closure e como ela pode usar as variáveis que a cercam.
> - O que é um iterador e como `map`, `filter`, `sum` e `collect` se encaixam.
> - Por que o código com iteradores é preguiçoso (lazy).
> - A diferença entre `iter()`, `iter_mut()` e `into_iter()`.

## Closures

Uma **closure** é uma pequena função escrita no meio de outro código, sem nome. Os parâmetros ficam
entre barras verticais `| |`, e o corpo vem em seguida.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Saída**

``` text
5
42
```

Você pode omitir os tipos, porque o Rust os descobre pelo jeito como a closure é usada. Para mais de
uma linha, use chaves, como em uma função.

Uma closure também pode **usar as variáveis ao redor**. Uma função comum não pode.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Saída**

``` text
15
30
```

A closure *captura* `factor` pegando-a emprestada, então valem as regras de sempre: enquanto a
closure existir, `factor` não pode ser alterada. Se você precisa que a closure assuma a posse, ponha
a palavra `move` antes das barras. Você vai precisar disso principalmente ao criar threads, então
deixamos para depois.

Em geral, as closures são passadas para outras funções que precisam de um pouco de comportamento
vindo de você. As mais conhecidas são os métodos de iteradores da próxima seção.

## Iteradores

Um **iterador** é algo que entrega os itens um de cada vez. Você já usa um em `for x in &v`. O laço
`for` pede ao iterador o próximo item até não haver mais nenhum.

Os iteradores têm muitos métodos úteis. Aqui está o padrão mais comum do Rust, um *pipeline*: comece
com alguns itens, transforme-os passo a passo e junte o resultado (Figura 15).

<figure>
<img src="figures/iterator.svg"
alt="Figura 15. Um pipeline de iterador. Cada passo faz uma coisa pequena. Nada é executado até o collect pedir os resultados." />
<figcaption aria-hidden="true"><strong>Figura 15.</strong> Um pipeline de iterador. Cada passo faz
uma coisa pequena. Nada é executado até o collect pedir os resultados.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Saída**

``` text
[20, 40, 60]
```

Leia de cima para baixo, como uma frase: *pegue os números, fique com os pares, multiplique cada um
por dez, junte em uma lista.*

- `.iter()` inicia um iterador que **pega emprestado** cada item (então cada `n` é um `&i32`).
- `.filter(|n| ...)` fica com os itens para os quais a closure retorna `true`. Aqui `n` é um
  `&&i32`. O `*n` remove um `&`, e o Rust ainda consegue usar um `&i32` com `%`. Para obter o número
  puro, escreva `**n`, como faz o próximo exemplo.
- `.map(|n| n * 10)` transforma cada item em outra coisa.
- `.collect()` junta os resultados em uma nova coleção. A anotação de tipo `Vec<i32>` diz a ele qual
  tipo de coleção construir.

Outros métodos que você vai usar o tempo todo:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Saída**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` soma tudo. `count` conta. `find` dá a primeira correspondência, como um `Option`, porque pode
não haver nenhuma. `any` e `all` respondem a perguntas de sim ou não. `enumerate` emparelha cada
item com a sua posição, e `zip` percorre duas listas lado a lado. `take(2)` para depois de dois
itens.

### Iteradores são preguiçosos

Métodos como `map` e `filter` não fazem trabalho nenhum quando você os chama. Eles montam um
*plano*. O trabalho só acontece quando alguma coisa pede resultados, como `collect`, `sum` ou um
laço `for`.

> **Palpite primeiro.**
>
> Este programa cria um iterador com um `println!` dentro dele, depois imprime “before collect” e
> então chama o collect. Em que ordem as linhas aparecem?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Saída**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Nada foi visitado até o `collect`. A preguiça é boa: um pipeline faz uma única passada pelos dados e
não cria listas temporárias entre os passos, então, em uma compilação de release, costuma rodar
quase tão rápido quanto o laço que você teria escrito à mão.

## Três jeitos de iniciar um iterador

O modo como um iterador trata os itens importa para a posse. Há três começos comuns:

| Método                                     | O que entrega                                | A lista depois |
|--------------------------------------------|----------------------------------------------|----------------|
| `.iter()`                                  | `&T`: um empréstimo de cada item             | Continua sua   |
| `.iter_mut()`                              | `&mut T`: um empréstimo mutável de cada item | Continua sua   |
| `.into_iter()` em um `Vec` que você possui | `T`: cada item em si                         | **Consumida**  |

(`.into_iter()` em uma lista *emprestada*, como em `for x in &v`, entrega `&T` e deixa a lista em
paz.) Use `.iter()` a menos que tenha um motivo para não usar. O `into_iter()` serve para quando
você quer tirar os itens de dentro, por exemplo para mover `String`s para uma lista nova. Depois
dele, a lista antiga some, e este é o mesmo movimento que você aprendeu no [capítulo
4](04-ownership.md):

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**O que o compilador diz**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

O compilador até aponta o culpado, com a nota *moved due to this method call* (“movido por causa
desta chamada de método”). A correção é usar `.iter()` e `.map(|n| n.to_uppercase())`, que só pega
cada nome emprestado.

## Ordenando com uma closure

Ordenar é um bom lugar para usar uma closure:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Saída**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` ordena por um valor que a closure calcula. Chaves iguais mantêm a ordem anterior (por
isso `kiwi` continua antes de `pear`). `sort_by` dá a você dois itens para comparar, e `b.cmp(a)`
inverte a ordem.

> **Vem de outra linguagem?.**
>
> - **Python:** `filter(...).map(...)` é como um pipeline de geradores ou uma list comprehension:
>   `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` é `array.filter().map()`. A diferença: no
>   Rust ele é preguiçoso e não cria arrays temporários.
> - **Java:** é a API `Stream`. **C#:** é o LINQ. **C++:** são os ranges.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa eleva cada número ao quadrado e imprime o total. Coloque as linhas em ordem.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Experimente

> **Experimente.**
>
> 1.  Mude o filtro do primeiro pipeline para ficar com os números maiores que 3.
> 2.  Transforme uma lista de palavras em uma lista dos tamanhos delas, com `.map(|w| w.len())`.
> 3.  Use `.iter().max()` e `.iter().min()` em uma lista. Que tipo eles retornam? Por quê?
> 4.  Reescreva um laço `for` de um capítulo anterior como um pipeline de iteradores.

## Crie

> **Crie.**
>
> Dado `let text = "the quick brown fox jumps over the lazy dog";`, escreva um programa que imprima:
>
> 1.  quantas palavras têm mais de 3 letras,
> 2.  a palavra mais longa, usando `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  um `Vec<String>` com as palavras em maiúsculas.

## Teste-se

> **Teste-se.**
>
> 1.  O que significa `|a, b| a + b`?
> 2.  Por que uma closure pode usar uma variável definida fora dela, quando uma função não pode?
> 3.  O que *preguiçoso* significa para iteradores? Quando o trabalho acontece?
> 4.  Qual é a diferença entre `.iter()` e `.into_iter()` para um `Vec<String>`?
> 5.  O que o `.collect()` precisa saber, e como você diz isso a ele?
> 6.  *Do [capítulo 9](09-errors.md):* O que o `?` faz diante de um `Err`?
> 7.  *Do [capítulo 8](08-collections.md):* O que o `get` retorna?
>
> [As respostas estão no final do livro.](answers.md#answers-11-closures-and-iterators)

> **Resumo.**
>
> - Uma closure é uma pequena função sem nome: `|x| x * 2`. Ela pode usar as variáveis ao redor.
> - Um pipeline de iteradores começa com `.iter()`, transforma os itens com `map` e `filter` e
>   termina com `collect`, `sum` ou algo parecido.
> - Os iteradores são preguiçosos: uma passada só, sem listas temporárias, e em uma compilação de
>   release geralmente tão rápidos quanto um laço escrito à mão.
> - `.iter()` pega emprestado, `.iter_mut()` pega emprestado de forma mutável, `.into_iter()` toma
>   os itens e consome a lista.
