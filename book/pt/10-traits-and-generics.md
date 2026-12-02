<!-- i18n: source=35654892 status=draft -->

# Traits e genéricos, com calma

<div class="lede">

Até agora, cada função trabalhou com um tipo específico. Muitas vezes você quer que o mesmo código
funcione para vários tipos: achar o maior de qualquer lista de coisas que podem ser comparadas, ou
imprimir qualquer coisa que saiba dizer o próprio nome. Genéricos e traits são o jeito de o Rust
fazer isso. Aqui damos só o primeiro passo, com calma.

</div>

> **O que você vai aprender.**
>
> - O que é uma função genérica e o que `T` significa.
> - O que é um trait e como implementar um para os seus próprios tipos.
> - Como dizer “qualquer tipo que sabe fazer isto” com uma restrição de trait (trait bound).
> - Os traits que você vai usar o tempo todo: `Debug`, `Display`, `Clone`, `PartialEq`.
> - O que o compilador quer dizer quando menciona um *tempo de vida* (lifetime), e o que fazer a
>   respeito por enquanto.

## Você já usou genéricos

Olhe para trás: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. A parte entre os sinais de menor
e maior é um *parâmetro de tipo*. `Vec<T>` é uma única definição que funciona para qualquer `T`.
Isso é um tipo **genérico**.

Você também pode escrever funções genéricas. Comece com uma função que acha o maior número de uma
lista, só para `i32`:

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**Saída**

``` text
9
```

Para fazê-la funcionar com todos os tipos, troque `i32` por um parâmetro de tipo `T`:

> **Palpite primeiro.**
>
> Trocamos `i32` por `T` e mais nada. Vai compilar? O que pode dar errado ao comparar dois valores
> de um tipo desconhecido?

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**O que o compilador diz**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T` pode ser *qualquer* tipo, e nem todo tipo pode ser comparado com `>`. Um tipo que representa
“qualquer coisa” não sabe fazer nada, até você dizer o que ele precisa saber fazer. A linha de ajuda
do compilador mostra exatamente como: **restrinja `T` com um trait**.

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**Saída**

``` text
9
1.5
zebra
```

Uma só função agora funciona para inteiros, números de ponto flutuante e texto. `T: PartialOrd` se
lê “qualquer tipo `T` que pode ser comparado em ordem”. Essa condição é uma **restrição de trait**
(trait bound).

## Traits: comportamento compartilhado

Um **trait** é uma lista de coisas que um tipo sabe fazer. É uma promessa: *qualquer tipo que
implementa este trait tem estes métodos.* Se você conhece as interfaces de Java, C# ou TypeScript,
um trait é muito parecido.

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**Saída**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` lista a assinatura do método. `impl Speak for Dog { ... }` diz “`Dog` cumpre
essa promessa” e dá o corpo do método. Um tipo pode implementar vários traits.

Agora escreva uma função que aceita **qualquer** tipo que implemente `Speak`:

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**Saída**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` e `<T: Speak>` significam a mesma coisa. A primeira forma é mais curta, e a segunda é
mais flexível. O Rust transforma cada uma em código de máquina especializado para cada tipo que você
realmente usa, então não há consulta em tempo de execução, e a velocidade é a mesma de uma função
que você escrevesse à mão para cada tipo. O preço é pago em tempo de compilação: mais código para
compilar e um programa maior. (O Rust também tem um jeito de decidir em tempo de execução. Fica para
depois.)

Um trait pode ter um método *padrão*, que os tipos podem usar como está ou substituir:

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**Saída**

``` text
Hello, Ada!
```

## Traits que você vai usar todos os dias

A biblioteca padrão define muitos traits. Alguns aparecem em quase todo programa.

| Trait        | O que ele dá a você                                            | Como você o obtém                  |
|--------------|----------------------------------------------------------------|------------------------------------|
| `Debug`      | Impressão com `{:?}`                                           | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                     | `#[derive(Clone)]`                 |
| `Copy`       | Copiar em vez de mover (tipos pequenos, que vivem só na pilha) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` e `!=`                                                    | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` e assim por diante                                    | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Impressão com `{}`                                             | Você escreve à mão                 |

O `derive` pede ao compilador que escreva a implementação por você. Aqui está um tipo com vários
traits derivados:

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**Saída**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Como `Point` é `Copy`, `let b = a;` copia em vez de mover (compare com o [capítulo
4](04-ownership.md)).

`Display` não pode ser derivado, porque só você sabe como o seu tipo deve ser exibido. Sem ele,
`println!("{}", p)` dá erro:

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**O que o compilador diz**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Então escreva-o:

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**Saída**

``` text
(1, 2)
(1, 2)
```

O formato de `fmt` é sempre o mesmo: você escreve em `f` com `write!`. De bônus, tudo que implementa
`Display` ganha `.to_string()` de graça.

