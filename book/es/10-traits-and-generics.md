<!-- i18n: source=35654892 status=draft -->

# Rasgos y genéricos, con calma

<div class="lede">

Hasta ahora cada función ha trabajado con un tipo concreto. Muchas veces quieres que el mismo código
sirva para muchos tipos: encontrar el mayor de cualquier lista de cosas que se pueden comparar, o
imprimir cualquier cosa que sepa decir su nombre. Los genéricos y los rasgos son la forma que tiene
Rust de hacerlo. Aquí solo damos el primer paso, con calma.

</div>

> **Qué aprenderás.**
>
> - Qué es una función genérica y qué significa `T`.
> - Qué es un rasgo (`trait`) y cómo implementar uno para tus propios tipos.
> - Cómo decir «cualquier tipo que sepa hacer esto» con un límite de rasgo.
> - Los rasgos que usarás todo el tiempo: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Qué quiere decir el compilador cuando menciona un *tiempo de vida* (*lifetime*) y qué hacer con
>   él por ahora.

## Ya has usado genéricos

Mira atrás: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. La parte entre ángulos es un
*parámetro de tipo* (*type parameter*). `Vec<T>` es una sola definición que sirve para cualquier
`T`. Eso es un tipo **genérico** (*generic*).

También puedes escribir funciones genéricas. Empieza con una función que encuentra el número mayor
de una lista, solo para `i32`:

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

**Salida**

``` text
9
```

Para que funcione con todos los tipos, cambia `i32` por un parámetro de tipo `T`:

> **Predice primero.**
>
> Hemos cambiado `i32` por `T` y nada más. ¿Compilará? ¿Qué podría fallar al comparar dos valores de
> un tipo desconocido?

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

**Lo que dice el compilador**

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

`T` podría ser *cualquier* tipo, y no todos los tipos se pueden comparar con `>`. Un tipo que
significa «cualquiera» no puede hacer nada hasta que dices qué tiene que saber hacer. La línea
`help` del compilador muestra cómo: **restringe `T` con un rasgo**.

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

**Salida**

``` text
9
1.5
zebra
```

Ahora una sola función sirve para enteros, flotantes y texto. `T: PartialOrd` se lee «cualquier tipo
`T` que se pueda comparar para ordenarlo». Esa condición es un **límite de rasgo** (*trait bound*).

## Rasgos: comportamiento compartido

Un **rasgo** (*trait*) es una lista de cosas que un tipo sabe hacer. Es una promesa: *cualquier tipo
que implemente este rasgo tiene estos métodos.* Si conoces las interfaces de Java, C# o TypeScript,
un rasgo se les parece mucho.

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

**Salida**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` enumera la firma del método. `impl Speak for Dog { ... }` dice «`Dog` cumple
esa promesa» y da el cuerpo. Un tipo puede implementar muchos rasgos.

Ahora escribe una función que acepte **cualquier** tipo que implemente `Speak`:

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

**Salida**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` y `<T: Speak>` significan lo mismo. La primera forma es más corta, y la segunda es más
flexible. Rust convierte cada una en código máquina especializado para cada tipo que realmente usas,
así que no hay ninguna búsqueda en tiempo de ejecución y la velocidad es la de una función que
hubieras escrito a mano para cada tipo. El precio se paga al compilar: hay más código que compilar y
el programa es más grande. (Rust también tiene una forma de decidir en tiempo de ejecución. Queda
para más adelante.)

Un rasgo puede incluir un método *por defecto*, que los tipos pueden usar tal cual o reemplazar:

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

**Salida**

``` text
Hello, Ada!
```

## Rasgos que usarás cada día

La biblioteca estándar define muchos rasgos. Unos pocos aparecen en casi todos los programas.

| Rasgo        | Qué te da                                                           | Cómo lo consigues                  |
|--------------|---------------------------------------------------------------------|------------------------------------|
| `Debug`      | Imprimir con `{:?}`                                                 | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                          | `#[derive(Clone)]`                 |
| `Copy`       | Copiar en lugar de mover (tipos pequeños que viven solo en la pila) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` y `!=`                                                         | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>`, etcétera                                                  | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Imprimir con `{}`                                                   | Lo escribes a mano                 |

`derive` le pide al compilador que escriba la implementación por ti. Aquí hay un tipo con varios
rasgos derivados:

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

**Salida**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Como `Point` es `Copy`, `let b = a;` copia en lugar de mover (compara con el [capítulo
4](04-ownership.md)).

`Display` no se puede derivar, porque solo tú sabes cómo debe verse tu tipo. Sin él,
`println!("{}", p)` es un error:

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

**Lo que dice el compilador**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Así que escríbelo:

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

**Salida**

``` text
(1, 2)
(1, 2)
```

La forma de `fmt` es siempre la misma: escribes en `f` con `write!`. Como regalo, todo lo que
implementa `Display` recibe `.to_string()` sin esfuerzo.

