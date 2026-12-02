<!-- i18n: source=c739cd00 status=draft -->

# Estructuras y métodos

<div class="lede">

Los números y el texto no bastan para la mayoría de los programas. Una cuenta bancaria tiene un
titular y un saldo. Un libro tiene un título y un número de páginas. Una *estructura* (*struct*) te
permite agrupar valores relacionados bajo un solo nombre y darles comportamiento.

</div>

> **Qué aprenderás.**
>
> - Cómo definir una estructura y crear valores de ella.
> - Cómo imprimir una estructura para depurar.
> - Cómo añadir métodos y funciones asociadas con `impl`.
> - Cómo se relacionan `&self`, `&mut self` y `self` con la propiedad y el préstamo.

## Agrupar datos en una estructura

Una **estructura** es un tipo que diseñas tú. Enumeras sus **campos**, cada uno con un nombre y un
tipo.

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

**Salida**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Creas un valor escribiendo el nombre de la estructura y dándole un valor a cada campo, en cualquier
orden. Accedes a un campo con un punto.

Para cambiar un campo, toda la variable tiene que ser `mut`. Rust no te deja marcar campos sueltos
como modificables.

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

**Salida**

``` text
Dune (412 pages) finished: true
```

Cuando una variable tiene el mismo nombre que un campo, puedes escribir el nombre una sola vez. Es
el *atajo de inicialización de campos* (*field init shorthand*):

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

**Salida**

``` text
(3, 4)
```

### La estructura es propietaria de sus campos

Una estructura es *propietaria* de los valores que contiene. El `Book` de arriba es propietario de
su cadena `title`. Cuando se descarta el `Book`, su `title` se descarta con él. Todas las reglas del
[capítulo 4](04-ownership.md) se aplican: mover una estructura mueve todo lo que tiene dentro, y una
estructura solo es `Copy` si lo pides y todos sus campos son `Copy`.

## Imprimir una estructura

Si pruebas `println!("{}", book)`, no compilará, porque Rust no sabe cómo quieres que se vea un
`Book`. Para depurar, añade una línea encima de la estructura: `#[derive(Debug)]`. Le pide al
compilador que escriba el código por ti. Después usa `{:?}`, o `{:#?}` para una versión repartida en
muchas líneas.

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

**Salida**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Métodos

Un **método** es una función que pertenece a una estructura. Los métodos se escriben dentro de un
bloque `impl` (abreviatura de *implementation*, «implementación»). El primer parámetro de un método
es siempre `self`, que representa el valor sobre el que se llama al método.

> **Predice primero.**
>
> Este código tiene un método llamado `area`. Antes de ejecutarlo, averigua qué imprime. Fíjate en
> las tres formas en que se escribe `self`. ¿Qué crees que significa cada una?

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

**Salida**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Llamas a un método con un punto: `big.area()`. Rust pasa `big` como `self` por ti. Las tres formas
de `self` son las reglas de la propiedad con otro aspecto:

| Se escribe  | Significado                                | Capítulo |
|-------------|--------------------------------------------|----------|
| `&self`     | Toma prestado el valor para **leerlo**.    | 5        |
| `&mut self` | Toma prestado el valor para **cambiarlo**. | 5        |
| `self`      | **Toma** el valor. Quien llama lo pierde.  | 4        |

La mayoría de los métodos usan `&self`. Usa `&mut self` cuando el método cambie el valor, y `self`
pocas veces: por ejemplo, cuando un método convierte un valor en otra cosa distinta.

## Funciones asociadas

Una función de un bloque `impl` **sin** `self` es una *función asociada*. La llamas con `::` y el
nombre del tipo. El ejemplo habitual es una función que crea un valor, a menudo llamada `new`. Ya
has usado una: `String::from`.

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

**Salida**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Puedes tener tantos bloques `impl` como quieras. Sirven para agrupar funciones relacionadas.

> **¿Vienes de otro lenguaje?.**
>
> - **Python:** `&self` es como `self`, pero Rust marca si un método lee, cambia o consume el valor.
>   No hay `__init__`: una estructura se crea con sus campos, y `new` es solo una convención.
> - **JavaScript y Java:** en Rust no hay clases ni herencia. Una estructura guarda datos, y `impl`
>   añade métodos. Para compartir comportamiento entre tipos usarás *rasgos* (*traits*) en el
>   [capítulo 10](10-traits-and-generics.md).
> - **C y C++:** una estructura es como un `struct` de C, e `impl` es como las funciones miembro. No
>   hay ningún puntero oculto: `&self` es explícito.

## Estructuras de tupla

Una estructura también puede tener campos sin nombre. Es útil cuando conviene darle un nombre al
conjunto, pero no a las partes.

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

**Salida**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` y un `f64` simple son tipos distintos, así que no puedes pasar un número suelto donde se
espera una distancia.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa define un `Counter` con un método `increment`, y luego lo usa. Pon las líneas en
> orden.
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

## Pruébalo

> **Pruébalo.**
>
> 1.  Añade `#[derive(Debug)]` a `Book` e imprímelo con `{:#?}`.
> 2.  Añade a `Book` un método `fn is_long(&self) -> bool` que devuelva `true` con más de 500
>     páginas.
> 3.  Haz que `grow` reciba `&self` en lugar de `&mut self` y lee el error.
> 4.  Añade `fn finish(&mut self)` a `Book`, que ponga `finished` en `true`.

## Créalo

> **Créalo.**
>
> Construye una estructura `BankAccount` con `owner: String` y `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` empieza en `0`. (Usa `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` suma al saldo.
> - `withdraw(&mut self, amount: i64) -> bool` resta y devuelve `true` solo si hay dinero
>   suficiente. Si no, no cambia nada y devuelve `false`.
> - `describe(&self) -> String` devuelve un texto como `Ada: 80`. (Usa `format!("{}: {}", ...)`, que
>   funciona como `println!` pero devuelve un `String`.)
>
> Crea una cuenta, haz algunos depósitos y una retirada que falle, e imprime los resultados.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Cuál es la diferencia entre un método y una función asociada?
> 2.  ¿Cuáles son las tres formas del primer parámetro, y qué significa cada una para la propiedad?
> 3.  ¿Qué añades encima de una estructura para que `{:?}` funcione?
> 4.  ¿Puedes hacer modificable solo un campo de una estructura?
> 5.  *Del [capítulo 5](05-borrowing.md):* ¿Por qué no puedes llamar a `big.grow(5)` si `big` se
>     creó con un `let` simple?
> 6.  *Del [capítulo 4](04-ownership.md):* Si una función recibe `book: Book` por valor, ¿qué le
>     pasa a tu variable?
>
> [Las respuestas están al final del libro.](answers.md#answers-06-structs-and-methods)

> **Resumen.**
>
> - Una estructura agrupa campos con nombre en un solo tipo. Es propietaria de lo que contiene.
> - `#[derive(Debug)]` te permite imprimirla con `{:?}` y `{:#?}`.
> - Los métodos viven en bloques `impl`. `&self` lee, `&mut self` cambia, `self` consume.
> - Las funciones sin `self`, como `new`, se llaman con `::`.
