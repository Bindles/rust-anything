<!-- i18n: source=a09ed981 status=draft -->

# Coleções: Vec, String e HashMap

<div class="lede">

Arrays têm tamanho fixo. Programas de verdade precisam de listas que crescem, de texto que muda e de
buscas por nome. A biblioteca padrão oferece três coleções para isso, e elas cobrem a maior parte do
que um iniciante precisa.

</div>

> **O que você vai aprender.**
>
> - Como usar `Vec<T>`, uma lista que cresce.
> - Como a `String` realmente funciona, e por que você não pode indexá-la com um número.
> - Como usar `HashMap<K, V>` para buscar coisas por chave.
> - Como a posse e o empréstimo se aplicam aos valores dentro das coleções.

## Vec: uma lista que cresce

Um `Vec<T>` (dizemos “vetor”) guarda qualquer quantidade de valores de um único tipo `T`, um depois
do outro. Os valores ficam na heap, então a lista pode crescer enquanto o programa roda.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Saída**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` cria uma lista vazia, e `push` acrescenta no final. A macro `vec![...]` cria uma lista
com valores iniciais. Você lê um item com `scores[0]`, contando a partir de zero.

### Quando o índice está errado

> **Palpite primeiro.**
>
> O que acontece se você pedir um item que não existe, como `v[99]` em uma lista de três?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**O que o programa diz**

``` text
index out of bounds: the len is 3 but the index is 99
```

O programa para com um *pânico*. É um jeito seguro de falhar: o programa termina com uma mensagem,
em vez de ler uma memória que não é sua, como poderia acontecer em C. Se a falta de um item é normal
e não um bug, use `get`, que retorna um `Option`:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Saída**

``` text
no item at 99
Some(2)
```

### Percorrendo um Vec

Use `for`. Pegue a lista emprestada com `&` para ler, ou com `&mut` para mudar cada item. Se você
escrever `for x in v` sem empréstimo, o laço **toma** a lista, porque o `for` move aquilo que ele
percorre.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Saída**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

No segundo laço, `x` é um `&mut i32`: uma referência ao item. O `*` em `*x *= 10` significa “aquilo
para onde `x` aponta”. Você precisa dele para mudar o próprio número.

Aqui você também encontrou a regra do [capítulo 5](05-borrowing.md). Você não pode fazer `push` em
`v` enquanto um laço o está lendo. O laço guarda uma referência `&`, então o escritor precisa
esperar.

### Como um Vec cresce

Um `Vec` guarda espaço de sobra, para que a maioria dos `push` não precise de memória nova. Seu
*tamanho* (length) é quantos itens ele tem. Sua *capacidade* (capacity) é para quantos ele tem
espaço. Quando fica cheio, ele pede um bloco maior, em geral o dobro do tamanho, e move os itens
para lá. Nós medimos isso (Figura 13). Você não precisa cuidar disso. Vale a pena saber, porque
explica por que o `push` do [capítulo 5](05-borrowing.md) pode invalidar uma referência.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Saída**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Figura 13. Capacidade de um Vec&lt;i32&gt; conforme 100 valores são acrescentados. Os números exatos são um detalhe de implementação e podem mudar em outras versões do Rust." />
<figcaption aria-hidden="true"><strong>Figura 13.</strong> Capacidade de um
<code>Vec&lt;i32&gt;</code> conforme 100 valores são acrescentados. Os números exatos são um detalhe
de implementação e podem mudar em outras versões do Rust.</figcaption>
</figure>

## String: texto que cresce

Uma `String` é um `Vec` de bytes que sabidamente é texto válido. Por isso os dois se comportam de
modo parecido. Você cria uma, acrescenta coisas a ela e junta strings:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Saída**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Olhe para `a + "-" + &b`. O `+` toma `a` por valor, então `a` é movida e não pode mais ser usada. O
lado direito é texto emprestado. A macro `format!` é o jeito mais fácil: ela funciona como
`println!` e retorna uma nova `String`, sem mover nada.

### Por que você não pode indexar uma String

Você provavelmente já tentou `s[0]` em outra linguagem. O Rust diz não.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**O que o compilador diz**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

O motivo é o Unicode. O texto é guardado em UTF-8, em que um caractere pode ocupar de um a quatro
bytes. O byte 0 pode ser metade de um caractere. Conte os bytes e os caracteres de `"héllo"`:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Saída**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` conta **bytes**. O `é` ocupa dois. Use `.chars()` para percorrer os caracteres (uma letra
com acento escrita em duas partes conta como dois), e fatie com um intervalo (`&s[0..2]`) somente se
você tiver certeza das posições dos bytes. Uma fatia que corta um caractere ao meio entra em pânico.
Ser rigoroso aqui evita toda uma família de bugs com texto.

