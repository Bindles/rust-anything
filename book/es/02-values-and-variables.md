<!-- i18n: source=45a1d5c2 status=draft -->

# Valores y variables

<div class="lede">

Un programa es sobre todo valores que van de un lado a otro: números, texto, respuestas de sí o no.
Este capítulo muestra cómo los guarda Rust, por qué las variables no cambian a menos que lo pidas y
cuáles son los tipos básicos.

</div>

> **Qué aprenderás.**
>
> - Cómo crea `let` una variable y por qué es fija por defecto.
> - Para qué sirven `mut`, el sombreado (shadowing) y `const`.
> - Los tipos básicos: enteros, flotantes, `bool`, `char`, tuplas y arreglos (arrays).
> - Cómo imprimir valores con `{}` y `{:?}`.

## Las variables son fijas por defecto

Creas una variable con `let`. Cuando ya tiene un valor, lo conserva.

> **Predice primero.**
>
> ¿Compilará este programa? Si no, ¿de qué crees que se quejará el compilador?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

No compila. Esto es lo que dice el compilador, abreviado a las líneas importantes:

**Lo que dice el compilador**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Inmutable* significa «que no puede cambiar». En Rust, una variable es inmutable a menos que añadas
la palabra clave `mut`. El compilador incluso te muestra la solución: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Salida**

``` text
x is 5
x is 6
```

¿Por qué un lenguaje te obligaría a pedir el cambio? Porque la mayoría de las variables nunca
necesitan cambiar, y cuando lees código, una variable fija es una cosa menos que seguir. Un `mut` en
el código te avisa: *vigila esta.*

## Imprimir valores

Ya has visto `{x}` dentro de `println!`. Un nombre de variable entre llaves se sustituye por el
valor de esa variable. También puedes dejar las llaves vacías y enumerar los valores después del
texto.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Salida**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` significa «dos dígitos después del punto decimal». `{:>6}` alinea a la derecha en un campo
de seis caracteres de ancho, `{:<6}` alinea a la izquierda y `{:^6}` centra. No necesitas
memorizarlos. Búscalos cuando los necesites.

Para los valores que no tienen una forma de texto simple, como las tuplas y las listas, usa `{:?}`.
La `?` significa «formato de depuración»: una forma pensada para programadores.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Salida**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Sombreado (shadowing): una variable nueva con el mismo nombre

Puedes crear una variable nueva con `let` usando un nombre que ya existe. La nueva *sombrea* a la
anterior: desde esa línea, el nombre se refiere a la variable nueva.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Salida**

``` text
3
```

El primer `spaces` es texto. El segundo `spaces` es un número. El sombreado te permite cambiar el
tipo conservando un buen nombre. `mut` no puede hacerlo, porque una variable `mut` conserva su tipo
para siempre.

> **Ojo.**
>
> `let x = 6;` no es lo mismo que `x = 6;`. La primera crea una variable **nueva**. La segunda
> **cambia** una existente, y solo funciona con `mut`.

## Constantes

Una `const` es un valor fijo durante todo el programa. Por convención su nombre va en mayúsculas, y
debe tener un tipo.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Salida**

``` text
3600
```

Usa una constante para un número que tiene un significado, de modo que nadie tenga que preguntarse
de dónde salió `3600`.

## Tipos

Todo valor tiene un *tipo*: dice qué clase de cosa es el valor. Rust normalmente deduce el tipo por
ti (*inferencia de tipos*), y también puedes escribirlo con dos puntos: `let x: i32 = 5;`.

**Los enteros** son números sin decimales. El nombre indica el tamaño: `i8`, `i16`, `i32`, `i64`,
`i128` tienen signo (pueden ser negativos). `u8`, `u16`, `u32`, `u64`, `u128` no tienen signo (del
cero hacia arriba). Si nada más decide el tipo, un entero es `i32`.

**Los flotantes** son números con punto decimal: `f32` y `f64`. El tipo por defecto es `f64`.

**`bool`** es `true` o `false`.

**`char`** es un carácter, entre comillas simples: `'a'`, `'7'`, `'é'`, `'🦀'`. Un `char` ocupa
cuatro bytes, así que puede contener cualquier carácter Unicode.

Los tamaños son reales, y los medimos (Figura 5). Un `char` ocupa cuatro bytes y un `bool`, uno.
Fíjate en `String` y `&str`: ocupan más espacio que la mayoría de los números sueltos, porque además
recuerdan dónde están sus caracteres y cuántos hay (un `String` también guarda su capacidad). Lo
veremos en el [capítulo 4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Figura 5. Tamaño en bytes de los tipos más comunes, medido con std::mem::size_of. Los tipos de texto, en naranja, son más grandes que la mayoría de los números porque llevan un puntero y una longitud." />
<figcaption aria-hidden="true"><strong>Figura 5.</strong> Tamaño en bytes de los tipos más comunes,
medido con std::mem::size_of. Los tipos de texto, en naranja, son más grandes que la mayoría de los
números porque llevan un puntero y una longitud.</figcaption>
</figure>

### Los tipos no se mezclan

Rust nunca convierte en silencio un tipo de número en otro. Sumar un `i32` y un `i64` es un error.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Lo que dice el compilador**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(El compilador imprime un segundo mensaje parecido sobre `i32 + i64`. Lee el primero.) Para
convertir, lo dices con `as`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Salida**

``` text
15
44
3
```

Mira las dos últimas líneas. `as` puede perder información. `300` no cabe en un `u8`, así que el
resultado da la vuelta y se queda en `44`. `3.99` se convierte en `3`: los decimales se cortan.
Convierte a propósito y sé consciente de lo que cedes.

> **¿Vienes de otro lenguaje?.**
>
> - **JavaScript:** allí hay un solo tipo `number`. Rust tiene muchos, y tú eliges. El `x | 0` de
>   JavaScript reduce un número a 32 bits, pero el valor sigue siendo un `number` normal, y tienes
>   que repetir el truco después de cada cálculo. Un `i32` de Rust siempre tiene 32 bits.
> - **Python:** allí los enteros nunca se desbordan. En Rust un `i32` tiene un rango fijo. En una
>   compilación de depuración (debug), pasarse del rango detiene el programa con un pánico. En una
>   compilación `--release` da la vuelta en silencio, así que comprueba tú mismo el rango cuando
>   importe.
> - **C y C++:** Rust no hace conversiones automáticas entre tipos de número. Tampoco te deja leer
>   una variable antes de que tenga un valor.

## Tuplas y arreglos

Una **tupla** (tuple) agrupa unos pocos valores que pueden tener tipos distintos. Su tamaño es fijo.
Accedes a una parte con un punto y una posición, contando desde cero.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Salida**

``` text
Ada is 36
Ada / 36
```

La línea `let (name, age, _) = person;` *desempaqueta* la tupla en tres partes. El `_` significa
«este no lo necesito».

Un **arreglo** (array) contiene varios valores del **mismo** tipo, también con tamaño fijo. Accedes
a un elemento con corchetes, otra vez desde cero.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Salida**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` significa «cinco copias de 0». Los arreglos no pueden crecer. Cuando necesites una lista
que crezca, usarás un `Vec`, en el [capítulo 8](08-collections.md).

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Estas líneas forman un programa que imprime `area = 12`. Colócalas en el orden correcto.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  Haz que `x` del primer ejemplo sea `mut` y luego cambia `x` tres veces.
> 2.  Sombrea `x` de modo que la primera sea un número y la segunda sea el texto `"five"`. Imprime
>     las dos.
> 3.  Prueba `let n: u8 = 256;` y lee el error.
> 4.  Cambia `{:.2}` por `{:.0}` y `{:.5}`. ¿Qué le pasa a `3.14159`?

