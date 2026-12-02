<!-- i18n: source=73d54996 status=draft -->

# Cierres e iteradores

<div class="lede">

Los bucles con contadores y los `if` funcionan, y muchos programadores de Rust prefieren un estilo
más corto: describir qué debe pasarle a una lista, paso a paso, y dejar que Rust haga el bucle. Ese
estilo usa dos ideas: unas funciones pequeñas sin nombre llamadas cierres (*closures*) y los
iteradores.

</div>

> **Qué aprenderás.**
>
> - Qué es un cierre y cómo puede usar las variables que lo rodean.
> - Qué es un iterador y cómo encajan `map`, `filter`, `sum` y `collect`.
> - Por qué el código con iteradores es perezoso.
> - La diferencia entre `iter()`, `iter_mut()` y `into_iter()`.

## Cierres

Un **cierre** (*closure*) es una función pequeña, escrita en medio de otro código y sin nombre. Sus
parámetros van entre barras verticales `| |`, y a continuación va su cuerpo.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Salida**

``` text
5
42
```

Puedes omitir los tipos, porque Rust los deduce a partir de cómo se usa el cierre. Si ocupa más de
una línea, usa llaves, igual que en una función.

Un cierre también puede **usar las variables que tiene alrededor**. Una función normal no puede.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Salida**

``` text
15
30
```

El cierre *captura* `factor` tomándolo prestado, así que se aplican las reglas de siempre: mientras
el cierre exista, `factor` no se puede cambiar. Si necesitas que el cierre tome la propiedad,
escribe la palabra `move` antes de las barras. Lo necesitarás sobre todo cuando empieces a usar
hilos, así que lo dejamos para más adelante.

Los cierres suelen pasarse a otras funciones que necesitan de ti un poco de comportamiento. Los más
conocidos son los métodos de los iteradores de la sección siguiente.

## Iteradores

Un **iterador** es algo que te da elementos de uno en uno. Ya usas uno en `for x in &v`. El bucle
`for` le pide al iterador el siguiente elemento hasta que no quedan más.

Los iteradores tienen muchos métodos útiles. Este es el patrón más común de Rust, una *tubería*
(*pipeline*): empiezas con unos elementos, los cambias paso a paso y recoges el resultado (Figura
15).

<figure>
<img src="figures/iterator.svg"
alt="Figura 15. Una tubería de iteradores. Cada paso hace una cosa pequeña. No se ejecuta nada hasta que collect pide los resultados." />
<figcaption aria-hidden="true"><strong>Figura 15.</strong> Una tubería de iteradores. Cada paso hace
una cosa pequeña. No se ejecuta nada hasta que collect pide los resultados.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Salida**

``` text
[20, 40, 60]
```

Léelo de arriba abajo como una frase: *toma los números, quédate con los pares, multiplica cada uno
por diez, recógelos en una lista.*

- `.iter()` empieza un iterador que **toma prestado** cada elemento (así que cada `n` es un `&i32`).
- `.filter(|n| ...)` conserva los elementos para los que el cierre devuelve `true`. Aquí `n` es un
  `&&i32`. El `*n` quita un `&`, y Rust todavía puede usar un `&i32` con `%`. Para obtener el número
  simple, escribe `**n`, como hace el ejemplo siguiente.
- `.map(|n| n * 10)` convierte cada elemento en otra cosa.
- `.collect()` reúne los resultados en una colección nueva. La anotación de tipo `Vec<i32>` le dice
  de qué clase.

