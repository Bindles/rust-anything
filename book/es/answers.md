# Respuestas

<a id="answers-01-hello-cargo"></a>

## Capítulo 1: Hola, Cargo

1.  `rustc` es el compilador de un solo archivo. `cargo` es la herramienta de compilación: crea
    proyectos, ejecuta `rustc` por ti, descarga bibliotecas y ejecuta pruebas.
2.  `cargo check`.
3.  Que es una macro, no una función normal.
4.  La línea 7, columna 5 de `src/main.rs`.
5.  Rust comprueba un programa antes de ejecutarlo, para que un error te cueste unos segundos ahora
    y no una caída más tarde. Si hay un error, no hay programa que ejecutar.

<a id="answers-02-values-and-variables"></a>

## Capítulo 2: Valores y variables

1.  `mut`, como en `let mut x = 1;`.
2.  `mut` permite que una variable cambie su valor, y el tipo sigue siendo el mismo. El sombreado
    crea una variable nueva con el mismo nombre, así que el tipo puede cambiar. Usa el sombreado
    para convertir un valor a otra forma, por ejemplo de texto a número.
3.  `x` es `f64`. `y` es `i32`.
4.  No. `5` es un entero y `2.5` es un flotante, y Rust no los mezcla. Escribe
    `let total: f64 = 5.0 + 2.5;` para que los números y el tipo declarado sean todos flotantes.
5.  `cargo check`.
6.  Imprime un valor en formato de depuración, que funciona con tuplas, arreglos y muchos otros
    tipos.

**Pon las líneas en orden.** `width` y `height` van antes de `area`, porque `area` las usa. Todo lo
demás queda entre `fn main() {` y `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Salida**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Capítulo 3: Funciones y control de flujo

1.  El compilador dice `mismatched types` («tipos que no coinciden»): esperaba `i32` y encontró
    `()`. Quita el punto y coma para que `a * b` sea la expresión que se devuelve.
2.  `3`. La última línea no lleva punto y coma, así que es el valor del bloque.
3.  No. El rango `1..5` se detiene antes del 5. Usa `1..=5` para incluirlo.
4.  La condición de un `if` debe ser un `bool`. Rust no trata los números como verdadero o falso,
    así que un error como `if x = 5` no puede colarse.
5.  Sombrea `x`: el segundo `let` crea una variable nueva, y la anterior queda oculta. Funciona
    porque el sombreado crea una variable nueva, que puede tener un tipo distinto.
6.  Escribe `let mut x = ...;`.

**Pon las líneas en orden.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Salida**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Capítulo 4: Propiedad (ownership)

1.  Cada valor tiene un propietario. Solo hay un propietario a la vez. Cuando el propietario sale
    del ámbito, el valor se descarta.
2.  Puedes seguir usando `a` si su tipo es `Copy`, como un entero, un flotante, un `bool` o un
    `char`. No puedes si tiene datos en el montículo, como un `String`, porque se movió a `b`.
3.  `.clone()` hace una copia completa e independiente, datos del montículo incluidos. Un movimiento
    solo cambia el propietario y no copia ningún dato del montículo.
4.  Cuando su propietario sale del ámbito, es decir, en la llave de cierre del bloque donde vive el
    propietario. Si se movió, decide el ámbito del nuevo propietario.
5.  El `String` se mueve a la función. `name` ya no se puede usar en `main`, y el texto se descarta
    cuando `takes` termina, a menos que se devuelva.
6.  `()`, que significa «nada». El punto y coma convierte la última línea en una sentencia.

**Pon las líneas en orden.** `a` tiene que existir antes de clonarse, y `b` tiene que existir (y ser
`mut`) antes de `push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Salida**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Capítulo 5: Referencias y préstamo (borrowing)

1.  `&` es un préstamo de solo lectura, y puede haber muchos. `&mut` te permite cambiar el valor, y
    solo puede haber uno a la vez, sin ninguna `&` viva al mismo tiempo.
2.  En cada momento puedes tener muchos lectores (`&`) o un escritor (`&mut`), nunca los dos.
3.  `first` es un lector, `push` es un escritor, y `first` se usa después de que el escritor
    empiece. `push` podría mover los datos, y `first` quedaría apuntando a memoria liberada.
4.  `&str`, una referencia a un texto que vive dentro del programa.
5.  Un parámetro `&str` acepta literales de cadena, segmentos de cadenas y `String` completos
    (prestados con `&`). Un parámetro `&String` solo acepta un `String`.
