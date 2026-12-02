<!-- i18n: source=611137c1 status=draft -->

# Módulos, crates y pruebas

<div class="lede">

Un programa de un solo archivo con cincuenta funciones es difícil de leer. Este capítulo muestra
cómo dividir el código en módulos y archivos, cómo usar las bibliotecas de otras personas y cómo
escribir pruebas para poder cambiar el código sin miedo.

</div>

> **Qué aprenderás.**
>
> - Cómo organizan el código `mod`, `pub` y `use`.
> - Cómo dividir un programa en varios archivos.
> - Cómo añadir una biblioteca (un *crate*) con `cargo add`.
> - Cómo escribir y ejecutar pruebas con `cargo test`.

## Palabras que oirás

- Un **paquete** (*package*) es lo que crea `cargo new`: una carpeta con un `Cargo.toml`.
- Un **crate** es una unidad de compilación: o un programa (un *crate binario*, que empieza en
  `src/main.rs`) o una biblioteca (un *crate de biblioteca*, que empieza en `src/lib.rs`). Un
  paquete contiene uno o más crates.
- Un **módulo** (*module*) es un grupo de código con nombre dentro de un crate.

## Módulos

Un módulo agrupa elementos relacionados y decide cuáles de ellos son visibles desde fuera. Se
escribe con `mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Salida**

``` text
planted beans
carrot
```

Los módulos forman un árbol (Figura 16). Lo recorres con `::`, como las carpetas en una ruta.

<figure>
<img src="figures/module-tree.svg"
alt="Figura 16. Un crate es un árbol de módulos. El propio crate es la raíz. Una ruta como crate::kitchen::cook nombra una función bajando por el árbol." />
<figcaption aria-hidden="true"><strong>Figura 16.</strong> Un crate es un árbol de módulos. El
propio crate es la raíz. Una ruta como crate::kitchen::cook nombra una función bajando por el
árbol.</figcaption>
</figure>

### Los elementos son privados por defecto

> **Predice primero.**
>
> `plant` está escrita sin `pub`. `main` está fuera del módulo `garden` y la llama. ¿Compilará?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Lo que dice el compilador**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Los elementos dentro de un módulo son privados: el código de fuera no puede alcanzarlos. Añade `pub`
para compartir uno. Es un buen valor por defecto. Un módulo puede mantener ocultas sus funciones
auxiliares y mostrar al resto del programa solo un conjunto pequeño y ordenado de funciones.

### Nombres más cortos con use

Escribir rutas largas cansa. `use` trae un nombre al ámbito:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Salida**

``` text
27
16
```

Ya has usado `use` para `std::collections::HashMap`. Dentro de un módulo, `super::` significa «el
módulo que tengo encima», y `crate::` significa «la raíz de este crate».

## Dividir en archivos

Cuando un módulo crece, dale su propio archivo. Pon el código en `src/garden.rs`, y en `src/main.rs`
escribe `mod garden;` con punto y coma en lugar de llaves. Rust carga el archivo por ti.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      tiene la línea  mod garden;
    └── garden.rs    contiene el código del módulo garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

El código es exactamente el que estaba dentro de `mod garden { ... }`, solo que movido. Las llaves
pasan a ser el archivo, y `garden::plant` sigue funcionando.

## Usar una biblioteca

Las bibliotecas de Rust se llaman crates, y se comparten en [crates.io](https://crates.io). Se
añaden con `cargo add`. Como ejemplo, tomemos `itertools`, una biblioteca de métodos extra para
iteradores.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo edita `Cargo.toml` por ti:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Cuando leas esto, el número de versión puede ser más nuevo, y no pasa nada. Ahora úsala en
`src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Salida**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo descargó el crate y el crate del que depende, los compiló y ejecutó tu programa. La primera
compilación tarda más, y las siguientes reutilizan el trabajo. Cargo también escribió un archivo
llamado `Cargo.lock`, que registra las versiones exactas que usó para que tu compilación sea la
misma mañana.

