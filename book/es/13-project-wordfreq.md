<!-- i18n: source=ab0214e4 status=draft -->

# Proyecto: un contador de palabras

<div class="lede">

Ya sabes suficiente Rust para construir una herramienta de verdad. En este capítulo escribimos
`wordfreq`: un programa de línea de comandos que lee un archivo de texto e imprime sus palabras más
frecuentes. Lo construimos en pasos pequeños, lo probamos y usamos casi todas las ideas del libro.

</div>

> **Qué aprenderás.**
>
> - Cómo planificar un programa en piezas pequeñas que se puedan probar.
> - Cómo combinar `HashMap`, `Vec`, cierres (closures), `Result` y `?` en un mismo programa.
> - Cómo leer argumentos de la línea de comandos, archivos y la entrada estándar (standard input).
> - Cómo probar la lógica por separado de la entrada y la salida.

## Qué vamos a construir

**Terminal**

``` bash
wordfreq story.txt 3
```

**Salida**

``` text
   8  the
   4  fox
   3  was
```

El primer argumento es un archivo, y el segundo es cuántas palabras mostrar. Si no das ningún
archivo, el programa lee de la entrada estándar, así que también funciona en una tubería (pipeline).
Si no das la cantidad, muestra cinco.

Antes de escribir una sola línea de código, divide el trabajo en piezas. Este es el hábito más
importante de la programación:

1.  **Contar las palabras** de un texto. Para eso no hacen falta archivos, así que es fácil de
    probar.
2.  **Elegir las primeras** a partir de los recuentos.
3.  **Obtener el texto** de un archivo o de la entrada estándar.
4.  **Imprimir** el resultado e informar de los errores.

Las dos primeras piezas son lógica pura: entra un texto, sale un dato. Las otras tocan el mundo
exterior. Las mantenemos separadas para poder probar la lógica sin ningún archivo.

## Paso 1: contar las palabras

Empieza un proyecto:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Abre `src/main.rs`. Necesitamos una función que reciba un texto y devuelva un mapa de cada palabra a
su recuento. ¿Qué cuenta como palabra? Lo haremos simple: separar por espacios en blanco, quitar la
puntuación de ambos extremos e ignorar las mayúsculas. Así, `The`, `the,` y `THE!` son todas `the`.

> **Predice primero.**
>
> Antes de leer el código, piensa: ¿qué colección del [capítulo 8](08-collections.md) sirve para
> «contar cuántas veces aparece cada cosa»? ¿Qué método de ella usamos para ese mismo trabajo?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Salida**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Lee el cuerpo del bucle como una historia:

- `raw` es un trozo de texto como `"HAT."`. Es un `&str` tomado prestado de `text`, así que todavía
  no se ha copiado nada.
- `trim_matches(...)` quita caracteres de ambos extremos. El cierre `|c: char| !c.is_alphanumeric()`
  es verdadero para cualquier carácter que no sea una letra ni un dígito, como la puntuación
  ([capítulo 11](11-closures-and-iterators.md)).
- `.to_lowercase()` crea un `String` nuevo, del que somos propietarios. Necesitamos ser
  propietarios, porque el mapa lo va a guardar.
- `if word.is_empty() { continue; }` salta una «palabra» que era solo puntuación, como `...`.
- `*counts.entry(word).or_insert(0) += 1;` es la línea de conteo del [capítulo
  8](08-collections.md). Aquí `word` **se mueve** al mapa. Después de esta línea ya no es nuestra
  ([capítulo 4](04-ownership.md)).

Fíjate en que la función recibe `&str`, no `String`. Solo lee el texto, así que lo toma prestado
([capítulo 5](05-borrowing.md)). Quien la llame puede pasar un literal, un `String` prestado con
`&`, o un trozo de uno.

## Paso 2: elegir las primeras

Un `HashMap` no tiene orden, así que lo convertimos en un `Vec` de pares y ordenamos ese vector.
Queremos primero el recuento más grande y, si hay empate, las palabras en orden de la A a la Z, para
que la salida sea siempre la misma.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Salida**

