<!-- i18n: source=a09ed981 status=draft -->

# Colecciones: Vec, String y HashMap

<div class="lede">

Los arreglos (*arrays*) tienen un tamaño fijo. Los programas reales necesitan listas que crecen,
texto que cambia y búsquedas por nombre. La biblioteca estándar te da tres colecciones
(*collections*) para eso, y cubren casi todo lo que necesita un principiante.

</div>

> **Qué aprenderás.**
>
> - Cómo usar `Vec<T>`, una lista que crece.
> - Cómo funciona realmente `String`, y por qué no puedes indexarlo con un número.
> - Cómo usar `HashMap<K, V>` para buscar cosas por clave.
> - Cómo se aplican la propiedad (*ownership*) y el préstamo a los valores que están dentro de las
>   colecciones.

## Vec: una lista que crece

Un `Vec<T>` (un «vector») contiene cualquier cantidad de valores de un mismo tipo `T`, uno detrás de
otro. Los valores viven en el montículo (*heap*), así que la lista puede crecer mientras el programa
se ejecuta.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Salida**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` crea una lista vacía y `push` añade al final. La macro `vec![...]` crea una lista con
valores iniciales. Lees un elemento con `scores[0]`, contando desde cero.

### Cuando el índice es incorrecto

> **Predice primero.**
>
> ¿Qué ocurre si pides un elemento que no existe, como `v[99]` en una lista de tres?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Lo que dice el programa**

``` text
index out of bounds: the len is 3 but the index is 99
```

El programa se detiene con un *pánico* (*panic*). Es una forma segura de fallar: termina el programa
con un mensaje, en lugar de leer memoria que no es tuya, como podría pasar en C. Cuando es normal
que falte un elemento, y no un error de programación, usa `get`, que devuelve un `Option`:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Salida**

``` text
no item at 99
Some(2)
```

### Recorrer un Vec

Usa `for`. Toma prestada la lista con `&` para leer, o con `&mut` para cambiar cada elemento. Si
escribes `for x in v` sin préstamo, el bucle **se queda con** la lista, porque `for` mueve aquello
que recorre.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Salida**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

En el segundo bucle, `x` es un `&mut i32`: una referencia al elemento. El `*` de `*x *= 10`
significa «aquello a lo que apunta `x`». Lo necesitas para cambiar el número en sí.

Aquí también te has encontrado con la regla del [capítulo 5](05-borrowing.md). No puedes hacer
`push` en `v` mientras un bucle la está leyendo. El bucle tiene una referencia `&`, así que quien
escribe debe esperar.

### Cómo crece un Vec

Un `Vec` guarda espacio de sobra, para que la mayoría de los `push` no necesiten memoria nueva. Su
*longitud* (*length*) es cuántos elementos contiene. Su *capacidad* (*capacity*) es para cuántos
tiene espacio. Cuando se llena, pide un bloque más grande, normalmente el doble, y mueve los
elementos allí. Lo medimos (Figura 13). No necesitas gestionar esto tú. Conviene saberlo porque
explica por qué el `push` del [capítulo 5](05-borrowing.md) puede invalidar una referencia.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Salida**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Figura 13. Capacidad de un Vec&lt;i32&gt; a medida que se añaden 100 valores. Los números exactos son un detalle de implementación y pueden cambiar en otras versiones de Rust." />
<figcaption aria-hidden="true"><strong>Figura 13.</strong> Capacidad de un
<code>Vec&lt;i32&gt;</code> a medida que se añaden 100 valores. Los números exactos son un detalle
de implementación y pueden cambiar en otras versiones de Rust.</figcaption>
</figure>

## String: texto que crece

Un `String` es un `Vec` de bytes que se sabe que es texto válido. Por eso se comportan de forma
parecida. Creas uno, le añades cosas y unes cadenas:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Salida**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Fíjate en `a + "-" + &b`. El `+` toma `a` por valor, así que `a` se mueve y no se puede volver a
usar. El lado derecho es texto prestado. La macro `format!` es la forma cómoda: funciona como
`println!` y devuelve un `String` nuevo, y no mueve nada.

### Por qué no puedes indexar un String

Seguramente has probado `s[0]` en otro lenguaje. Rust dice que no.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Lo que dice el compilador**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

La razón es Unicode. El texto se guarda en UTF-8, donde un carácter puede ocupar de uno a cuatro
bytes. El byte 0 podría ser la mitad de un carácter. Cuenta los bytes y los caracteres de `"héllo"`:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Salida**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` cuenta **bytes**. La `é` ocupa dos. Usa `.chars()` para recorrer los caracteres (una letra
con acento escrita en dos partes cuenta como dos) y corta con un rango (`&s[0..2]`) solo si estás
seguro de las posiciones en bytes. Un segmento que corta un carácter por la mitad entra en pánico.
Ser estricto aquí evita toda una familia de errores con el texto.

