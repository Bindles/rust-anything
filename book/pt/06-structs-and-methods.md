<!-- i18n: source=c739cd00 status=draft -->

# Structs e métodos

<div class="lede">

Números e texto não bastam para a maioria dos programas. Uma conta bancária tem um titular e um
saldo. Um livro tem um título e um número de páginas. Uma *estrutura* (struct) permite agrupar
valores relacionados sob um só nome e dar a ela um comportamento.

</div>

> **O que você vai aprender.**
>
> - Como definir uma struct e criar valores dela.
> - Como imprimir uma struct para depuração.
> - Como acrescentar métodos e funções associadas com `impl`.
> - Como `&self`, `&mut self` e `self` se ligam à posse e ao empréstimo.

## Agrupando dados em uma struct

Uma **struct** é um tipo que você mesmo projeta. Você lista seus **campos**, cada um com um nome e
um tipo.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**Saída**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Para criar um valor, você escreve o nome da struct e dá um valor a cada campo, em qualquer ordem.
Para acessar um campo, use um ponto.

Para mudar um campo, a variável inteira precisa ser `mut`. O Rust não deixa você marcar só alguns
campos como mutáveis.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**Saída**

``` text
Dune (412 pages) finished: true
```

Quando uma variável tem o mesmo nome de um campo, você pode escrever o nome uma vez só. Isso se
chama *atalho de inicialização de campo* (field init shorthand):

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**Saída**

``` text
(3, 4)
```

### A struct é dona dos seus campos

Uma struct é *dona* dos valores que guarda. O `Book` acima é dono da string `title`. Quando o `Book`
é descartado, o `title` é descartado junto. Todas as regras do [capítulo 4](04-ownership.md) valem
aqui: mover uma struct move tudo o que está dentro dela, e uma struct só é `Copy` se você pedir isso
e todos os campos forem `Copy`.

## Imprimindo uma struct

Se você tentar `println!("{}", book)`, o código não compila, porque o Rust não sabe como você quer
que um `Book` apareça. Para depurar, acrescente uma linha acima da struct: `#[derive(Debug)]`. Ela
pede ao compilador que escreva o código para você. Depois use `{:?}`, ou `{:#?}` para uma versão
espalhada por várias linhas.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**Saída**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Métodos

Um **método** é uma função que pertence a uma struct. Você escreve os métodos dentro de um bloco
`impl` (de *implementação*). O primeiro parâmetro de um método é sempre `self`, que representa o
valor sobre o qual o método é chamado.

> **Palpite primeiro.**
>
> Este código tem um método chamado `area`. Antes de executar, descubra o que ele imprime. Olhe para
> as três maneiras de escrever `self`. O que você acha que cada uma significa?

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**Saída**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Você chama um método com um ponto: `big.area()`. O Rust passa `big` como `self` para você. As três
formas de `self` são as regras da posse com outra roupa:

| Escrito como | Significado                             | Capítulo |
|--------------|-----------------------------------------|----------|
| `&self`      | Pega o valor emprestado para **ler**.   | 5        |
| `&mut self`  | Pega o valor emprestado para **mudar**. | 5        |
| `self`       | **Toma** o valor. Quem chamou o perde.  | 4        |

A maioria dos métodos usa `&self`. Use `&mut self` quando o método muda o valor, e `self` raramente:
por exemplo, quando um método transforma um valor em outra coisa.

## Funções associadas

Uma função dentro de um bloco `impl` **sem** `self` é uma *função associada*. Você a chama com `::`
e o nome do tipo. O exemplo mais comum é uma função que cria um valor, em geral chamada `new`. Você
já usou uma: `String::from`.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**Saída**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Você pode ter quantos blocos `impl` quiser. Eles servem para agrupar funções relacionadas.

> **Vem de outra linguagem?.**
>
> - **Python:** `&self` é parecido com `self`, mas o Rust marca se o método lê, muda ou consome o
>   valor. Não existe `__init__`: uma struct é criada com seus campos, e `new` é só uma convenção.
> - **JavaScript e Java:** em Rust não há classes nem herança. Uma struct guarda dados, e `impl`
>   acrescenta métodos. Para compartilhar comportamento entre tipos, você vai usar *traits* no
>   [capítulo 10](10-traits-and-generics.md).
> - **C e C++:** uma struct é como uma struct de C, e `impl` é como as funções-membro. Não há
>   ponteiro escondido: `&self` é explícito.

## Structs de tupla

Uma struct também pode ter campos sem nome. Isso é útil quando um nome para o conjunto ajuda, mas
nomes para as partes não.

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**Saída**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` e um simples `f64` são tipos diferentes, então você não pode passar um número solto onde se
espera uma distância.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa define um `Counter` com um método `increment` e depois o usa. Coloque as linhas em
> ordem.
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## Experimente

> **Experimente.**
>
> 1.  Acrescente `#[derive(Debug)]` a `Book` e imprima com `{:#?}`.
> 2.  Acrescente a `Book` um método `fn is_long(&self) -> bool` que retorne `true` acima de 500
>     páginas.
> 3.  Faça `grow` receber `&self` em vez de `&mut self` e leia o erro.
> 4.  Acrescente `fn finish(&mut self)` a `Book`, que coloque `finished` em `true`.

## Crie

> **Crie.**
>
> Monte uma struct `BankAccount` com `owner: String` e `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` começa em `0`. (Use `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` soma ao saldo.
> - `withdraw(&mut self, amount: i64) -> bool` subtrai e retorna `true` somente se houver dinheiro
>   suficiente. Caso contrário, não muda nada e retorna `false`.
> - `describe(&self) -> String` retorna um texto como `Ada: 80`. (Use `format!("{}: {}", ...)`, que
>   funciona como `println!`, mas retorna uma `String`.)
>
> Crie uma conta, faça alguns depósitos e uma retirada que falhe, e imprima os resultados.

## Teste-se

> **Teste-se.**
>
> 1.  Qual é a diferença entre um método e uma função associada?
> 2.  Quais são as três formas do primeiro parâmetro, e o que cada uma significa para a posse?
> 3.  O que você acrescenta acima de uma struct para que `{:?}` funcione?
> 4.  É possível tornar mutável só um campo de uma struct?
> 5.  *Do [capítulo 5](05-borrowing.md):* Por que você não pode chamar `big.grow(5)` se `big` foi
>     criado com um `let` simples?
> 6.  *Do [capítulo 4](04-ownership.md):* Se uma função recebe `book: Book` por valor, o que
>     acontece com a sua variável?
>
> [As respostas estão no final do livro.](answers.md#answers-06-structs-and-methods)

> **Resumo.**
>
> - Uma struct agrupa campos com nome em um só tipo. Ela é dona do que guarda.
> - `#[derive(Debug)]` permite imprimi-la com `{:?}` e `{:#?}`.
> - Os métodos ficam em blocos `impl`. `&self` lê, `&mut self` muda, `self` consome.
> - Funções sem `self`, como `new`, são chamadas com `::`.