## HashMap: buscar coisas por chave

Um `HashMap<K, V>` guarda pares: uma chave do tipo `K` e um valor do tipo `V`. Você pede um valor
pela chave, e ele é encontrado rapidamente. É o que outras linguagens chamam de dicionário, mapa ou
objeto.

Ele não está no prelúdio (prelude), então traga-o com `use`:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Saída**

``` text
Some(36)
None
2
Some(37)
```

`get` retorna um `Option`, porque a chave pode não existir. Inserir uma chave que já existe
substitui o valor dela. Como as chaves aqui são `String`s que têm dono, `insert` as toma: o mapa
passa a ser o dono.

### Contando com entry

Uma tarefa muito comum é “some um à contagem desta chave, começando do zero se ela for nova”. O
método `entry` faz isso em uma linha:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Saída**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Leia a linha principal por partes. `counts.entry(word)` procura a chave. `.or_insert(0)` coloca um
`0` se ela for nova e, de qualquer jeito, retorna uma referência mutável ao valor. O `*` e o `+= 1`
então somam um.

> **Atenção.**
>
> Um `HashMap` **não tem ordem fixa**. Se você o imprimir percorrendo-o com um laço, a ordem pode
> mudar de uma execução para outra. Sempre que a ordem importar, junte os itens em um `Vec` e
> ordene-o antes, como o exemplo faz.

> **Vem de outra linguagem?.**
>
> - **Python:** `Vec` é uma `list`, `HashMap` é um `dict`. O `dict` do Python lembra a ordem de
>   inserção, e o `HashMap` do Rust não. O `Vec` ordenado é como `sorted(d.items())`.
> - **JavaScript:** `Vec` é um `Array`, `HashMap` é um `Map`. As listas de Rust guardam um único
>   tipo.
> - **Java e C#:** `Vec<T>` é `ArrayList<T>`/`List<T>`, `HashMap<K, V>` é `HashMap`/`Dictionary`.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa guarda as notas acima de 50 de uma lista e imprime quantas são. Coloque as linhas em
> ordem.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Experimente

> **Experimente.**
>
> 1.  Acrescente uma linha que remova o último item de `scores`: `let last = scores.pop();`. Qual é
>     o tipo de `last`?
> 2.  No exemplo da contagem, conte as **letras** de uma palavra em vez das palavras. Use
>     `.chars()`.
> 3.  Tente `let c = s.chars().nth(0);` em uma `String`. O que ele retorna?
> 4.  Coloque `v.push(4)` dentro do laço `for x in &v` e leia o erro.

## Crie

> **Crie.**
>
> Escreva um programa que guarde um mapa de nome para número de telefone, acrescente três entradas e
> depois procure dois nomes, um que existe e outro que não. Imprima `not found` para o que não
> existe, usando `match`.
>
> Extensão: escreva `fn longest(words: &[String]) -> Option<&String>`, que retorne a palavra mais
> longa, ou `None` para uma lista vazia.

## Teste-se

> **Teste-se.**
>
> 1.  O que `Vec::get(i)` retorna, e em que ele é diferente de `v[i]`?
> 2.  Por que `for x in v` impede você de usar `v` depois do laço, e o que você escreve para manter
>     `v`?
> 3.  Por que o Rust não permite `my_string[0]`?
> 4.  O que faz `*counts.entry(word).or_insert(0) += 1;`?
> 5.  Por que você deve ordenar antes de imprimir um `HashMap`?
> 6.  *Do [capítulo 7](07-enums-and-match.md):* Quais são as duas variantes de `Option<T>`?
> 7.  *Do [capítulo 5](05-borrowing.md):* Por que você não pode fazer `push` em um `Vec` enquanto
>     guarda uma referência a um de seus itens?
>
> [As respostas estão no final do livro.](answers.md#answers-08-collections)

> **Resumo.**
>
> - `Vec<T>` é uma lista que cresce. Use `get` quando a falta de um item é normal.
> - `String` é texto que cresce, guardado em UTF-8. Você não pode indexá-la por número, mas pode
>   percorrer seus `chars()`.
> - `HashMap<K, V>` busca valores por chave. `entry(...).or_insert(...)` é o jeito de contar ou
>   agrupar.
> - As coleções são donas de seus itens. Pegue-as emprestadas (`&`, `&mut`) para ler ou mudar sem
>   tomá-las.