``` text
   3  b
   2  a
```

La función nueva es `top_n`. Veamos sus partes.

- `counts: HashMap<...>` recibe el mapa **por valor**. Esta función es la última que usa el mapa,
  así que toma su propiedad (ownership), y `into_iter()` saca los pares sin copiarlos.
- `.sort_by(|a, b| ...)` ordena con un cierre. `b.1.cmp(&a.1)` compara los recuentos poniendo `b`
  primero, lo que invierte el orden, de modo que el recuento más grande va primero. `.then(...)`
  solo se usa cuando los recuentos son iguales, y entonces compara las palabras, `a` antes que `b`.
- `truncate(n)` recorta la lista a `n` elementos como máximo. Si hay menos, no hace nada.

Los pares son tuplas `(String, usize)`. `.0` es la palabra y `.1` es el recuento ([capítulo
2](02-values-and-variables.md)).

## Paso 3: probar la lógica

Las dos funciones son puras, lo que facilita las pruebas. Añadimos un módulo de pruebas al final
([capítulo 12](12-modules-crates-tests.md)). Cada prueba llama a una función con una entrada pequeña
y comprueba la respuesta.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Salida**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Todo en verde. La prueba del medio es la más interesante: comprueba un caso que es fácil olvidar,
una entrada hecha solo de puntuación. Cuando encuentres un error más adelante, escribe primero una
prueba como esta.

## Paso 4: archivos, argumentos y errores

Ahora el mundo exterior. Necesitamos leer los argumentos de la línea de comandos, obtener el texto
de un archivo o de la entrada estándar, e informar de los problemas con educación. Cada una de estas
cosas puede fallar, así que devolvemos un `Result` desde `main` y usamos `?` ([capítulo
9](09-errors.md)).

Sustituye `main` por esta:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Léela despacio. Usa muchas cosas que ya conoces.

- `env::args()` da un iterador sobre las palabras de la línea de comandos. La primera es el nombre
  del propio programa, así que `.skip(1)` la descarta. `args.next()` toma la siguiente como un
  `Option<String>`: `Some` si el usuario la escribió, `None` si no.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` lee la cantidad opcional. Si
  escribió algo que no es un número, `?` devuelve el error desde `main`. Si no escribió nada, el
  valor por defecto es 5.
- `match path { ... }` elige de dónde viene el texto. `fs::read_to_string(path)?` lee un archivo
  entero en un `String`, y `?` se ocupa de un archivo que no existe. Si no hay archivo,
  `io::read_to_string(io::stdin())?` lee todo lo que llega por la tubería.
- El bucle `for` imprime cada par. `{count:>4}` alinea el recuento a la derecha en cuatro columnas.
- `Ok(())` dice: todo salió bien y no hay nada que devolver.

Añade las líneas `use` arriba y este es el programa completo:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Los comentarios `///` son *comentarios de documentación*: describen el elemento que tienen debajo, y
hay herramientas que pueden convertirlos en documentación.

## Paso 5: pruébalo

Crea un archivo de texto pequeño llamado `story.txt` en la carpeta del proyecto:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Ahora ejecútalo con una cantidad, sin ella y a través de una tubería:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Salida**

``` text
   8  the
   4  fox
   3  was
```

