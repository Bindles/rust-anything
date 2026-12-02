<!-- i18n: source=ea6859c1 status=draft -->

# Gestionar los errores

<div class="lede">

Las cosas salen mal: falta un archivo, un usuario escribe «cuarenta» donde debía ir un número, una
llamada de red falla. Rust trata esto como parte del tipo de una función, así que no puedes
olvidarte de ello. Este capítulo te muestra cómo.

</div>

> **Qué aprenderás.**
>
> - La diferencia entre un error de programación (un pánico) y un fallo esperado (un `Result`).
> - Cómo funciona `Result<T, E>` y cómo tratarlo con `match`.
> - Cómo el operador `?` pasa un error hacia arriba, a quien llama.
> - Cuándo son aceptables `unwrap` y `expect`.

## Dos tipos de fallo

Rust divide los fallos en dos grupos.

- **Errores de programación.** El programa está en un estado que debería ser imposible: un índice
  más allá del final, un valor que se suponía que estaba ahí. La respuesta correcta es detenerse, y
  hacerlo con ruido. Rust lo llama **pánico** (*panic*).
- **Fallos esperados.** Puede que un archivo no exista. Puede que la entrada no sea un número. Esto
  es normal, y el programa debe decidir qué hacer. Rust los devuelve como un **`Result`**.

Ya has visto pánicos: `v[99]` en una lista corta. También puedes provocar uno a mano con
`panic!("message")`, o llamando a `unwrap` sobre algo que ha fallado:

> **Predice primero.**
>
> `"forty"` no es un número. ¿Qué crees que hace `parse` y qué hace `unwrap` con el resultado?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Lo que dice el programa**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Un pánico imprime el lugar y la razón, y el programa termina con un código de salida distinto de
cero. Eso está bien cuando se trata de un error de programación. No está bien para algo que un
usuario puede provocar al teclear, y por eso importa la siguiente sección.

## Result: éxito o fallo, como un valor

`parse` no adivina. Devuelve un `Result`, un `enum` de la biblioteca estándar:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` contiene el valor correcto, de tipo `T`. `Err(error)` contiene el error, de tipo `E`. Es
la misma idea que `Option` del [capítulo 7](07-enums-and-match.md), con una razón añadida al fallo.
Usa `match` para tratar los dos casos:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Salida**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` le dice a `parse` qué tipo debe producir. El pequeño `::<i32>` se llama *turbofish*
(«pez turbo») y se usa cuando Rust no puede deducir el tipo por sí mismo.

## Devolver Result desde tus propias funciones

Cuando tu propia función puede fallar, devuelve un `Result`. Aquí el error es un simple `String`,
que basta para un primer programa:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Salida**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

La firma `Result<u32, String>` es una promesa para cualquiera que la llame: *recibirás una edad, o
recibirás un mensaje que explica por qué no.* Quien llama no puede usar la edad sin tratar antes el
caso `Err`.

## El operador ?

Cuando una función llama a varias cosas que pueden fallar, tratar cada una con `match` se vuelve
ruidoso. El operador `?` hace por ti lo habitual: si el valor es `Ok`, saca el valor y sigue
adelante. Si es `Err`, **devuelve ese error desde la función actual de inmediato** (Figura 14).

<figure>
<img src="figures/result.svg"
alt="Figura 14. Tres pasos, cada uno de los cuales puede fallar. En cada ? el programa se queda en la vía de Ok o se va a la vía de Err y se salta el resto." />
<figcaption aria-hidden="true"><strong>Figura 14.</strong> Tres pasos, cada uno de los cuales puede
fallar. En cada ? el programa se queda en la vía de Ok o se va a la vía de Err y se salta el
resto.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Salida**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

La línea `part.trim().parse()?` es el punto central. Con un número incorrecto, `sum_numbers` se
detiene en ese momento y entrega el error a quien la llamó. No hay `match`, y el error no se puede
ignorar. El `?` es una forma corta de decir «o devuelve el error». También convierte el error al
tipo de error de la función, y por eso `Box<dyn Error>` puede aceptar cualquier error estándar.

Solo puedes usar `?` dentro de una función que a su vez devuelva un `Result` (o un `Option`). `main`
no devuelve nada por defecto, así que esto falla:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Lo que dice el compilador**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

El mensaje completo del compilador también sugiere la solución: cambia `main` para que devuelva un
`Result`. El tipo habitual para principiantes es `Result<(), Box<dyn Error>>`. Léelo así: «nada si
todo va bien, o *cualquier clase de error* si algo falla». `Box<dyn Error>` es una caja que puede
contener cualquier tipo de error, así que `?` funciona con todos ellos.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Lo que dice el programa**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Cuando `main` devuelve un `Err`, el programa lo imprime y sale con un código de fallo. Cuando todo
funciona, `main` termina con `Ok(())`: el `()` significa «nada que devolver» y `Ok` lo envuelve.
Este patrón es la base del proyecto del [capítulo 13](13-project-wordfreq.md).

