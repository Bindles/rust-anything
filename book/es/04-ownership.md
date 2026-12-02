<!-- i18n: source=5b41a157 status=draft -->

# Propiedad (ownership)

<div class="lede">

Esta es la idea que hace que Rust sea distinto de todos los lenguajes que puedas conocer. Cuesta un
poco verla. Lee este capítulo despacio, ejecuta cada ejemplo y cuenta con leerlo dos veces. Es
normal, y no significa que lo estés haciendo mal.

</div>

> **Qué aprenderás.**
>
> - Dónde viven los valores en la memoria: la pila (stack) y el montículo (heap).
> - Las tres reglas de la propiedad.
> - Qué es un *movimiento* (*move*) y por qué el compilador no te deja usar un valor movido.
> - La diferencia entre mover, copiar y clonar.
> - Qué pasa cuando pasas un valor a una función.

## El problema que resuelve la propiedad

Todo programa necesita memoria para sus datos. Parte de esa memoria se pide mientras el programa se
ejecuta, por ejemplo cuando lees un archivo o construyes una lista a partir de lo que escribe el
usuario. Alguien tiene que devolver esa memoria cuando ya no hace falta. Hay tres maneras habituales
de hacerlo.

- **Un recolector de basura** (Java, Go, JavaScript y, de forma parecida, Python). Una parte del
  entorno de ejecución del lenguaje busca los datos que ya no se usan y los libera. Para ti es
  cómodo, y se paga con tiempo y memoria mientras el programa se ejecuta.
- **A mano** (C, C++). Liberas la memoria por tu cuenta. Es rápido, y es fácil equivocarse: si
  liberas demasiado pronto, usas datos muertos; si liberas dos veces, corrompes la memoria; si te
  olvidas, hay una fuga de memoria.
- **Propiedad** (Rust). Un conjunto pequeño de reglas, que comprueba el compilador, decide cuándo se
  libera cada trozo de memoria. No hay recolector ni un `free` manual. Si tu código rompe una regla,
  no compila.

El precio del camino de Rust es que tienes que aprender las reglas. El resto de este capítulo son
esas reglas.

## Dos lugares para los datos: la pila y el montículo

La máquina guarda tus datos en dos lugares. De cada uno solo necesitas una imagen aproximada.

La **pila** es rápida y ordenada. Piensa en un montón de platos. Solo puedes añadir un plato encima
y quitar el de arriba. Toda variable con un tamaño conocido de antemano, como un `i32`, vive aquí.
Cuando termina una función, se retiran sus platos.

El **montículo** es un espacio grande y abierto. Cuando necesitas sitio para algo cuyo tamaño no se
conoce de antemano, como un texto escrito por un usuario, pides un trozo del montículo y recibes su
dirección. Esa dirección es pequeña y de tamaño fijo, así que puede estar en la pila. Los datos a
los que apunta se quedan en el montículo hasta que alguien los libera.

Un `String` usa los dos (Figura 6). En la pila guarda tres campos pequeños: un puntero a los
caracteres, cuántos tiene ahora (la *longitud*) y cuánto espacio ha reservado (la *capacidad*). Los
caracteres en sí están en el montículo.

<figure>
<img src="figures/stack-heap.svg"
alt="Figura 6. Un String vive en dos lugares. La parte pequeña, de tamaño fijo, está en la pila y apunta al texto que está en el montículo." />
<figcaption aria-hidden="true"><strong>Figura 6.</strong> Un String vive en dos lugares. La parte
pequeña, de tamaño fijo, está en la pila y apunta al texto que está en el montículo.</figcaption>
</figure>

Esta es la imagen que debes tener en la cabeza durante el resto del capítulo. La propiedad trata
sobre todo de la parte del montículo: *¿quién es responsable de liberarla?*

## Las tres reglas

> **La imagen que debes recordar.**
>
> 1.  Cada valor tiene un **propietario**: por ahora, una variable.
> 2.  Solo puede haber **un propietario a la vez**.
> 3.  Cuando el propietario **sale del ámbito**, el valor se **descarta**: se libera su memoria.

El *ámbito* es la parte del código en la que existe una variable. Empieza en el `let` y termina en
la llave de cierre `}` del bloque en el que está.

Puedes ver cómo funcionan estas reglas. Este programa define un tipo pequeño que imprime un mensaje
cuando se descarta. Todavía no te fijes en cómo está escrito el tipo. Limítate a leer la salida.