(El `--` le dice a `cargo` que lo que sigue pertenece a *tu* programa y no a `cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Salida**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Salida**

``` text
   2  be
   2  to
   1  not
   1  or
```

Los empates se ordenan de la A a la Z, así que `be` va antes que `to`, y `not` antes que `or`. Ese
es el comportamiento que probamos.

Veamos ahora cómo se ve un error, con una cantidad incorrecta y con un archivo que falta:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Salida**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Los dos fallan limpiamente, con un mensaje y un código de salida distinto de cero, y nada entra en
pánico. Los mensajes no son muy amables, y mejorarlos es un buen primer cambio para que lo hagas tú
(mira *Créalo* más abajo).

## Últimos retoques

Dos herramientas hacen que tu código se parezca al de todo el mundo. Ejecútalas antes de compartir
un proyecto:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` da formato a tu código de la manera estándar. `cargo clippy` es un analizador (linter):
lee tu código y sugiere mejoras, a menudo con una explicación. El programa de este capítulo pasa
ambos sin ningún mensaje.

Cuando quieras un programa más rápido para compartir con otras personas, compílalo en modo de
lanzamiento (release):

**Terminal**

``` bash
cargo build --release
```

El resultado está en `target/release/wordfreq`. Puedes copiar ese único archivo a otra máquina del
mismo tipo (mismo sistema operativo y misma CPU), sin tener Rust instalado.

## Mira atrás: lo que has usado

Este programa pequeño usó una gran parte del libro:

| Idea                               | Dónde apareció                            | Capítulo |
|------------------------------------|-------------------------------------------|----------|
| Funciones, `if`, `for`, `continue` | `count_words`                             | 3        |
| Préstamo con `&str`                | el parámetro `text`                       | 5        |
| Propiedad y movimientos            | `word` movida al mapa, `counts` a `top_n` | 4        |
| Tuplas                             | `(String, usize)`                         | 2        |
| `HashMap`, `Vec`, `String`         | los datos                                 | 8        |
| `Option` y `match`                 | los argumentos                            | 7        |
| `Result`, `?`, `Box<dyn Error>`    | `main`                                    | 9        |
| Cierres, ordenación                | `trim_matches`, `sort_by`                 | 11       |
| `mod tests`, `assert_eq!`          | las pruebas                               | 12       |

## Créalo

> **Créalo.**
>
> Elige una o más, hazlas de una en una y ejecuta las pruebas después de cada una.
>
> 1.  **Un error más amable.** Si no se puede abrir el archivo, imprime
>     `could not read 'missing.txt'` en lugar del error en bruto. (Pista: usa `match` sobre
>     `fs::read_to_string(&path)`, y `std::process::exit(1)` después de imprimir en la salida de
>     error estándar con `eprintln!`.)
> 2.  **Una longitud mínima.** Añade un tercer argumento, la longitud mínima de palabra, e ignora
>     las palabras más cortas. Escribe primero una prueba.
> 3.  **Mostrar un porcentaje.** Para cada palabra, imprime también qué porcentaje del total
>     representa. Necesitas el total.
> 4.  **Las palabras más largas.** Añade una función `longest_words(counts, n)` y una prueba para
>     ella.
> 5.  **Una estructura.** Sustituye las tuplas por
>     `struct WordCount { word: String, count: usize }`, con `#[derive(Debug, PartialEq)]`.
>     Actualiza las pruebas.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Por qué `count_words` es una buena función para probar, en comparación con `main`?
> 2.  ¿Por qué `count_words` recibe `&str` y no `String`?
> 3.  ¿Qué hace `.then(...)` en el cierre de `sort_by`?
> 4.  ¿Qué significa `Ok(())` al final de `main`?
> 5.  ¿Qué pasaría si el usuario pasa un archivo que no existe? ¿Qué línea lo decide?
> 6.  *Del [capítulo 5](05-borrowing.md):* ¿Qué significa que una función tome prestado un valor?
> 7.  *Del [capítulo 4](04-ownership.md):* Después de `*counts.entry(word).or_insert(0) += 1;`,
>     ¿puedes seguir usando `word`? ¿Por qué sí o por qué no?
>
> [Las respuestas están al final del libro.](answers.md#answers-13-project-wordfreq)

> **Resumen.**
>
> - Divide un programa en lógica pura (fácil de probar) y entrada/salida (que se mantiene mínima).
> - Planifica en pasos pequeños y ejecuta el código después de cada uno.
> - `main` puede devolver `Result<(), Box<dyn Error>>` para que `?` funcione con archivos y números.
> - Las pruebas protegen la lógica. `cargo fmt` y `cargo clippy` mantienen el código ordenado.
> - Ya conoces el núcleo de Rust. Los apéndices te dan una guía de campo, una hoja de referencia, un
>   glosario y los siguientes pasos.
