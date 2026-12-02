<!-- i18n: source=e6fe90b8 status=draft -->

# Referencias y préstamo (borrowing)

<div class="lede">

El capítulo anterior terminó con un problema: entregar un valor a una función significa perderlo. La
solución es dejar que la función *tome prestado* el valor en lugar de quedárselo. El préstamo tiene
una regla simple, y la mayoría de los errores de préstamo que verás vienen de romperla.

</div>

> **Qué aprenderás.**
>
> - Cómo `&` permite que el código mire un valor sin ser su propietario.
> - Cómo `&mut` permite que el código cambie un valor prestado, y por qué solo puede existir una a
>   la vez.
> - La regla: muchos lectores, o un solo escritor, nunca los dos.
> - Qué es un segmento (slice), y por qué `&str` es el tipo adecuado para los parámetros de texto.

## Préstamo: mirar, no quedarse con nada

Una **referencia** es una dirección que puedes seguir para llegar a un valor que pertenece a otro.
La creas con `&`. Crear una referencia se llama **tomar prestado**: como un libro de una biblioteca,
puedes usarlo, y tienes que devolverlo. No es tuyo.

Compara este programa con el torpe del final del [capítulo 4](04-ownership.md):

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Salida**

``` text
'Ada Lovelace' has 12 bytes
```

Dos marcas pequeñas hacen todo el trabajo. `&name` en la llamada le *presta* `name` a la función.
`s: &String` en la firma dice que el parámetro es una referencia a un `String`. Cuando `length`
termina, `s` sale del ámbito, pero no es propietaria del texto, así que no se descarta nada. Después
de la llamada, `main` sigue siendo el propietario de `name` y puede imprimirlo.

La palabra *préstamo* es exacta. El propietario sigue siendo el propietario todo el tiempo.

## Cambiar un valor prestado

> **Predice primero.**
>
> Esta función intenta añadir un signo de exclamación a la cadena prestada. ¿Compilará?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**Lo que dice el compilador**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

Una referencia `&` simple es de solo lectura, igual que una variable es fija a menos que escribas
`mut`. Para cambiar un valor prestado necesitas una **referencia mutable**, `&mut`. La variable, la
llamada y el parámetro tienen que decirlo:

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Salida**

``` text
hi!!
```

Tres lugares dicen `mut`: la variable (`let mut s`), la llamada (`&mut s`) y el parámetro
(`&mut String`). Es a propósito. Quien lee el código puede ver, solo con la llamada, que `s` puede
cambiar.

## La regla: muchos lectores, o un solo escritor

Esta es la regla que hace seguras las referencias de Rust. En cada momento puedes tener una de estas
dos cosas:

- **cualquier cantidad de referencias `&`** (lectores), **o**
- **exactamente una referencia `&mut`** (un escritor),

y nunca las dos a la vez.

Es la misma idea que un tablón de anuncios. Mucha gente puede leerlo a la vez. Mientras alguien lo
está repintando, nadie más debería leerlo ni pintarlo, porque vería un desastre. Rust comprueba esta
regla cuando se compila el programa, así que nunca cuesta nada en tiempo de ejecución.