> **Ojo.**
>
> Un crate es código de otra persona, y se ejecuta con los mismos permisos que el tuyo. Prefiere
> crates muy usados y mantenidos, lee su documentación en [docs.rs](https://docs.rs) y mantén corta
> tu lista de dependencias.

## Pruebas

Una prueba es una función que comprueba que otro código funciona. Rust trae las pruebas
incorporadas, sin ninguna biblioteca extra. Marcas una función con `#[test]` y usas
`assert_eq!(left, right)` para comparar. Una prueba pasa si termina y falla si entra en pánico.

Lo habitual es poner las pruebas en un módulo al final del mismo archivo, marcado con `#[cfg(test)]`
para que solo se compile cuando pruebas:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` trae a las pruebas todo lo del módulo de arriba. Ejecútalas con:

**Terminal**

``` bash
cargo test
```

**Salida**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` imprime algunas líneas más sobre la compilación y dónde están las pruebas. Estas son
las que importan.) Ahora rompe una a propósito. Cambia el valor esperado de la segunda prueba a
`-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Lo que dice el compilador**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Un buen mensaje de fallo te dice el nombre de la prueba, en qué línea y los dos valores. Fíjate en
que una prueba que falla no detiene a las demás. Corrige el número, ejecuta otra vez y la línea se
pone en verde.

> **Consejo.**
>
> Escribe una prueba cuando encuentres un error: primero escribe una prueba que falle por culpa del
> error y luego corrige el código hasta que pase. El error ya no puede volver sin que nadie se
> entere. Más adelante en este libro, el ejemplo más grande es el [capítulo
> 13](13-project-wordfreq.md), donde las pruebas nos dan la confianza para cambiar el código.

También puedes probar que algo sale mal, con `#[should_panic]`, y las pruebas pueden devolver un
`Result` para que puedas usar `?` dentro de ellas. Por ahora, `assert_eq!` y `assert!` cubren casi
todas las necesidades.

> **¿Vienes de otro lenguaje?.**
>
> - **JavaScript:** `cargo test` es como Jest o Vitest, pero incorporado. **Python:** como `pytest`,
>   con la prueba junto al código.
> - **Java:** `mod tests` es como una clase de JUnit en el mismo archivo. **Go:** la misma idea que
>   `go test`.
> - **npm, pip, Maven:** `Cargo.toml` es `package.json`, y `Cargo.lock` es `package-lock.json`.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa tiene un módulo con una función pública, a la que `main` llama mediante un `use`.
> Pon las líneas en orden.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  Quita el `pub` de `garden::vegetables` y lee el error.
> 2.  Añade un `#[test]` para `cube` (dentro del ejemplo del módulo) y ejecuta `cargo test`.
> 3.  Ejecuta `cargo add fastrand` en un proyecto nuevo y mira qué cambió en `Cargo.toml`.
> 4.  Escribe una prueba que esperes que falle y lee el mensaje de fallo completo.

## Créalo

> **Créalo.**
>
> Crea un proyecto con un módulo `temperature` que tenga dos funciones públicas, `c_to_f` y
> `f_to_c`, las del [capítulo 2](02-values-and-variables.md). Mueve el módulo a su propio archivo.
> Añade un módulo de pruebas que compruebe que `c_to_f(100.0) == 212.0` y que convertir de ida y
> vuelta da el mismo valor (para un valor que sea exacto en punto flotante, como `0.0`).

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Cuál es la diferencia entre un paquete, un crate y un módulo?
> 2.  Los elementos de un módulo, ¿son públicos o privados por defecto? ¿Cómo lo cambias?
> 3.  ¿Qué hace `use`?
> 4.  ¿Qué comando añade una biblioteca a tu proyecto?
> 5.  ¿Qué hace `#[cfg(test)]`?
> 6.  *Del [capítulo 10](10-traits-and-generics.md):* ¿Qué es un límite de rasgo?
> 7.  *Del [capítulo 11](11-closures-and-iterators.md):* ¿Qué hace `.collect()`?
>
> [Las respuestas están al final del libro.](answers.md#answers-12-modules-crates-tests)

> **Resumen.**
>
> - Un paquete contiene crates. Un crate es un árbol de módulos. Las rutas usan `::`.
> - Los elementos son privados hasta que escribes `pub`. `use` acorta las rutas.
> - `mod name;` carga un módulo desde `name.rs`.
> - `cargo add` añade una biblioteca. `Cargo.lock` fija las versiones exactas.
> - `#[test]` y `assert_eq!` escriben una prueba. `cargo test` las ejecuta todas.
