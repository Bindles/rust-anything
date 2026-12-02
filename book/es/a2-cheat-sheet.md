<!-- i18n: source=768e7a61 status=draft -->

# Hoja de referencia

<div class="lede">

Todo el libro, en unas pocas páginas. Úsala para consultar algo. No sustituye a los capítulos.

</div>

## Variables y tipos

| Quieres                                                       | Escribes                                                 |
|---------------------------------------------------------------|----------------------------------------------------------|
| Una variable fija                                             | `let x = 5;`                                             |
| Una variable que cambia                                       | `let mut x = 5;`                                         |
| Una constante                                                 | `const MAX: u32 = 100;`                                  |
| Una variable nueva con el mismo nombre (sombreado, shadowing) | `let x = x + 1;`                                         |
| Un tipo explícito                                             | `let x: i64 = 5;`                                        |
| Convertir entre números                                       | `x as f64`                                               |
| Enteros                                                       | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Números de punto flotante                                     | `f32 f64`                                                |
| Otros                                                         | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Una tupla y sus partes                                        | `let t = (1, "a");` `t.0` `t.1`                          |
| Un arreglo (array) de tres elementos, uno de cinco ceros      | `[1, 2, 3]`, `[0; 5]`                                    |

## Funciones y control de flujo

| Quieres                            | Escribes                                               |
|------------------------------------|--------------------------------------------------------|
| Una función                        | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Salir antes de tiempo              | `return x;`                                            |
| If / else                          | `if a > b { ... } else if a == b { ... } else { ... }` |
| Un if como valor                   | `let v = if ok { 1 } else { 2 };`                      |
| Repetir para siempre, con un valor | `let r = loop { break 5; };`                           |
| While                              | `while n > 0 { n -= 1; }`                              |
| For sobre un rango                 | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For sobre una lista                | `for x in &list { }`, `for x in &mut list { }`         |
| Hacia atrás                        | `for i in (0..5).rev() { }`                            |
| Un comentario                      | `// text`                                              |

## Propiedad y préstamo

| Regla                     | En palabras                                                                              |
|---------------------------|------------------------------------------------------------------------------------------|
| Propietario               | Cada valor tiene exactamente un propietario.                                             |
| Movimiento                | Asignar o pasar un valor que tiene propietario lo mueve. El nombre antiguo queda muerto. |
| Descarte                  | Cuando el propietario sale del ámbito, el valor se descarta.                             |
| Copia                     | Los números, `bool`, `char` y las tuplas de ellos se copian, no se mueven.               |
| Clon                      | `x.clone()` hace una copia real cuando se lo pides.                                      |
| Préstamo compartido       | `&x`. Se permiten muchos. Solo lectura.                                                  |
| Préstamo mutable          | `&mut x`. Solo uno, y ningún `&` a su lado.                                              |
| Un préstamo dura          | Desde donde se crea hasta su último uso.                                                 |
| Sin referencias colgantes | Una referencia no puede vivir más tiempo que el valor al que apunta.                     |

| Parámetro        | Significado                                             |
|------------------|---------------------------------------------------------|
| `s: String`      | Tomar la propiedad.                                     |
| `s: &str`        | Mirar el texto. Prefiérelo para el texto que solo lees. |
| `s: &mut String` | Tomar prestado para cambiar.                            |
| `xs: &[i32]`     | Mirar una lista o un arreglo.                           |

## Estructuras, enumeraciones y match

| Quieres                 | Escribes                                                                     |
|-------------------------|------------------------------------------------------------------------------|
| Una estructura (struct) | `struct P { x: i32, y: i32 }`                                                |
| Crear una               | `let p = P { x: 1, y: 2 };`                                                  |
| Un método               | `impl P { fn len(&self) -> i32 { self.x } }`                                 |
| Una función asociada    | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, que se llama con `P::new()` |
| Imprimir para depurar   | `#[derive(Debug)]`, y luego `{:?}` o `{:#?}`                                 |
| Una enumeración (enum)  | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`                 |
| Match                   | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`           |
| Patrones de match       | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                          |
| Un solo caso            | `if let Some(x) = opt { }`                                                   |

## Option y Result