> **Predice primero.**
>
> Se crean tres valores: `a`, `b` y `c`. ¿En qué orden crees que aparecen las líneas «drop»?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Salida**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` se descarta en cuanto termina su bloque. Al final de `main`, los valores se descartan en el
orden **inverso** al de su creación: primero `c`, luego `a`. No escribiste ninguna línea para
liberar nada. Rust insertó la llamada por ti, en la llave de cierre.

## Mover un valor

Ahora viene la parte que sorprende a la gente. Aquí hay un programa con números:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Salida**

``` text
x = 5, y = 5
```

Las dos variables se pueden usar. Ahora, la misma forma, con un `String`.

> **Predice primero.**
>
> ¿Compilará? Solo hay dos respuestas posibles, y ya conoces las tres reglas.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Lo que dice el compilador**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

No compila. Lee el error como una historia (Figura 7): `s1` nació en la línea 2, se *movió* en la
línea 3 y se usó en la línea 5, cuando ya no estaba.

<figure>
<img src="figures/error-anatomy.svg"
alt="Figura 7. Las partes de un error del compilador, con el error de arriba como ejemplo. Las líneas largas están abreviadas. Lee los números en orden: qué pasó, dónde, cómo empezó, dónde se movió, qué línea rompió la regla y una corrección sugerida." />
<figcaption aria-hidden="true"><strong>Figura 7.</strong> Las partes de un error del compilador, con
el error de arriba como ejemplo. Las líneas largas están abreviadas. Lee los números en orden: qué
pasó, dónde, cómo empezó, dónde se movió, qué línea rompió la regla y una corrección
sugerida.</figcaption>
</figure>

¿Por qué ha desaparecido `s1`? Mira lo que hace `let s2 = s1;` en la memoria (Figura 8). Rust copia
los tres campos pequeños de la pila: puntero, longitud y capacidad. **No** copia el texto del
montículo, porque eso podría ser lento si el texto es grande. Ahora `s1` y `s2` apuntan a los mismos
datos del montículo. Si se permitiera que las dos siguieran vivas, las dos intentarían liberarlos al
final, y la memoria se liberaría dos veces, que es un error grave.

Las reglas 1 y 2 lo evitan. Solo puede haber un propietario, así que después de la línea
`let s2 = s1;` el propietario es `s2`, y `s1` deja de ser válida. Decimos que el valor se **movió**
de `s1` a `s2`.

<figure>
<img src="figures/move.svg"
alt="Figura 8. Lo que hace let s2 = s1. Solo se copia la parte pequeña de la pila. La variable antigua aparece tachada, así que solo un propietario liberará el texto del montículo." />
<figcaption aria-hidden="true"><strong>Figura 8.</strong> Lo que hace let s2 = s1. Solo se copia la
parte pequeña de la pila. La variable antigua aparece tachada, así que solo un propietario liberará
el texto del montículo.</figcaption>
</figure>

Un movimiento cambia quién es responsable de la limpieza. El texto del montículo no se copia y no se
libera nada. Solo se copia la parte pequeña de la pila (Figura 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Figura 9. Quién es propietario del texto, línea a línea. La propiedad pasa de s1 a s2 en la segunda línea del ejemplo, y la llave de cierre de s2 libera la memoria." />
<figcaption aria-hidden="true"><strong>Figura 9.</strong> Quién es propietario del texto, línea a
línea. La propiedad pasa de s1 a s2 en la segunda línea del ejemplo, y la llave de cierre de s2
libera la memoria.</figcaption>
</figure>

> **¿Vienes de otro lenguaje?.**
>
> - **Python y JavaScript:** `s2 = s1` crea dos nombres para el mismo objeto, y los dos nombres
>   siguen siendo válidos. Rust no permite eso con datos que tienen propietario, porque no sabría
>   quién libera la memoria.
> - **C++:** en C++, `s2 = s1` hace una copia. El `let s2 = s1;` de Rust se comporta como
>   `s2 = std::move(s1)`, salvo que no se ejecuta ningún constructor de movimiento y el compilador
>   **prohíbe** usar `s1` después.
> - **Java y Go:** nunca piensas en esto, porque lo gestiona un recolector de basura. Rust pide
>   pensar un poco de antemano y, a cambio, no hay recolector en tiempo de ejecución.

## Copy: cuando un movimiento no es un movimiento

¿Por qué funcionó el ejemplo con `i32`? Porque un entero está por completo en la pila. No tiene
datos en el montículo, así que no hay nada que liberar ni nada que pueda confundirse. Un tipo así se
marca como `Copy`: al asignarlo se hace una copia verdadera e independiente, y las dos variables
siguen siendo válidas.

Entre los tipos que ya has visto, son `Copy` todos los enteros, los flotantes, `bool`, `char`, las
referencias `&`, y las tuplas y los arreglos (arrays) formados solo por tipos `Copy`. Un `String` no
lo es, porque tiene datos en el montículo.

## Clone: una copia que pides tú

Si de verdad quieres dos `String` separados, dilo con `.clone()`. Eso copia también los datos del
montículo.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Salida**

``` text
s1 = hello, s2 = hello
```

Ahora hay dos propietarios de dos trozos separados de datos del montículo. La palabra `.clone()` en
el código es una pequeña señal: *esto puede ser caro.* Rust nunca copia datos del montículo a tus
espaldas, y la palabra `.clone()` es tu señal de que ocurre.

> **Ojo.**
>
> No arregles todos los errores de propiedad añadiendo `.clone()`. Funciona, pero esconde la
> pregunta de fondo: *¿esta parte del código debe ser propietaria de los datos, o solo mirarlos?* El
> próximo capítulo te da una respuesta mejor.

## Propiedad y funciones

Pasar un valor a una función funciona igual que `let`. Mueve.

> **Predice primero.**
>
> `takes` recibe un `String`. Después de la llamada, `main` imprime `name`. ¿Funcionará?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Lo que dice el compilador**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` le entregó el `String` a la función. El parámetro `s` de la función pasó a ser el
propietario, y cuando `takes` terminó, `s` salió del ámbito y el texto se descartó. En la línea 8 ya
no queda nada que imprimir.

