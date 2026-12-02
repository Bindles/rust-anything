<!-- i18n: source=5a18260a status=draft -->

# Enums, Option e match

<div class="lede">

Uma struct diz “um valor tem *isto e isto e isto*”. Um enum diz “um valor é *isto ou aquilo ou
aquilo outro*”. Junto com o `match`, os enums são o jeito do Rust de dizer o que outras linguagens
deixam para o `null`, para flags e para comentários.

</div>

> **O que você vai aprender.**
>
> - Como definir um enum, com e sem dados dentro.
> - Como o `match` escolhe uma ação, e por que ele precisa cobrir todos os casos.
> - O que é `Option`, e como o Rust evita o `null`.
> - Como o `if let` trata um único caso.

## Escolhendo entre tipos de valor

Alguns valores vêm em poucos tipos distintos. Um semáforo é vermelho, amarelo ou verde. Uma moeda é
de um centavo, de cinco, de dez ou de vinte e cinco. Um **enum** (de *enumeração*) lista essas
possibilidades. Cada uma é chamada de **variante**.

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Saída**

``` text
stop
slow down
go
```

Você escreve uma variante com o nome do enum e `::`, por exemplo `Light::Red`. Um valor do tipo
`Light` é exatamente uma das três, nunca duas, e nunca outra coisa.

## match

O `match` compara um valor com uma lista de **padrões**, de cima para baixo. O primeiro padrão que
se encaixa executa o seu código (Figura 11). Cada linha se chama *braço* (arm): um padrão, `=>` e
uma expressão. Um `match` também é uma expressão, então ele produz um valor.

<figure>
<img src="figures/match.svg"
alt="Figura 11. Como o match escolhe. Ele testa o valor contra cada padrão, de cima para baixo, e o primeiro que se encaixa vence. Se faltar um caso, o código não compila." />
<figcaption aria-hidden="true"><strong>Figura 11.</strong> Como o match escolhe. Ele testa o valor
contra cada padrão, de cima para baixo, e o primeiro que se encaixa vence. Se faltar um caso, o
código não compila.</figcaption>
</figure>

### O match precisa cobrir todos os casos

> **Palpite primeiro.**
>
> Este `match` não tem um braço para `Dime`. O que você acha que o compilador faz?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**O que o compilador diz**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

O programa é recusado. Um `match` precisa ser **exaustivo** (exhaustive): todo valor possível
precisa de um braço. Isso é um presente. Quando você acrescentar uma nova variante a um enum mais
tarde, o compilador mostra todos os `match` do programa que agora têm um buraco (a menos que
terminem com um braço `_`, que esconde o problema). Você não tem como esquecer nenhum.

Para dizer “qualquer outra coisa”, use o padrão `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Saída**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Há vários padrões novos aqui: `1 | 2 | 3` significa “1 ou 2 ou 3”, `4..=10` é um intervalo, e
`x if x % 2 == 0` liga o valor a `x` e acrescenta uma condição (uma *guarda*, ou guard). `_` combina
com qualquer coisa.

## Variantes que carregam dados

O verdadeiro poder está em uma variante poder guardar valores. Cada variante pode guardar coisas
diferentes.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Saída**

``` text
saying: hello
moving by 3,-1
bye
```

No braço `Command::Say(text)`, o padrão *desembrulha* os dados e dá um nome a eles. Você só consegue
chegar ao texto quando o valor realmente é um `Say`. Em muitas linguagens você usaria uma hierarquia
de classes, ou uma struct com um campo “tipo” mais campos que só fazem sentido para alguns tipos.
Aqui o compilador garante que você nunca leia o campo errado.

Enums também podem ter métodos, em um bloco `impl`, assim como as structs.

## Option: o fim do null

Muitas linguagens têm um valor especial, `null`, `None` ou `nil`, que qualquer variável pode guardar
sem você perceber. Usá-lo por engano é uma fonte famosa de travamentos. O Rust não tem `null`. Em
vez disso, a biblioteca padrão define um enum para a ideia “pode haver um valor, ou pode não haver”:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` representa qualquer tipo. Um `Option<i32>` é `Some(5)`, uma caixa com um número dentro, ou
`None`, uma caixa vazia (Figura 12). Você não precisa escrever `Option::` na frente: `Some` e `None`
estão disponíveis em qualquer lugar.