## Créalo

> **Créalo.**
>
> Escribe un programa que convierta una temperatura de grados Celsius a Fahrenheit. Usa
> `f = c * 9.0 / 5.0 + 32.0`. Imprime `100 C = 212 F`, usando variables para los dos números.
>
> Pista: usa `f64` y escribe los números con punto decimal (`9.0`, no `9`), porque Rust no mezcla
> enteros y flotantes.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Qué palabra clave te permite cambiar una variable?
> 2.  ¿Cuál es la diferencia entre `mut` y el sombreado? ¿Cuándo usarías el sombreado?
> 3.  ¿De qué tipo es `let x = 2.5;`? ¿De qué tipo es `let y = 7;`?
> 4.  ¿Compilará `let total: i32 = 5 + 2.5;`? ¿Por qué o por qué no?
> 5.  *Del [capítulo 1](01-hello-cargo.md):* ¿Qué comando comprueba tu código sin generar un
>     programa?
> 6.  ¿Qué hace `{:?}` en `println!`?
>
> [Las respuestas están al final del libro.](answers.md#answers-02-values-and-variables)

> **Resumen.**
>
> - `let` crea una variable. Es fija a menos que añadas `mut`.
> - El sombreado crea una variable nueva con un nombre antiguo, y puede cambiar el tipo.
> - Los enteros (`i32`, `u8`…), los flotantes (`f64`), `bool`, `char`, las tuplas y los arreglos son
>   los tipos básicos.
> - Rust nunca mezcla tipos de número por sí mismo. Usa `as` y sé consciente de lo que pierdes.
> - `{}` imprime texto normal. `{:?}` imprime una forma de depuración.