## HashMap: buscar cosas por clave

Un `HashMap<K, V>` guarda pares: una clave de tipo `K` y un valor de tipo `V`. Pides un valor por su
clave y se encuentra rápido. Es lo que otros lenguajes llaman diccionario, mapa u objeto.

No está en el preludio (*prelude*), así que tráelo con `use`:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Salida**

``` text
Some(36)
None
2
Some(37)
```

`get` devuelve un `Option`, porque la clave puede no existir. Insertar una clave que ya existe
reemplaza su valor. Como aquí las claves son `String` que tienen propietario, `insert` se las queda:
el mapa pasa a ser el propietario.

### Contar con entry

Una tarea muy habitual es «suma uno al contador de esta clave, empezando en cero si es nueva». El
método `entry` lo hace en una línea:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Salida**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Lee la línea clave por partes. `counts.entry(word)` busca la clave. `.or_insert(0)` pone un `0` si
es nueva y, en cualquier caso, devuelve una referencia mutable al valor. Después, el `*` y el `+= 1`
suman uno.

> **Ojo.**
>
> Un `HashMap` **no tiene un orden fijo**. Si lo imprimes recorriéndolo con un bucle, el orden puede
> cambiar de una ejecución a otra. Cuando el orden importe, reúne los elementos en un `Vec` y
> ordénalo primero, como hace el ejemplo.

> **¿Vienes de otro lenguaje?.**
>
> - **Python:** `Vec` es una `list` y `HashMap` es un `dict`. El `dict` de Python recuerda el orden
>   de inserción, y un `HashMap` de Rust no. El `Vec` ordenado es como `sorted(d.items())`.
> - **JavaScript:** `Vec` es un `Array` y `HashMap` es un `Map`. Las listas de Rust contienen un
>   solo tipo.
> - **Java y C#:** `Vec<T>` es `ArrayList<T>`/`List<T>` y `HashMap<K, V>` es `HashMap`/`Dictionary`.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa se queda con las puntuaciones mayores que 50 de una lista e imprime cuántas hay. Pon
> las líneas en orden.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  Añade una línea que saque el último elemento de `scores`: `let last = scores.pop();`. ¿De qué
>     tipo es `last`?
> 2.  En el ejemplo de conteo, cuenta las **letras** de una palabra en lugar de sus palabras. Usa
>     `.chars()`.
> 3.  Prueba `let c = s.chars().nth(0);` con un `String`. ¿Qué devuelve?
> 4.  Pon `v.push(4)` dentro del bucle `for x in &v` y lee el error.

## Créalo

> **Créalo.**
>
> Escribe un programa que guarde un mapa de nombres a números de teléfono, añada tres entradas y
> luego busque dos nombres, uno presente y otro ausente. Imprime `not found` para el ausente con
> `match`.
>
> Ampliación: escribe `fn longest(words: &[String]) -> Option<&String>`, que devuelva la palabra más
> larga, o `None` si la lista está vacía.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Qué devuelve `Vec::get(i)` y en qué se diferencia de `v[i]`?
> 2.  ¿Por qué `for x in v` te impide usar `v` después del bucle, y qué escribes para conservar `v`?
> 3.  ¿Por qué Rust no permite `my_string[0]`?
> 4.  ¿Qué hace `*counts.entry(word).or_insert(0) += 1;`?
> 5.  ¿Por qué deberías ordenar antes de imprimir un `HashMap`?
> 6.  *Del [capítulo 7](07-enums-and-match.md):* ¿Cuáles son las dos variantes de `Option<T>`?
> 7.  *Del [capítulo 5](05-borrowing.md):* ¿Por qué no puedes hacer `push` en un `Vec` mientras
>     tienes una referencia a uno de sus elementos?
>
> [Las respuestas están al final del libro.](answers.md#answers-08-collections)

> **Resumen.**
>
> - `Vec<T>` es una lista que crece. Usa `get` cuando es normal que falte un elemento.
> - `String` es texto que crece, guardado como UTF-8. No puedes indexarlo con un número, pero sí
>   recorrer sus `chars()`.
> - `HashMap<K, V>` busca valores por clave. `entry(...).or_insert(...)` es la forma de contar o
>   agrupar.
> - Las colecciones son propietarias de sus elementos. Tómalos prestados (`&`, `&mut`) para leerlos
>   o cambiarlos sin quedártelos.