6.  El `String` se movió de `a` a `b`. Ahora `b` es el propietario, y `a` ya no es válida.
7.  `()`, porque el punto y coma la convierte en una sentencia. Eso es un error de tipos cuando la
    función había prometido otra cosa.

**Pon las líneas en orden.** La función va primero. Dentro de `main`, `text` tiene que declararse
con `mut` antes de prestarse con `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Salida**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Capítulo 6: Estructuras y métodos

1.  Un método tiene `self` (de alguna forma) como primer parámetro y se llama con un punto, como
    `r.area()`. Una función asociada no tiene `self` y se llama con `::`, como
    `Rectangle::new(3, 4)`.
2.  `&self` toma prestado para leer, `&mut self` toma prestado para cambiar, y `self` toma la
    propiedad, así que quien llama no puede usar el valor después.
3.  `#[derive(Debug)]`.
4.  No. O toda la variable es `mut`, o no lo es.
5.  `grow` necesita una referencia mutable, y eso requiere `let mut big`. Un `let` simple hace que
    la variable sea de solo lectura.
6.  Se mueve a la función, y tu variable ya no se puede usar, a menos que la estructura sea `Copy` o
    que la función la devuelva.

**Pon las líneas en orden.** Primero va la estructura, luego su `impl`, y luego `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Salida**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Capítulo 7: Enums, Option y match

1.  Cada valor posible debe tener un brazo, o el código no compila. Es útil porque, cuando más
    adelante añades una variante, el compilador te muestra todos los `match` que hay que actualizar.
2.  `Some(5)` es una caja que contiene el número 5. `None` es una caja vacía. Ambos tienen el tipo
    `Option<i32>`.
3.  Son tipos distintos. El `Option` puede estar vacío, y Rust te obliga a decidir qué hacer en ese
    caso antes de poder usar el número de dentro.
4.  Cuando solo te importa un patrón y quieres ignorar el resto.
5.  «Cualquier otro». Encaja con todos los valores y no lo liga a ningún nombre.
6.  `&self` toma prestado el valor para leerlo. `&mut self` lo toma prestado para cambiarlo.
7.  Una, y no puede haber ninguna referencia `&` viva al mismo tiempo.

**Pon las líneas en orden.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Salida**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Capítulo 8: Colecciones: Vec, String y HashMap

1.  `v.get(i)` devuelve un `Option`: `Some(&item)` o `None`. `v[i]` devuelve el elemento, o entra en
    pánico si `i` está fuera de rango.
2.  Un bucle `for` sobre un `Vec` por valor se lo queda (un movimiento). Escribe `for x in &v` para
    tomarlo prestado.
3.  El texto es UTF-8 y un carácter puede usar varios bytes, así que un solo índice no significaría
    un carácter. Usa `.chars()` en su lugar, o un rango de bytes si estás seguro.
4.  Suma uno al contador de `word`, empezando desde cero si la palabra es nueva.
5.  Un `HashMap` no tiene un orden fijo, así que la salida podría cambiar de una ejecución a otra.
6.  `Some(value)` y `None`.
7.  `push` puede mover los elementos a un bloque de memoria más grande, así que la referencia podría
    apuntar a memoria liberada. Rust hace cumplir la regla del lector y el escritor en tiempo de
    compilación.

**Pon las líneas en orden.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Salida**

``` text
2
```

<a id="answers-09-errors"></a>

## Capítulo 9: Gestionar los errores

1.  Un pánico es para errores de programación y termina el programa: un índice más allá del final de
    un `Vec`. Un `Result` es para fallos esperados que debe tratar quien llama: interpretar un texto
    que no es un número.
2.  `Ok(T)` para el éxito y `Err(E)` para el fallo.
3.  Con un `Err`, devuelve ese error desde la función actual de inmediato. Con un `Ok`, te da el
    valor de dentro y la función sigue adelante.
4.  `?` necesita un lugar al que devolver el error. `main` devuelve `()` por defecto, que no puede
    contener un error. Cámbialo para que devuelva un `Result`.
5.  Bien: en una prueba, en un experimento rápido o con un literal que sabes que es válido. Mal: con
    la entrada de un usuario, el contenido de un archivo o datos de una red.
6.  `Option` dice «un valor o nada» (`Some` / `None`). `Result` dice «un valor o un error que
    explica qué salió mal» (`Ok` / `Err`).
7.  `None`. El método `get` devuelve un `Option`, y no hay ningún elemento en el índice 99.

**Pon las líneas en orden.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Salida**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Capítulo 10: Rasgos y genéricos, con calma

1.  `T` representa cualquier tipo. `: PartialOrd` lo restringe a tipos que se pueden comparar con
    `<` y `>`, que es lo que permite a la función comparar dos de ellos.
2.  Una lista de métodos, con un nombre propio, que un tipo promete ofrecer, de modo que se pueda
    escribir código para «cualquier tipo que tenga esto».
3.  `Debug` imprime una forma pensada para programadores (`{:?}`), y se puede derivar. `Display`
    imprime la forma pensada para los usuarios (`{}`), y tienes que escribirlo tú.
4.  La estructura se copia al asignarla y al pasarla a funciones, en lugar de moverse, así que la
    variable anterior sigue siendo utilizable. Todos sus campos también deben ser `Copy`.
5.  De cuáles entradas toma prestada la referencia devuelta, para poder comprobar que el resultado
    no vive más tiempo que ellas. No cambia cuánto vive nada.
6.  Un `enum` genérico con dos variantes, `Some(T)` y `None`.
7.  Un movimiento cambia el propietario y deja inutilizable la variable anterior. Una copia duplica
    un valor pequeño que vive solo en la pila, y ambos siguen siendo utilizables.

**Pon las líneas en orden.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Salida**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Capítulo 11: Cierres e iteradores

1.  Un cierre con dos parámetros, `a` y `b`, que devuelve su suma.
2.  Un cierre captura las variables del lugar donde se creó, normalmente tomándolas prestadas. Una
    función no tiene ese entorno.
3.  Métodos como `map` y `filter` solo construyen un plan. El trabajo ocurre cuando algo pide
    resultados, como `collect`, `sum` o un bucle `for`.
4.  `.iter()` toma prestado cada `String` (`&String`) y deja la lista en paz. `.into_iter()` saca
    cada `String` de la lista y la consume.
5.  Necesita saber qué colección construir. Se lo dices con una anotación de tipo
    (`let v: Vec<i32> = ...`) o con el turbofish (`.collect::<Vec<i32>>()`).
6.  Devuelve ese error de inmediato desde la función actual.
7.  Un `Option`: `Some(&item)` si el índice o la clave existe, `None` si no.

**Pon las líneas en orden.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Salida**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Capítulo 12: Módulos, crates y pruebas

1.  Un paquete es lo que construye Cargo: una carpeta con `Cargo.toml`. Un crate es un programa o
    una biblioteca dentro de él. Un módulo es un grupo de código con nombre dentro de un crate.
2.  Privados. Añade `pub` delante de un elemento para hacerlo visible fuera del módulo.
3.  Trae un nombre al ámbito para que puedas usar un nombre corto en lugar de la ruta completa.
4.  `cargo add <nombre>`.
5.  Marca código que solo se compila cuando ejecutas las pruebas, de modo que las funciones
    auxiliares de las pruebas no acaban en tu programa normal.
6.  Una condición sobre un tipo genérico, como `T: PartialOrd`, que dice qué debe saber hacer el
    tipo.
7.  Ejecuta la tubería del iterador y reúne los elementos en una colección nueva, como un `Vec`.

**Pon las líneas en orden.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Salida**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Capítulo 13: Proyecto: un contador de palabras

1.  Recibe un texto y devuelve un valor, sin archivos ni entrada, así que una prueba puede llamarla
    con una cadena pequeña y comparar el resultado. `main` lee archivos e imprime, y eso es más
    difícil de comprobar.
2.  Solo lee el texto. Un `&str` toma prestado, así que quien llama conserva la propiedad y puede
    pasar un literal, un `String` o un segmento.
3.  Resuelve los empates. Si dos elementos son iguales por recuento, `then` los compara por palabra.
4.  Todo salió bien y no hay ningún valor que devolver. `Ok` es la variante de éxito, y `()` es
    «nada».
5.  `fs::read_to_string(path)?` devuelve un `Err`, y `?` devuelve ese error desde `main`, así que el
    programa lo imprime y termina con un código de fallo.
6.  Puede usar el valor sin ser su propietario. El propietario lo conserva, y el préstamo termina
    cuando la función retorna.
7.  No. `word` se movió al mapa, así que ahora el mapa es su propietario. `String` no es `Copy`.
