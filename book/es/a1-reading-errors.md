<!-- i18n: source=b9eac050 status=draft -->

# Guía de campo de los errores del compilador

<div class="lede">

Verás errores del compilador todos los días, y son el maestro más rápido que tiene Rust. Esta página
te muestra cómo leer uno, y enumera los errores que los principiantes encuentran con más frecuencia,
en lenguaje sencillo y con la solución habitual.

</div>

## Cinco pasos para cualquier error

1.  **Lee el titular.** Es la primera línea, y empieza por `error[E....]`. El código entre
    corchetes, como `E0382`, es el nombre del error. Puedes buscarlo, o ejecutar
    `rustc --explain E0382` para obtener una explicación larga con ejemplos.
2.  **Encuentra el lugar.** La línea que empieza por `-->` da el archivo, la línea y la columna.
3.  **Lee las etiquetas bajo el código.** Rust dibuja marcas (`^^^` y `---`) con notas breves.
    Juntas cuentan una historia: dónde empezó algo, dónde cambió, dónde se usó.
4.  **Busca `help:` y `note:`.** A menudo la solución ya está escrita para ti. Léela antes de
    copiarla. Es una sugerencia, y a veces no es el mejor diseño.
5.  **Arregla el primer error y vuelve a ejecutar.** Los errores siguientes suelen estar causados
    por el primero. Arreglarlo puede eliminar otros cinco.

Ejecuta `cargo check` después de cada cambio pequeño. Es la forma más rápida de preguntarle al
compilador qué piensa.

## Los errores que más verás

| Código  | Titular, en lenguaje sencillo                                                              | La solución habitual                                                                                                   | Capítulo                                                               |
|---------|--------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Usaste un valor después de moverlo.                                                        | Tómalo prestado (`&x`) en lugar de moverlo, o usa `.clone()` si de verdad necesitas una segunda copia.                 | [4](04-ownership.md)                                                   |
| `E0502` | Intentaste cambiar algo mientras se está leyendo.                                          | Termina primero de usar al lector, o reordena las líneas.                                                              | [5](05-borrowing.md)                                                   |
| `E0499` | Dos `&mut` a lo mismo a la vez.                                                            | Usa uno cada vez. Termina el primero antes de empezar el segundo.                                                      | [5](05-borrowing.md)                                                   |
| `E0596` | Intentaste cambiar algo a través de una referencia `&`, o de una variable que no es `mut`. | Escribe `let mut x`, o recibe `&mut` en la firma y pasa `&mut x`.                                                      | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Asignaste a una variable que no es `mut`.                                                  | Escribe `let mut x`.                                                                                                   | [2](02-values-and-variables.md)                                        |
| `E0308` | Tipos que no coinciden: esperaba un tipo y encontró otro.                                  | Convierte (`as`, `.to_string()`, `.parse()`), o corrige el tipo. Busca un punto y coma suelto al final de una función. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Una referencia vive más tiempo que aquello a lo que apunta.                                | Mantén vivo al propietario durante más tiempo, o devuelve un valor del que seas propietario.                           | [5](05-borrowing.md)                                                   |
| `E0004` | Un `match` no cubre todos los casos.                                                       | Añade el brazo que falta, o `_ =>`.                                                                                    | [7](07-enums-and-match.md)                                             |
| `E0277` | Un tipo no tiene la capacidad que el código necesita (falta un rasgo, *trait*).            | Añade el límite, usa `derive` para el rasgo, o usa otro tipo. Para `?`: devuelve un `Result`.                          | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Falta el especificador de tiempo de vida (lifetime).                                       | Añade el `'a` que sugiere el compilador.                                                                               | [10](10-traits-and-generics.md)                                        |
| `E0603` | Usaste algo privado.                                                                       | Añade `pub`.                                                                                                           | [12](12-modules-crates-tests.md)                                       |

Otros cuatro aparecen a menudo, y tienen causas simples. Aquí están, con el código que causa cada
uno.

### E0425: cannot find value

Un nombre mal escrito. El compilador incluso adivina lo que querías decir.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Lo que dice el compilador**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

Llamaste a un método que el tipo no tiene. Revisa la ortografía y busca en la documentación lo que
ofrece el tipo. Los enteros tienen `abs` y `pow`, por ejemplo, pero no `length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Lo que dice el compilador**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

Usaste un nombre que no se ha importado. Añade la línea `use` que sugiere el compilador.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Lo que dice el compilador**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

Rust no pudo deducir un tipo a partir del código. Díselo, con una anotación de tipo o con el
turbofish.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Lo que dice el compilador**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

En este programa la lista nunca recibe ningún elemento, así que Rust no tiene manera de saber su
tipo. Escribe `let items: Vec<i32> = Vec::new();`, o añade un elemento.

## Unos hábitos que ahorran tiempo

- **No pelees con el compilador adivinando.** Pregunta de qué idea trata el error. Casi todos son
  uno de estos: *usado después de moverse* ([capítulo 4](04-ownership.md)), *prestado dos veces* o
  *prestado mientras se cambia* ([capítulo 5](05-borrowing.md)).
- **Dibújalo.** Escribe las variables como cajas y dibuja una flecha por cada referencia. La imagen
  del [capítulo 4](04-ownership.md) explica la mayoría de los errores.
- **Haz el ejemplo más pequeño.** Borra código hasta que el error sea lo único que quede. La forma
  del problema se vuelve clara, y es la mejor manera de pedir ayuda.
- **Confía en la línea `help:`, pero compruébala.** Añadir `.clone()` o `mut` donde dice el
  compilador suele ser correcto, y a veces esconde un problema de diseño.
- **Vuelve a leer el error mañana.** Un error que el lunes no tenía sentido a menudo se lee como
  lenguaje corriente el viernes.