<figure>
<img src="figures/option.svg"
alt="Figura 12. Option é uma caixa que pode estar vazia. O Rust obriga você a tratar os dois casos antes de olhar lá dentro." />
<figcaption aria-hidden="true"><strong>Figura 12.</strong> Option é uma caixa que pode estar vazia.
O Rust obriga você a tratar os dois casos antes de olhar lá dentro.</figcaption>
</figure>

Uma função que pode não encontrar uma resposta retorna um `Option`:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Saída**

``` text
found 4
no even number
```

Quem chama a função **precisa** tratar o `None`, porque o `match` é exaustivo. E você não pode usar
um `Option<i32>` como se fosse um `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**O que o compilador diz**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Esse é o truque todo. O caso “pode estar faltando” faz parte do tipo, então você precisa lidar com
ele antes de poder usar o valor. Em Rust, uma `String` nunca pode ser nula. Se algo pode estar
ausente, o tipo diz `Option<String>`, e o compilador cobra isso de você.

> **Vem de outra linguagem?.**
>
> - **JavaScript, Python, Java, C#:** nessas linguagens, qualquer variável de objeto pode ser `null`
>   ou `None`, e você só descobre quando o programa trava. Em Rust só um `Option` pode estar vazio,
>   e o compilador confere cada uso.
> - **C e C++:** pense em `Option<&T>` como um ponteiro que é válido ou nulo, só que o compilador
>   obriga você a fazer a verificação de nulo.

## Atalhos para o Option

Escrever um `match` completo para cada `Option` fica longo. Três atalhos cobrem a maioria dos casos.

**`if let`** executa código para um único padrão e ignora o resto:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Saída**

``` text
hello, Ada
```

**`unwrap_or`** dá um valor padrão se a caixa estiver vazia:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Saída**

``` text
best = 90
best = 0
```

**`unwrap` e `expect`** tiram o valor de dentro e **derrubam o programa** se a caixa estiver vazia.
Servem para experimentos rápidos, ou quando você tem certeza de que o valor está lá. Não os use para
valores que vêm do mundo exterior. O [capítulo 9](09-errors.md) mostra o que usar no lugar.

## Coloque as linhas em ordem

> **Coloque as linhas em ordem.**
>
> Este programa imprime `stop` para `Red` e `go` para qualquer outro valor. Coloque as linhas em
> ordem.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Experimente

> **Experimente.**
>
> 1.  Acrescente a variante `Light::Flashing` ao primeiro exemplo e leia o erro. Para qual linha ele
>     aponta?
> 2.  No exemplo do `Command`, acrescente uma variante `Shout(String)` e veja em quantos lugares o
>     compilador obriga você a atualizar o código.
> 3.  Use `if let Some(n) = first_even(&[2, 4])` para imprimir `n`.
> 4.  Tente `.unwrap()` em `first_even(&[1, 3])` e leia a mensagem de pânico.

## Crie

> **Crie.**
>
> Escreva um enum `Shape` com as variantes `Circle(f64)` (um raio), `Rect { w: f64, h: f64 }` e
> `Square(f64)`. Acrescente um método `area(&self) -> f64` que use `match`. Para o círculo, use
> `std::f64::consts::PI * r * r`.
>
> Depois escreva `fn largest_area(shapes: &[Shape]) -> Option<f64>`, que retorne a maior área, ou
> `None` para uma lista vazia.

## Teste-se

> **Teste-se.**
>
> 1.  O que significa dizer que o `match` é *exaustivo*? Por que isso é útil?
> 2.  Qual é a diferença entre `Some(5)` e `None`?
> 3.  Por que você não pode somar um `Option<i32>` a um `i32`?
> 4.  Quando você escolheria `if let` em vez de `match`?
> 5.  O que `_` significa em um padrão?
> 6.  *Do [capítulo 6](06-structs-and-methods.md):* Qual é a diferença entre `&self` e `&mut self`?
> 7.  *Do [capítulo 5](05-borrowing.md):* Quantas referências `&mut` para um mesmo valor podem estar
>     vivas ao mesmo tempo?
>
> [As respostas estão no final do livro.](answers.md#answers-07-enums-and-match)

> **Resumo.**
>
> - Um enum é um valor que é uma entre várias variantes, e uma variante pode carregar dados.
> - O `match` compara um valor com padrões, e precisa cobrir todos os casos.
> - `Option<T>` é `Some(valor)` ou `None`. O Rust não tem `null`.
> - `if let` trata um caso. `unwrap_or` dá um valor padrão. `unwrap` trava com `None`.
