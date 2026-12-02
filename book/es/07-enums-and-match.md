<!-- i18n: source=5a18260a status=draft -->

# Enums, Option y match

<div class="lede">

Un `struct` dice «un valor tiene *esto y esto y esto*». Un `enum` dice «un valor es *esto o aquello
o lo de más allá*». Junto con `match`, los `enum` son la manera que tiene Rust de expresar lo que
otros lenguajes resuelven con `null`, con banderas o con comentarios.

</div>

> **Qué aprenderás.**
>
> - Cómo definir un `enum`, con datos dentro y sin ellos.
> - Cómo `match` elige una acción, y por qué debe cubrir todos los casos.
> - Qué es `Option` y cómo evita Rust el `null`.
> - Cómo `if let` trata un solo caso.

## Elegir entre tipos de valor

Algunos valores vienen en unas pocas clases distintas. Un semáforo está en rojo, en amarillo o en
verde. Una moneda es de un centavo, de cinco, de diez o de veinticinco. Una **enumeración** (*enum*,
de *enumeration*) enumera esas clases. Cada clase se llama **variante** (*variant*).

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

**Salida**

``` text
stop
slow down
go
```

Una variante se escribe con el nombre del `enum` y `::`, por ejemplo `Light::Red`. Un valor de tipo
`Light` es exactamente uno de los tres, nunca dos y nunca otra cosa.

## match

`match` compara un valor con una lista de **patrones** (*patterns*), de arriba abajo. El primer
patrón que encaja ejecuta su código (Figura 11). Cada línea se llama *brazo* (*arm*): un patrón,
`=>` y una expresión. Un `match` también es una expresión, así que da un valor.

<figure>
<img src="figures/match.svg"
alt="Figura 11. Cómo elige match. Prueba el valor contra cada patrón, de arriba abajo, y gana el primero que encaja. Si falta un caso, el código no compila." />
<figcaption aria-hidden="true"><strong>Figura 11.</strong> Cómo elige match. Prueba el valor contra
cada patrón, de arriba abajo, y gana el primero que encaja. Si falta un caso, el código no
compila.</figcaption>
</figure>

### match debe cubrir todos los casos

> **Predice primero.**
>
> Este `match` no tiene un brazo para `Dime`. ¿Qué crees que hará el compilador?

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

**Lo que dice el compilador**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

El programa se rechaza. Un `match` debe ser **exhaustivo** (*exhaustive*): cada valor posible
necesita un brazo. Esto es un regalo. Cuando más adelante añades una variante nueva a un `enum`, el
compilador te muestra todos los `match` del programa que ahora tienen un hueco (salvo que terminen
con un brazo `_`, que esconde el problema). No puedes olvidarte de ninguno.

Para decir «cualquier otro», usa el patrón `_`:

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

**Salida**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Aquí hay varios patrones nuevos: `1 | 2 | 3` significa «1 o 2 o 3», `4..=10` es un rango, y
`x if x % 2 == 0` liga el valor a `x` y añade una condición (una *guarda*, *guard*). `_` encaja con
cualquier cosa.

## Variantes que llevan datos

El verdadero poder está en que una variante puede contener valores. Cada variante puede contener
cosas distintas.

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

**Salida**

``` text
saying: hello
moving by 3,-1
bye
```

En el brazo `Command::Say(text)`, el patrón *desempaqueta* los datos y les da un nombre. Solo puedes
llegar al texto cuando el valor es de verdad un `Say`. En muchos lenguajes usarías una jerarquía de
clases, o un `struct` con un campo de «tipo» más campos que solo tienen sentido para algunos tipos.
Aquí el compilador se asegura de que nunca leas el equivocado.

Los `enum` también pueden tener métodos, en un bloque `impl`, igual que los `struct`.

## Option: el fin del null