> **¿Vienes de otro lenguaje?.**
>
> - **Java, C#, TypeScript:** un rasgo es como una interfaz. Diferencias: un tipo recibe un rasgo
>   con un bloque `impl` aparte, y puedes implementar tu propio rasgo para un tipo de la biblioteca
>   estándar.
> - **Python:** un rasgo es como un protocolo o una clase base abstracta. `Display` es `__str__`,
>   `Debug` es `__repr__`, `PartialEq` es `__eq__`.
> - **C++:** los genéricos son como las plantillas (*templates*), con una diferencia: el límite de
>   rasgo se comprueba cuando se escribe la función, no en cada uso, así que los mensajes de error
>   son cortos. (Los *concepts* de C++20 hacen algo parecido.)
> - **Go:** como una interfaz, pero un tipo dice de forma explícita qué rasgos implementa.

## Un primer vistazo a los tiempos de vida

Pronto te encontrarás con un error sobre *tiempos de vida*. Es mejor verlo aquí, con una explicación
tranquila, que encontrarlo más adelante con prisa.

> **Para más adelante.**
>
> Los tiempos de vida son un tema más grande, y este libro no necesita más que esta página. Como
> principiante, rara vez tendrás que escribirlos.

Aquí tienes una función que devuelve la más larga de dos cadenas:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Lo que dice el compilador**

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

La función devuelve una referencia. Una referencia debe apuntar a algo que viva el tiempo suficiente
([capítulo 5](05-borrowing.md)). El compilador necesita saber: ¿la respuesta toma prestado de `a` o
de `b`? Se lo dices con un **nombre de tiempo de vida**, que se escribe `'a`. Significa: «el
resultado no vive más tiempo que las entradas de las que viene».

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Salida**

``` text
hello
```

Un tiempo de vida es el tiempo que una referencia sigue siendo válida, y `'a` es solo su nombre. En
una firma es una etiqueta que conecta las referencias que entran con la referencia que sale. No
cambia cuánto vive nada. Solo le dice al compilador cómo se relacionan, para que pueda comprobar tu
código. Cuando el compilador pida una, añade la etiqueta que sugiere, como arriba. Si una función
tiene exactamente una referencia entre sus entradas (o es un método que recibe `&self`), el
compilador rellena la etiqueta por ti. Por eso `first_word(s: &str) -> &str` del [capítulo
5](05-borrowing.md) compilaba sin ella.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa define un rasgo `Area`, lo implementa para `Square` e imprime un área. Pon las
> líneas en orden.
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

## Pruébalo

> **Pruébalo.**
>
> 1.  Añade un tercer tipo que implemente `Speak` y llama a `announce` con él.
> 2.  Añade `#[derive(Debug)]` a `Robot` e imprímelo con `{:?}`.
> 3.  Cambia `Point` para que `a == b` sea falso, luego deriva `PartialOrd` e intenta `a < b`.
> 4.  En `longest`, quita el `<'a>` y vuelve a leer el error. ¿Qué dice ahora `help:`?

## Créalo

> **Créalo.**
>
> Escribe un rasgo `Shape` con un método `fn area(&self) -> f64` y un método
> `fn name(&self) -> String`. Impleméntalo para `Circle { radius: f64 }` y
> `Rect { w: f64, h: f64 }`. Escribe una función genérica
> `fn describe<T: Shape>(shape: &T) -> String` que devuelva un texto como `circle: 78.5`.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Qué representa la `T` en `fn largest<T: PartialOrd>`? ¿Qué añade `: PartialOrd`?
> 2.  ¿Qué es un rasgo, en una frase?
> 3.  ¿Cuál es la diferencia entre `Debug` y `Display`? ¿Cuál de los dos puedes derivar?
> 4.  ¿Qué cambia `#[derive(Clone, Copy)]` en una estructura?
> 5.  ¿Qué le dice al compilador un tiempo de vida como `'a`?
> 6.  *Del [capítulo 7](07-enums-and-match.md):* ¿Qué es `Option<T>`?
> 7.  *Del [capítulo 4](04-ownership.md):* ¿Cuál es la diferencia entre mover y copiar?
>
> [Las respuestas están al final del libro.](answers.md#answers-10-traits-and-generics)

> **Resumen.**
>
> - Una función o un tipo genérico usa un parámetro de tipo, como `T`, para trabajar con muchos
>   tipos.
> - Un rasgo es un conjunto de métodos que un tipo promete tener. `impl Trait for Type` cumple la
>   promesa.
> - Un límite de rasgo (`T: Speak` o `&impl Speak`) dice qué debe saber hacer un tipo genérico.
> - `derive` escribe por ti los rasgos comunes. `Display` lo escribes tú.
> - Una etiqueta de tiempo de vida como `'a` conecta las referencias que entran con la que sale.