## Convertir un Option en un Result

A veces tienes un `Option` y quieres un error con una razón. `ok_or` lo hace:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Salida**

``` text
Ok("hello")
Err("the text is empty")
```

## Leer la entrada

Un programa real recibe su texto del usuario. Este lee una línea e intenta convertirla en un número.
No puedes ejecutarlo como parte de este libro, porque se queda esperándote, pero puedes ejecutarlo
tú mismo con `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line` también devuelve un `Result`, porque la lectura puede fallar. Aquí usamos `expect`, que
hace fallar el programa con nuestro mensaje. Para un programa diminuto es aceptable. Una herramienta
de la que dependa la gente usaría `?`. La línea `read_line(&mut input)` presta nuestro `String` como
un `&mut`, y `read_line` le añade al final el texto escrito (otra vez el [capítulo
5](05-borrowing.md)).

## ¿Cuándo está bien usar unwrap?

`unwrap()` y `expect("why this cannot fail")` convierten un error en un pánico. Úsalos:

- **en ejemplos y experimentos rápidos**, donde un fallo del programa no importa,
- **en pruebas**, donde un pánico es la forma en que falla una prueba,
- **cuando sabes que el fallo es imposible**, como al interpretar un literal que acabas de escribir:
  `"42".parse::<i32>().unwrap()`.

Si usas `expect`, escribe la *razón* por la que la llamada debería funcionar. Cuando falle, sabrás
qué creía quien escribió el código:

``` text
the list should not be empty
```

No los uses para nada que un usuario, un archivo o una red puedan hacer mal. Para eso, devuelve un
`Result` y usa `?`.

> **¿Vienes de otro lenguaje?.**
>
> - **JavaScript, Python, Java, C#:** las excepciones suben por la pila de llamadas, y en Python,
>   JavaScript y C# la firma de la función no te avisa. (Las excepciones comprobadas de Java sí,
>   pero solo algunas.) En Rust la posibilidad de fallo está en el tipo de retorno, y `?` es una
>   forma visible, de un solo carácter, de pasarla hacia arriba.
> - **Go:** `Result` y `?` son la misma idea que `val, err := ...; if err != nil { return err }`,
>   con la comprobación integrada en el tipo.
> - **C:** se acabaron los códigos de retorno `-1` que nadie comprueba. Un `Result` que se ignora
>   produce una advertencia del compilador.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Esta función lee un número a partir de un texto y lo duplica, o devuelve el error de
> interpretación. Pon las líneas en orden.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  En `parse_age`, añade una segunda regla: una edad menor que 1 también es un error.
> 2.  En `sum_numbers`, añade un número demasiado grande para un `i32`, como `99999999999`, y lee el
>     error. ¿Es del mismo tipo que `InvalidDigit`?
> 3.  Sustituye `?` por `.unwrap()` en `sum_numbers` y llámala con `"1, x"`. ¿Qué cambia?
> 4.  Haz que `main` devuelva `Result<(), Box<dyn Error>>` y usa `?` en una de las llamadas.

## Créalo

> **Créalo.**
>
> Escribe `fn divide(a: f64, b: f64) -> Result<f64, String>` que devuelva un error cuando `b` sea
> cero. Llámala con unos cuantos pares e imprime cada respuesta o mensaje.
>
> Después escribe `fn average(numbers: &[f64]) -> Result<f64, String>` que devuelva un error para un
> segmento vacío y, en caso contrario, el promedio. Pista: `numbers.iter().sum::<f64>()`.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Cuál es la diferencia entre un pánico y un `Result`? Pon un ejemplo de cada uno.
> 2.  ¿Cuáles son las dos variantes de `Result<T, E>`?
> 3.  ¿Qué hace `?` con un `Err`? ¿Y con un `Ok`?
> 4.  ¿Por qué `?` no compila dentro de un `main` que no devuelve nada?
> 5.  Nombra un lugar donde `unwrap` está bien y otro donde no.
> 6.  *Del [capítulo 7](07-enums-and-match.md):* ¿Cuál es la diferencia entre `Option` y `Result`?
> 7.  *Del [capítulo 8](08-collections.md):* ¿Qué devuelve `v.get(99)` en una lista corta?
>
> [Las respuestas están al final del libro.](answers.md#answers-09-errors)

> **Resumen.**
>
> - Un pánico es para errores de programación. Un `Result<T, E>` es para fallos que esperas.
> - `match` trata `Ok` y `Err`. `?` pasa un `Err` hacia arriba, a quien llama, y desenvuelve un
>   `Ok`.
> - Una función que usa `?` debe devolver a su vez un `Result`. Para `main`, usa
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` y `expect` entran en pánico. Resérvalos para pruebas, experimentos y casos imposibles.
