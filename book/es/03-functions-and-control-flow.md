<!-- i18n: source=71eff349 status=draft -->

# Funciones y control de flujo

<div class="lede">

Ya sabes guardar valores. Este capítulo trata de hacer cosas con ellos: agrupar pasos en funciones,
tomar decisiones con `if` y repetir trabajo con bucles. También enseña la idea que más sorprende a
los recién llegados: en Rust, casi todo es una expresión.

</div>

> **Qué aprenderás.**
>
> - Cómo escribir una función con parámetros y un valor de retorno.
> - La diferencia entre una sentencia y una expresión.
> - `if`, `loop`, `while` y `for`.
> - Por qué un punto y coma de más puede romper una función.

## Funciones

Ya has escrito una función: `main`. Aquí tienes una segunda.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Salida**

``` text
2 + 3 = 5
```

Lee la primera línea por partes:

- `fn add` dice «una función llamada `add`».
- `(a: i32, b: i32)` enumera los *parámetros*. Cada uno tiene un nombre y un tipo. Aquí Rust siempre
  te obliga a escribir los tipos.
- `-> i32` dice que la función *devuelve* un `i32`.
- El cuerpo es `a + b`. No hay `return` ni punto y coma. Es a propósito, y la siguiente sección
  explica por qué.

Una función que no devuelve nada no lleva `->`. Ya lo has visto con `main`.

## Sentencias y expresiones

Rust tiene dos tipos de líneas.

- Una **sentencia** hace algo y no devuelve ningún valor. `let x = 5;` es una sentencia.
- Una **expresión** calcula un valor. `a + b` es una expresión. También lo es `5`. También lo es una
  llamada como `add(2, 3)`.

Un bloque `{ ... }` también es una expresión. Su valor es el de su última línea, **si esa línea no
lleva punto y coma**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Salida**

``` text
y is 4
```

El bloque interior crea `x`, y su última línea, `x + 1`, no lleva punto y coma, así que el valor del
bloque es `4`. Ese valor va a `y`. El cuerpo de una función es un bloque, así que la última
expresión sin punto y coma es el valor que devuelve la función. Por eso `a + b` funcionó arriba.

### La trampa del punto y coma

Añadir un punto y coma convierte una expresión en una sentencia, y una sentencia no tiene valor.

> **Predice primero.**
>
> Esta versión de `add_one` tiene un punto y coma después de `x + 1`. ¿Compilará? ¿Qué dirá el
> compilador?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Lo que dice el compilador**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

La función prometió un `i32` y devolvió `()`, que es el nombre que da Rust a «nada». El compilador
señala el punto y coma y te dice que lo quites. Es uno de los errores más comunes de los
principiantes, y ahora lo reconoces a simple vista.

También puedes salir de una función antes de tiempo con `return`. Úsalo cuando quieras detenerte a
mitad de camino:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Salida**

``` text
negative
zero
positive
```

Ignora `&'static str` por ahora: es el tipo del texto escrito entre comillas en el código. Lo
conocerás bien en los dos capítulos siguientes.

## Tomar decisiones con if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Salida**

``` text
mild
```

Dos reglas son distintas de las de muchos lenguajes:

1.  No necesitas paréntesis alrededor de la condición.
2.  La condición debe ser un `bool`. Rust no trata un número como verdadero o falso.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Lo que dice el compilador**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Como `if` es una expresión, puede dar un valor. Cada rama debe tener el mismo tipo:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Salida**

``` text
7 is odd
```

El signo `%` da el resto de una división. Un `if` que da un valor hace el trabajo del operador
ternario `? :` de otros lenguajes. No es más que un `if` normal.

## Repetir trabajo

Rust tiene tres bucles.

**`loop`** repite para siempre, hasta que haces `break`. Puedes darle un valor a `break`, y el bucle
también es una expresión.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Salida**

``` text
result is 40
```

`count += 1` es la forma corta de `count = count + 1`.

**`while`** repite mientras una condición sea verdadera.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Salida**

``` text
3...
2...
1...
liftoff
```

**`for`** recorre los elementos de algo. Es el bucle que más usarás.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Salida**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` es un *rango*: empieza en 1 y se detiene **antes** de 4. `1..=3` incluye el último número.
`.rev()` va hacia atrás. Cuando recorres los propios elementos, como en `for name in names`, no hay
un índice que pueda salir mal.

`continue` salta el resto de esta vuelta y pasa a la siguiente. `break` sale del bucle.

## Todo junto

Este programa imprime un número, o una palabra para los números que se dividen entre 3 o entre 5.
Usa una función, un bucle y una cadena de `if`.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Salida**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

La función devuelve un `String`, un trozo de texto del que su variable es propietaria y que puede
crearse en tiempo de ejecución. (`String::from("fizz")` crea uno a partir de un literal entre
comillas.) Explicaremos en el [capítulo 4](04-ownership.md) por qué hay dos clases de texto. Por
ahora, fíjate en que todas las ramas del `if` devuelven un `String` y ninguna termina con punto y
coma.

## Comentarios

El compilador ignora todo lo que va después de `//`. Usa los comentarios para decir **por qué**, no
qué.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Salida**

``` text
90
```

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Estas líneas forman un programa que imprime `3`, `2`, `1` y luego `go!`. Colócalas en el orden
> correcto.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  En el programa fizzbuzz, cambia el bucle a `1..=30`.
> 2.  Haz que `label` devuelva también `"bang"` para los números que se dividen entre 7.
> 3.  Pon un punto y coma después de la última expresión de `label` y lee el error.
> 4.  Escribe un bucle `for` que imprima los números pares del 2 al 10. Usa `.step_by(2)`:
>     `for i in (2..=10).step_by(2)`.

## Créalo

> **Créalo.**
>
> Escribe una función `fn is_leap(year: u32) -> bool`. Un año es bisiesto si se divide entre 4,
> salvo los años que se dividen entre 100, a menos que también se dividan entre 400. Después imprime
> si cada año de 1896 a 1912 es bisiesto.
>
> Pista: puedes combinar condiciones con `&&` (y), `||` (o) y `!` (no).

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  Una función termina con `a * b;`, con punto y coma, y tiene `-> i32`. ¿Qué dice el compilador
>     y cuál es la solución?
> 2.  ¿Cuál es el valor de este bloque? `{ let a = 2; a + 1 }`
> 3.  ¿Incluye `for i in 1..5` el 5?
> 4.  ¿Por qué Rust rechaza `if 1 { ... }`?
> 5.  *Del [capítulo 2](02-values-and-variables.md):* ¿Qué hace `let x = 5;` seguido de
>     `let x = "five";`, y por qué funciona?
> 6.  *Del [capítulo 2](02-values-and-variables.md):* ¿Cómo haces una variable que puedas cambiar?
>
> [Las respuestas están al final del libro.](answers.md#answers-03-functions-and-control-flow)

> **Resumen.**
>
> - Una función enumera parámetros con tipo y, tras `->`, un tipo de retorno. La última expresión,
>   sin punto y coma, es su valor.
> - Un punto y coma convierte una expresión en una sentencia que no tiene valor.
> - Las condiciones de `if` deben ser `bool`, y el propio `if` puede dar un valor.
> - `loop`, `while` y `for` repiten trabajo. Lo habitual es usar `for` sobre un rango.