Muchos lenguajes tienen un valor especial, `null`, `None` o `nil`, que cualquier variable podría
contener en secreto. Usarlo por error es una conocida fuente de fallos del programa. Rust no tiene
`null`. En su lugar, la biblioteca estándar define un `enum` para la idea «puede haber un valor o
puede no haberlo»:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` representa cualquier tipo. Un `Option<i32>` es o bien `Some(5)`, una caja que contiene un
número, o bien `None`, una caja vacía (Figura 12). No hace falta escribir `Option::` delante: `Some`
y `None` están disponibles en todas partes.

<figure>
<img src="figures/option.svg"
alt="Figura 12. Option es una caja que puede estar vacía. Rust te obliga a tratar los dos casos antes de mirar dentro." />
<figcaption aria-hidden="true"><strong>Figura 12.</strong> Option es una caja que puede estar vacía.
Rust te obliga a tratar los dos casos antes de mirar dentro.</figcaption>
</figure>

Una función que puede no encontrar una respuesta devuelve un `Option`:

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

**Salida**

``` text
found 4
no even number
```

Quien llama a la función **debe** tratar `None`, porque `match` es exhaustivo. Y no puedes usar un
`Option<i32>` como si fuera un `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Lo que dice el compilador**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Ese es todo el truco. El caso «puede faltar» forma parte del tipo, así que tienes que ocuparte de él
antes de poder usar el valor. Un `String` nunca puede ser nulo en Rust. Si algo puede estar ausente,
su tipo dice `Option<String>`, y el compilador te lo exige.

> **¿Vienes de otro lenguaje?.**
>
> - **JavaScript, Python, Java, C#:** allí cualquier variable de objeto puede ser `null` o `None`, y
>   te enteras cuando el programa falla. En Rust solo un `Option` puede estar vacío, y el compilador
>   comprueba cada uso.
> - **C y C++:** piensa en `Option<&T>` como un puntero que es válido o es nulo, y el compilador te
>   obliga a comprobar si es nulo.

## Atajos para Option

Escribir un `match` completo para cada `Option` se hace largo. Tres atajos cubren la mayoría de los
casos.

**`if let`** ejecuta código para un solo patrón e ignora el resto:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Salida**

``` text
hello, Ada
```

**`unwrap_or`** da un valor por defecto si la caja está vacía:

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

**Salida**

``` text
best = 90
best = 0
```

**`unwrap` y `expect`** sacan el valor y **hacen fallar el programa** si la caja está vacía. Sirven
para experimentos rápidos o cuando estás seguro de que el valor está ahí. No los uses con valores
que vienen del mundo exterior. El [capítulo 9](09-errors.md) muestra qué usar en su lugar.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa imprime `stop` para `Red` y `go` para cualquier otro valor. Pon las líneas en orden.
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

## Pruébalo

> **Pruébalo.**
>
> 1.  Añade la variante `Light::Flashing` al primer ejemplo y lee el error. ¿A qué línea apunta?
> 2.  En el ejemplo de `Command`, añade una variante `Shout(String)` y mira en cuántos sitios te
>     obliga el compilador a hacer cambios.
> 3.  Usa `if let Some(n) = first_even(&[2, 4])` para imprimir `n`.
> 4.  Prueba `.unwrap()` con `first_even(&[1, 3])` y lee el mensaje de pánico.

## Créalo

> **Créalo.**
>
> Escribe un `enum` `Shape` con las variantes `Circle(f64)` (un radio), `Rect { w: f64, h: f64 }` y
> `Square(f64)`. Añade un método `area(&self) -> f64` que use `match`. Para el círculo, usa
> `std::f64::consts::PI * r * r`.
>
> Después escribe `fn largest_area(shapes: &[Shape]) -> Option<f64>`, que devuelva el área más
> grande, o `None` si la lista está vacía.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Qué significa que `match` sea *exhaustivo*? ¿Por qué es útil?
> 2.  ¿Cuál es la diferencia entre `Some(5)` y `None`?
> 3.  ¿Por qué no puedes sumar un `Option<i32>` a un `i32`?
> 4.  ¿Cuándo elegirías `if let` en lugar de `match`?
> 5.  ¿Qué significa `_` en un patrón?
> 6.  *Del [capítulo 6](06-structs-and-methods.md):* ¿Cuál es la diferencia entre `&self` y
>     `&mut self`?
> 7.  *Del [capítulo 5](05-borrowing.md):* ¿Cuántas referencias `&mut` a un mismo valor pueden estar
>     vivas a la vez?
>
> [Las respuestas están al final del libro.](answers.md#answers-07-enums-and-match)

> **Resumen.**
>
> - Un `enum` es un valor que es una de varias variantes, y una variante puede llevar datos.
> - `match` compara un valor con patrones y debe cubrir todos los casos.
> - `Option<T>` es `Some(value)` o `None`. En Rust no existe `null`.
> - `if let` trata un caso. `unwrap_or` da un valor por defecto. `unwrap` hace fallar el programa
>   con `None`.