Otros métodos que usarás todo el tiempo:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Salida**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` lo suma todo. `count` cuenta. `find` da la primera coincidencia, como un `Option` porque puede
que no haya ninguna. `any` y `all` responden preguntas de sí o no. `enumerate` empareja cada
elemento con su posición, y `zip` recorre dos listas lado a lado. `take(2)` se detiene después de
dos elementos.

### Los iteradores son perezosos

Métodos como `map` y `filter` no hacen ningún trabajo cuando los llamas. Construyen un *plan*. El
trabajo solo ocurre cuando algo pide resultados, como `collect`, `sum` o un bucle `for`.

> **Predice primero.**
>
> Este programa crea un iterador con un `println!` dentro, luego imprime «before collect» y después
> recoge los resultados. ¿En qué orden aparecen las líneas?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Salida**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

No se visitó nada hasta `collect`. La pereza es buena: una tubería recorre los datos una sola vez y
no crea listas temporales entre los pasos, así que en una compilación de lanzamiento (*release*)
suele ir casi tan rápido como el bucle que habrías escrito a mano.

## Tres formas de empezar un iterador

La forma en que un iterador trata los elementos importa para la propiedad. Hay tres comienzos
habituales:

| Método                               | Qué te da                                      | La lista después  |
|--------------------------------------|------------------------------------------------|-------------------|
| `.iter()`                            | `&T`: un préstamo de cada elemento             | Sigue siendo tuya |
| `.iter_mut()`                        | `&mut T`: un préstamo mutable de cada elemento | Sigue siendo tuya |
| `.into_iter()` sobre un `Vec` propio | `T`: cada elemento en sí                       | **Consumida**     |

(`.into_iter()` sobre una lista *prestada*, como en `for x in &v`, da `&T` y deja la lista en paz.)
Usa `.iter()` salvo que tengas una razón para no hacerlo. `into_iter()` sirve cuando quieres sacar
los elementos, por ejemplo para mover `String`s a una lista nueva. Después, la lista vieja
desaparece, y es el mismo movimiento que aprendiste en el [capítulo 4](04-ownership.md):

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Lo que dice el compilador**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

El compilador hasta señala al culpable con la nota *moved due to this method call* («movido por esta
llamada a un método»). La solución es usar `.iter()` y `.map(|n| n.to_uppercase())`, que solo toma
prestado cada nombre.

## Ordenar con un cierre

Ordenar es un buen sitio para usar un cierre:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Salida**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` ordena por un valor que calcula el cierre. Las claves iguales conservan su orden
anterior (por eso `kiwi` sigue antes que `pear`). `sort_by` te da dos elementos para comparar, y
`b.cmp(a)` invierte el orden.

> **¿Vienes de otro lenguaje?.**
>
> - **Python:** `filter(...).map(...)` se parece a una tubería de generadores o a una lista por
>   comprensión: `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` es `array.filter().map()`. La diferencia: en
>   Rust es perezoso y no crea arrays temporales.
> - **Java:** es la API `Stream`. **C#:** es LINQ. **C++:** son los rangos (*ranges*).

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa eleva al cuadrado cada número e imprime el total. Pon las líneas en orden.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  Cambia el filtro de la primera tubería para quedarte con los números mayores que 3.
> 2.  Convierte una lista de palabras en una lista con sus longitudes, con `.map(|w| w.len())`.
> 3.  Usa `.iter().max()` y `.iter().min()` sobre una lista. ¿Qué tipo devuelven? ¿Por qué?
> 4.  Reescribe un bucle `for` de un capítulo anterior como una tubería de iteradores.

## Créalo

> **Créalo.**
>
> Dado `let text = "the quick brown fox jumps over the lazy dog";`, escribe un programa que imprima:
>
> 1.  cuántas palabras tienen más de 3 letras,
> 2.  la palabra más larga, usando `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  un `Vec<String>` con las palabras en mayúsculas.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Qué significa `|a, b| a + b`?
> 2.  ¿Por qué un cierre puede usar una variable definida fuera de él, y una función no?
> 3.  ¿Qué significa *perezoso* para los iteradores? ¿Cuándo ocurre el trabajo?
> 4.  ¿Cuál es la diferencia entre `.iter()` y `.into_iter()` para un `Vec<String>`?
> 5.  ¿Qué necesita saber `.collect()` y cómo se lo dices?
> 6.  *Del [capítulo 9](09-errors.md):* ¿Qué hace `?` sobre un `Err`?
> 7.  *Del [capítulo 8](08-collections.md):* ¿Qué devuelve `get`?
>
> [Las respuestas están al final del libro.](answers.md#answers-11-closures-and-iterators)

> **Resumen.**
>
> - Un cierre es una función pequeña sin nombre: `|x| x * 2`. Puede usar las variables que lo
>   rodean.
> - Una tubería de iteradores empieza con `.iter()`, cambia los elementos con `map` y `filter`, y
>   termina con `collect`, `sum` o algo parecido.
> - Los iteradores son perezosos: una sola pasada, sin listas temporales, y en una compilación de
>   lanzamiento (*release*) suelen ir tan rápido como un bucle escrito a mano.
> - `.iter()` toma prestado, `.iter_mut()` toma prestado de forma mutable, `.into_iter()` se lleva
>   los elementos y consume la lista.