Fíjate en la `note` del compilador: *consider changing this parameter type to borrow instead*
(«considera cambiar el tipo de este parámetro para tomar prestado en su lugar»). Esa es la idea del
próximo capítulo.

Una salida es devolver el valor desde la función:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Salida**

``` text
Ada!
```

Funciona: `name` entra por movimiento y un nuevo propietario sale por movimiento. También resulta
torpe. Si quieres preguntar «¿cuánto mide este texto?», no quieres entregarlo y que te lo devuelvan.
Para eso, Rust tiene las *referencias*.

## Pon las líneas en orden

> **Pon las líneas en orden.**
>
> Este programa crea un `String`, hace una copia independiente, añade `!` a la copia e imprime las
> dos. Pon las líneas en orden.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Pruébalo

> **Pruébalo.**
>
> 1.  Quita `.clone()` del ejemplo de clonar y lee el error.
> 2.  Haz que `x` e `y` del ejemplo de los números sean `String` y mira qué línea protesta.
> 3.  En el ejemplo de `Noisy`, añade un cuarto valor `_d` dentro de un nuevo bloque interior y
>     predice la salida antes de ejecutarlo.
> 4.  Cambia `takes(name)` por `takes(name.clone())`. Compila. ¿Es esa la solución correcta, o hay
>     una mejor? (Guarda tu respuesta; el [capítulo 5](05-borrowing.md) vuelve sobre ella.)

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  Enuncia las tres reglas de la propiedad.
> 2.  Después de `let b = a;`, ¿cuándo puedes seguir usando `a` y cuándo no?
> 3.  ¿Qué hace `.clone()` que no haga un movimiento?
> 4.  ¿Cuándo se descarta un valor?
> 5.  ¿Qué le pasa a `name` cuando llamas a `takes(name)` si `takes` tiene un parámetro `String`?
> 6.  *Del [capítulo 3](03-functions-and-control-flow.md):* ¿Cuál es el valor de un bloque cuya
>     última línea termina con punto y coma?
>
> [Las respuestas están al final del libro.](answers.md#answers-04-ownership)

> **Resumen.**
>
> - Cada valor tiene un propietario. Cuando el propietario sale del ámbito, el valor se descarta.
> - Asignar o pasar un valor con propietario lo **mueve**. La variable antigua ya no se puede usar.
> - Los tipos simples que viven solo en la pila, como los números, son `Copy`, así que se copian.
> - `.clone()` hace una copia real cuando se la pides.
> - **La imagen que debes recordar:** un `String` es algo pequeño en la pila que apunta a un texto
>   en el montículo, y exactamente una variable es su propietaria.