| Tienes                                                         | Escribes                                                |
|----------------------------------------------------------------|---------------------------------------------------------|
| Un valor que puede faltar                                      | `Option<T>`: `Some(x)` o `None`                         |
| Un valor por defecto si falta                                  | `opt.unwrap_or(0)`                                      |
| Un resultado que puede fallar                                  | `Result<T, E>`: `Ok(x)` o `Err(e)`                      |
| Pasar el error hacia arriba                                    | `let x = thing()?;` (la función debe devolver `Result`) |
| Convertir texto                                                | `"42".parse::<i32>()`                                   |
| De Option a Result                                             | `opt.ok_or("missing")`                                  |
| Hacer que el programa falle (solo para pruebas y experimentos) | `.unwrap()`, `.expect("why")`                           |
| Un `main` que puede fallar                                     | `fn main() -> Result<(), Box<dyn std::error::Error>>`   |

## Colecciones

| Quieres                          | Escribes                                                                     |
|----------------------------------|------------------------------------------------------------------------------|
| Una lista                        | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Acceder a un elemento sin riesgo | `v.get(i)` devuelve `Option<&T>`                                             |
| Longitud, último elemento        | `v.len()`, `v.pop()`                                                         |
| Texto                            | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Construir texto                  | `format!("{a}-{b}")`                                                         |
| Caracteres de un texto           | `s.chars()` (nunca `s[0]`)                                                   |
| Un mapa                          | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Buscar                           | `m.get(&k)` devuelve `Option<&V>`                                            |
| Contar con un mapa               | `*m.entry(k).or_insert(0) += 1;`                                             |
| Ordenar                          | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iteradores y cierres

| Quieres                                                  | Escribes                                                                  |
|----------------------------------------------------------|---------------------------------------------------------------------------|
| Un cierre (closure)                                      | `\|x\| x * 2`                                                               |
| Recorrer por préstamo / por préstamo mutable / por valor | `.iter()` / `.iter_mut()` / `.into_iter()`                                |
| Transformar                                              | `.map(\|x\| x * 2)`                                                         |
| Quedarte con algunos                                     | `.filter(\|x\| **x > 3)` (sobre `.iter()`, una referencia a una referencia) |
| Reunir                                                   | `.collect::<Vec<_>>()`                                                    |
| Sumar, contar                                            | `.sum::<i32>()`, `.count()`                                               |
| La primera coincidencia                                  | `.find(\|x\| ...)` devuelve `Option`                                        |
| Alguno / todos                                           | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                          |
| Posición y elemento                                      | `.enumerate()`                                                            |
| Dos listas juntas                                        | `a.iter().zip(b.iter())`                                                  |

## Rasgos y genéricos

| Quieres                                   | Escribes                                                   |
|-------------------------------------------|------------------------------------------------------------|
| Una función genérica                      | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Un rasgo (trait)                          | `trait Speak { fn speak(&self) -> String; }`               |
| Implementarlo                             | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Aceptar cualquier tipo así                | `fn f(x: &impl Speak)` o `fn f<T: Speak>(x: &T)`           |
| Rasgos comunes con derive                 | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Impresión para el usuario                 | `impl std::fmt::Display for T { ... }`                     |
| Una etiqueta de tiempo de vida (lifetime) | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Impresión

| Formato                             | Imprime                                                     |
|-------------------------------------|-------------------------------------------------------------|
| `{}`                                | Texto sin adornos (necesita `Display`)                      |
| `{:?}` / `{:#?}`                    | Forma de depuración / repartida en varias líneas            |
| `{x}`                               | La variable `x`, escrita dentro del texto                   |
| `{:.2}`                             | Dos decimales                                               |
| `{:>6}` `{:<6}` `{:^6}`             | A la derecha, a la izquierda, centrado en seis columnas     |
| `{:04}`                             | Rellenado con ceros hasta cuatro dígitos                    |
| `println!` / `print!` / `eprintln!` | Con salto de línea / sin él / a la salida de error estándar |

## Módulos y Cargo

| Quieres                              | Escribes o ejecutas                            |
|--------------------------------------|------------------------------------------------|
| Un módulo                            | `mod garden { pub fn plant() {} }`             |
| Un módulo en un archivo              | `mod garden;` y el código en `src/garden.rs`   |
| Nombres más cortos                   | `use garden::plant;`                           |
| Un proyecto nuevo                    | `cargo new name`                               |
| Comprobar rápido / ejecutar / probar | `cargo check` / `cargo run` / `cargo test`     |
| Pasar argumentos a tu programa       | `cargo run -- arg1 arg2`                       |
| Compilación de lanzamiento (release) | `cargo build --release`                        |
| Añadir una biblioteca                | `cargo add name`                               |
| Dar formato / analizar               | `cargo fmt` / `cargo clippy`                   |
| Explicar un error                    | `rustc --explain E0382`                        |
| Una prueba                           | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