Vamos a romperla. (La Figura 10 muestra primero la idea.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Figura 10. Lo que puedes hacer con v, línea a línea. Mientras la referencia first está viva (la segunda y la tercera línea del ejemplo), v se puede leer pero no cambiar. Después del último uso de first, v vuelve a poder usarse por completo." />
<figcaption aria-hidden="true"><strong>Figura 10.</strong> Lo que puedes hacer con v, línea a línea.
Mientras la referencia first está viva (la segunda y la tercera línea del ejemplo), v se puede leer
pero no cambiar. Después del último uso de first, v vuelve a poder usarse por completo.</figcaption>
</figure>

> **Predice primero.**
>
> `first` es una referencia al primer elemento de `v`. Luego `v` cambia, y después se imprime
> `first`. ¿Compilará? Si crees que no, ¿qué línea señala el compilador?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Lo que dice el compilador**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

¿Por qué es peligroso? `push` puede necesitar más espacio, así que puede mover todos los números a
otro lugar de la memoria y liberar el lugar antiguo. Entonces `first` apuntaría a memoria liberada.
En C o C++ esto compila y a veces se cuelga. En Rust ni siquiera se puede compilar.

El error vuelve a contar una historia con tres líneas: dónde se creó el lector (línea 3), dónde
intenta empezar el escritor (línea 4) y dónde se **usa de nuevo** el lector (línea 5). Esa última
línea es la importante. Un préstamo dura desde donde se crea hasta su **último uso**, no hasta el
final del bloque. Mueve el `println!` por encima del `push` y el programa compila:

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Salida**

``` text
1
[1, 2, 3, 4]
```

Dos escritores a la vez rompen la misma regla:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**Lo que dice el compilador**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **La imagen que debes recordar.**
>
> **Piensa que cada variable tiene permisos.** Una variable `mut` que es propietaria de su valor
> puede *leer*, *escribir* y *poseer*. Mientras esté viva una referencia `&` a ella, pierde el
> derecho a escribir y el derecho a ceder el valor (moverlo o descartarlo). Mientras esté viva una
> referencia `&mut`, lo pierde todo hasta que esa referencia termina. Cuando ha pasado el último uso
> de una referencia, los permisos vuelven.
>
> Esta manera de pensar viene de una investigación de la Universidad Brown, en la que los lectores
> de un capítulo que enseñaba la propiedad como permisos obtuvieron mejores resultados en una prueba
> sobre propiedad que los lectores del capítulo original (Crichton, Gray y Krishnamurthi, 2023).
> Nosotros la usamos igual en la figura de arriba.

> **¿Vienes de otro lenguaje?.**
>
> - **C y C++:** una referencia de Rust es como un puntero o una referencia de C++, salvo que
>   siempre es válida y el compilador comprueba la regla de arriba. Los errores que evita son la
>   invalidación de iteradores, el uso después de liberar y las carreras de datos.
> - **Python, JavaScript, Java:** allí toda variable de objeto ya es una referencia, y cualquiera
>   puede cambiar el objeto en cualquier momento. Rust te obliga a decir quién puede cambiar qué, y
>   lo comprueba.

## Una referencia no puede sobrevivir a su propietario

Hay una garantía más. Una referencia nunca puede apuntar a algo que ya se ha descartado.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**Lo que dice el compilador**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` vive solo dentro de las llaves interiores. Cuando el bloque termina, `x` se descarta. Entonces
`r` apuntaría a la nada. Rust rechaza este programa. En C compila e imprime basura, o se cuelga.

## Segmentos (slices): una ventana a los datos

Un **segmento** es una referencia a una parte de una secuencia. Guarda un puntero al inicio y una
longitud, y no es propietario de nada.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Salida**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` significa «los bytes desde el 0 hasta el 5, sin incluir el 5». El tipo de `hello` es
`&str`: *un trozo de texto prestado*. El tipo de `middle` es `&[i32]`: *un trozo prestado de un
arreglo (array) de `i32`*.

Los segmentos arreglan un error real. Esta es una función que encuentra la primera palabra
devolviendo la **posición** del primer espacio:

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Salida**

``` text
end = 5, but s is now ""
```

El programa compila, y está mal. `end` es un número sin ningún vínculo con `s`, así que sigue
valiendo `5` después de vaciar `s`. Usarlo para cortar `s` provocaría un pánico, porque `5` queda
más allá del final de una cadena vacía. El compilador no puede saber que ese `5` pertenece a `s`.
Devuelve un segmento en su lugar:

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**Lo que dice el compilador**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Ahora la misma regla de antes atrapa el error. `word` es un lector de `s`, y `clear` es un escritor,
mientras el lector todavía se va a usar. Un error que pasaba en silencio es ahora un error de
compilación, con un mensaje que te dice por qué.

(En esta función, `&s[..i]` significa «desde el principio hasta `i`». El tipo de retorno `&str`
tiene una conexión oculta con el parámetro: el resultado toma prestado de `s`. El compilador la
rellena por sí solo en casos simples como este. Hablamos más en el [Apéndice D](a4-next-steps.md).)

### Usa `&str` para los parámetros de texto

Los literales de cadena, como `"hello"`, tienen el tipo `&str`: son segmentos que apuntan al propio
programa. Su tipo completo es `&'static str`, donde `'static` significa que el texto dura tanto como
el programa. Una función que recibe `&str` acepta un literal, una parte de un `String` y un `String`
completo prestado con `&`:

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Salida**

``` text
LITERAL
RUST
RU
```

Por eso conviene preferir `&str` a `&String`, y `&[T]` a `&Vec<T>`, en los parámetros que solo lees.
Tu función se puede usar en más sitios y no cuesta nada.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa le presta un `String` a una función que añade una palabra al final, y luego lo
> imprime. Pon las líneas en orden.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  En el ejemplo de `first` y `push`, mueve `v.push(4)` por encima de `let first = &v[0];`.
>     ¿Compila? ¿Por qué?
> 2.  Crea dos referencias `&` al mismo `String` a la vez e imprime las dos. Funciona. ¿Por qué no
>     rompe la regla?
> 3.  Crea una `&` y una `&mut` al mismo valor, y luego usa las dos. Lee el error.
> 4.  Pasa un segmento de un arreglo a una función que tenga el parámetro `numbers: &[i32]`.

## Créalo

> **Créalo.**
>
> Escribe `fn longest_word(text: &str) -> &str`, que devuelva la palabra más larga de un texto. Usa
> `text.split_whitespace()` para recorrer las palabras. Luego llámala con un literal y con un
> `String`.
>
> Escribe `fn make_loud(s: &mut String)`, que convierta el texto a mayúsculas en el mismo lugar.
> (Usa `*s = s.to_uppercase();`. El `*` significa «el valor al que apunta `s`».)

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Cuál es la diferencia entre `&` y `&mut`?
> 2.  Enuncia la regla del préstamo en una frase.
> 3.  ¿Por qué `let first = &v[0]; v.push(4); println!("{first}");` es un error?
> 4.  ¿Cuál es el tipo de `"hello"`?
> 5.  ¿Por qué `fn count(text: &str)` es mejor que `fn count(text: &String)`?
> 6.  *Del [capítulo 4](04-ownership.md):* Después de `let b = a;`, con `a` un `String`, ¿por qué no
>     puedes imprimir `a`?
> 7.  *Del [capítulo 3](03-functions-and-control-flow.md):* ¿Qué devuelve una función si su última
>     línea es `x + 1;`?
>
> [Las respuestas están al final del libro.](answers.md#answers-05-borrowing)

> **Resumen.**
>
> - `&x` toma prestado sin ser propietario. `&mut x` toma prestado con permiso para cambiar.
> - Muchos lectores, o un solo escritor, nunca los dos. Un préstamo dura hasta su último uso.
> - Una referencia nunca puede sobrevivir al valor al que apunta.
> - Un segmento (`&str`, `&[T]`) es una ventana prestada a una secuencia.
> - **La imagen que debes recordar:** cada variable tiene permisos (leer, escribir, poseer), y los
>   préstamos le quitan algunos hasta que terminan.