> **Vem de outra linguagem?.**
>
> - **Java, C#, TypeScript:** um trait é como uma interface. As diferenças: um tipo recebe um trait
>   por meio de um bloco `impl` separado, e você pode implementar o seu próprio trait para um tipo
>   da biblioteca padrão.
> - **Python:** um trait é como um protocolo ou uma classe base abstrata. `Display` é `__str__`,
>   `Debug` é `__repr__`, `PartialEq` é `__eq__`.
> - **C++:** os genéricos são como os templates, com uma diferença: a restrição de trait é
>   verificada quando a função é escrita, e não a cada uso, então as mensagens de erro são curtas.
>   (Os concepts do C++20 fazem algo parecido.)
> - **Go:** é como uma interface, mas aqui o tipo diz explicitamente quais traits implementa.

## Um primeiro olhar para os tempos de vida

Em breve você vai encontrar um erro sobre *tempos de vida* (lifetimes). É melhor vê-lo aqui, com uma
explicação tranquila, do que encontrá-lo depois, com pressa.

> **Para mais tarde.**
>
> Os tempos de vida são um assunto maior, e este livro não precisa de mais do que esta página. Como
> iniciante, você raramente vai escrevê-los.

Aqui está uma função que retorna a maior de duas strings:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**O que o compilador diz**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

A função retorna uma referência. Uma referência precisa apontar para algo que viva por tempo
suficiente ([capítulo 5](05-borrowing.md)). O compilador precisa saber: a resposta pega emprestado
de `a` ou de `b`? Você diz isso a ele com um **nome de tempo de vida**, escrito `'a`. Ele significa:
“o resultado não vive mais do que as entradas de onde veio.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Saída**

``` text
hello
```

Um tempo de vida é quanto tempo uma referência continua válida, e `'a` é só o nome dele. Em uma
assinatura, é uma etiqueta que liga as referências que entram à referência que sai. Ele não muda por
quanto tempo nada vive. Só diz ao compilador como elas se relacionam, para que ele possa verificar o
seu código. Quando o compilador pedir uma etiqueta, acrescente a que ele sugere, como acima. Se uma
função tem exatamente uma referência entre as entradas (ou é um método que recebe `&self`), o
compilador preenche a etiqueta para você. É por isso que `first_word(s: &str) -> &str` do [capítulo
5](05-borrowing.md) compilou sem ela.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa define um trait `Area`, o implementa para `Square` e imprime uma área. Coloque as
> linhas em ordem.
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## Experimente

> **Experimente.**
>
> 1.  Acrescente um terceiro tipo que implemente `Speak` e chame `announce` com ele.
> 2.  Acrescente `#[derive(Debug)]` a `Robot` e imprima-o com `{:?}`.
> 3.  Mude `Point` para que `a == b` seja falso, depois derive `PartialOrd` e tente `a < b`.
> 4.  Em `longest`, remova o `<'a>` e leia o erro de novo. O que o `help:` diz agora?

## Crie

> **Crie.**
>
> Escreva um trait `Shape` com um método `fn area(&self) -> f64` e um método
> `fn name(&self) -> String`. Implemente-o para `Circle { radius: f64 }` e
> `Rect { w: f64, h: f64 }`. Escreva uma função genérica
> `fn describe<T: Shape>(shape: &T) -> String` que retorne um texto como `circle: 78.5`.

## Teste-se

> **Teste-se.**
>
> 1.  O que o `T` em `fn largest<T: PartialOrd>` representa? O que o `: PartialOrd` acrescenta?
> 2.  O que é um trait, em uma frase?
> 3.  Qual é a diferença entre `Debug` e `Display`? Qual dos dois você pode derivar?
> 4.  O que `#[derive(Clone, Copy)]` muda em uma struct?
> 5.  O que um tempo de vida como `'a` diz ao compilador?
> 6.  *Do [capítulo 7](07-enums-and-match.md):* O que é `Option<T>`?
> 7.  *Do [capítulo 4](04-ownership.md):* Qual é a diferença entre mover e copiar?
>
> [As respostas estão no final do livro.](answers.md#answers-10-traits-and-generics)

> **Resumo.**
>
> - Uma função ou um tipo genérico usa um parâmetro de tipo, como `T`, para funcionar com muitos
>   tipos.
> - Um trait é um conjunto de métodos que um tipo promete ter. `impl Trait for Type` cumpre a
>   promessa.
> - Uma restrição de trait (`T: Speak` ou `&impl Speak`) diz o que um tipo genérico precisa saber
>   fazer.
> - O `derive` escreve traits comuns para você. O `Display` você escreve por conta própria.
> - Uma etiqueta de tempo de vida, como `'a`, liga as referências que entram à que sai.
