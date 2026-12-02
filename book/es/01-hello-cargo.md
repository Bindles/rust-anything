<!-- i18n: source=d3597609 status=draft -->

# Hola, Cargo

<div class="lede">

En este capítulo instalarás Rust, ejecutarás tu primer programa y conocerás la herramienta que
usarás cada día. También romperás el programa a propósito, para que el primer mensaje de error que
veas sea amable.

</div>

> **Qué aprenderás.**
>
> - Cómo instalar Rust y comprobar que funciona.
> - Qué hacen `fn main` y `println!`.
> - Cómo encajan `cargo new`, `cargo run` y `cargo check`.
> - Cómo leer las primeras líneas de un error del compilador.

## Instala Rust

Rust se instala con una pequeña herramienta llamada `rustup`. Instala el compilador (`rustc`) y la
herramienta de compilación (`cargo`), y además los mantiene actualizados.

En macOS, Linux o Windows con WSL, ejecuta esto en una terminal:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

En Windows sin WSL, descarga y ejecuta `rustup-init.exe` desde
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). Puede pedirte que instales
antes las herramientas de compilación de C++ de Visual Studio. Sigue sus instrucciones.

Cierra la terminal y abre una nueva. Después comprueba las dos herramientas:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Salida**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Si ves las dos líneas de versión, todo está listo. Si ves «command not found» («comando no
encontrado»), es que la terminal nueva todavía no ha visto la instalación. Ciérrala y abre otra.

También necesitas un editor de texto. [Visual Studio Code](https://code.visualstudio.com/) con la
extensión *rust-analyzer* es una opción buena y gratuita. Subraya los errores mientras escribes.
Para este libro sirve cualquier editor.

## Tu primer programa

> **Predice primero.**
>
> Lee este programa. Todavía no lo ejecutes. ¿Qué esperas que imprima? ¿Cuántas líneas de salida
> habrá?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Guárdalo en un archivo llamado `main.rs`. Luego compílalo y ejecútalo:

**Terminal**

``` bash
rustc main.rs
./main
```

En Windows, ejecuta `main.exe` en lugar de `./main`.

**Salida**

``` text
Hello, Rust!
This is my first program.
```

Dos líneas, una por cada `println!`. Si lo adivinaste, ya estás leyendo Rust correctamente. Esto es
lo que hace cada parte.

**`fn main() { ... }`** define una *función* llamada `main`. Una función es un bloque de código con
nombre. Todo programa de Rust empieza a ejecutarse en `main`. Las llaves `{ }` marcan dónde empieza
y dónde termina el cuerpo de la función.

**`println!("...")`** imprime texto y luego pasa a una línea nueva. El `!` es importante. Significa
que `println!` es una *macro*, no una función normal. Por ahora, piensa en una macro como una
función a la que se le permite hacer cosas especiales. Esta acepta un texto con huecos `{}`, que
usarás pronto.

**`;`** termina una sentencia. Casi todas las líneas dentro de una función acaban con punto y coma.

**La sangría** son cuatro espacios. Rust no la necesita, pero todo el mundo la usa, y la herramienta
`rustfmt` la pone por ti.

## Cargo hace el resto

Ejecutar `rustc` a mano sirve para un solo archivo. Los programas reales tienen muchos archivos y
usan bibliotecas de otras personas. Para eso se usa `cargo`. Es la herramienta de compilación, el
gestor de paquetes y el ejecutor de pruebas de Rust, todo en un solo programa (Figura 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Figura 4. Del archivo fuente al programa en marcha. rustc comprueba tu código antes de producir nada. Si las comprobaciones pasan, obtienes un programa. Si fallan, obtienes mensajes y ningún programa." />
<figcaption aria-hidden="true"><strong>Figura 4.</strong> Del archivo fuente al programa en marcha.
rustc comprueba tu código antes de producir nada. Si las comprobaciones pasan, obtienes un programa.
Si fallan, obtienes mensajes y ningún programa.</figcaption>
</figure>

Crea un proyecto nuevo:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Salida**

``` text
    Creating binary (application) `hello` package
```

Cargo creó una carpeta con esta forma:

``` text
hello/
├── Cargo.toml     el nombre, la versión y las bibliotecas del proyecto
└── src/
    └── main.rs    tu código; ya imprime "Hello, world!"
```

Ahora ejecútalo:

**Terminal**

``` bash
cargo run
```

**Salida**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo compiló el código, dejó el programa en una carpeta llamada `target` y lo ejecutó. La ruta que
sale después de `Compiling` será la de tu propia carpeta. Usarás tres comandos todo el tiempo:

| Comando                 | Qué hace                                                                                       | Cuándo usarlo                                           |
|-------------------------|------------------------------------------------------------------------------------------------|---------------------------------------------------------|
| `cargo run`             | Compila y luego ejecuta.                                                                       | Para ver funcionar tu programa.                         |
| `cargo check`           | Comprueba el código, pero no genera un programa.                                               | Mientras escribes. Es mucho más rápido.                 |
| `cargo build --release` | Genera en `target/release` un programa que tarda más en compilarse pero se ejecuta más rápido. | Cuando quieras compartir un programa o medir su tiempo. |

> **Consejo.**
>
> Acostúmbrate a ejecutar `cargo check` cada pocas líneas. El compilador te responde en un instante,
> mientras el cambio sigue fresco en tu mente.

> **¿Vienes de otro lenguaje?.**
>
> - **Python y JavaScript:** Rust se compila *por adelantado*. Primero compilas y luego ejecutas el
>   resultado. No hay un bucle de lectura y evaluación, pero `cargo check` te da una respuesta
>   rápida parecida.
> - **Java y C#:** No hay máquina virtual. Tu programa es código máquina nativo.
> - **C y C++:** `cargo` sustituye de una vez a `make`, `cmake` y a un gestor de paquetes. Rust no
>   tiene archivos de cabecera.

## Tu primer error

El compilador de Rust es estricto. Al principio eso resulta molesto. Después de una semana se siente
como tener a un amigo cuidadoso leyendo por encima de tu hombro. Vamos a conocerlo.

> **Predice primero.**
>
> Aquí tienes un programa con un error. ¿Dónde crees que está? ¿Qué crees que dirá el compilador?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Ejecuta `cargo run` o `cargo check`. Obtienes esto:

**Lo que dice el compilador**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Lee un error de arriba abajo. Todo error de Rust tiene las mismas cuatro partes:

1.  **Un titular.** `error: expected ';', found 'println'`. Dice qué salió mal.
2.  **Un lugar.** `--> src/main.rs:2:20` significa archivo `src/main.rs`, línea 2, columna 20.
3.  **El código, con marcas debajo.** El `^` señala el punto exacto. Aquí está justo después de
    `println!("one")`, donde debería ir un punto y coma.
4.  **Una sugerencia.** `help: add ';' here`. El compilador a menudo te dice cómo arreglarlo.

Arréglalo añadiendo el punto y coma. Listo. La habilidad no consiste en evitar los errores. Consiste
en leer la primera línea, encontrar el lugar y mirar lo que dicen las marcas. La practicaremos en
cada capítulo.

## Pruébalo

> **Pruébalo.**
>
> 1.  Cambia el texto del primer `println!` y ejecuta de nuevo.
> 2.  Añade una tercera línea que imprima tu nombre.
> 3.  Borra a propósito una comilla de cierre `"` y ejecuta `cargo check`. Lee el error. ¿Es tan
>     claro como el del punto y coma?
> 4.  Borra el `!` después de un `println`. ¿Qué sugiere el compilador?

## Créalo

> **Créalo.**
>
> Escribe un programa que imprima una ficha de tres líneas:
>
> ``` text
> Nombre: <tu nombre>
> Aprendiendo: Rust
> Porque: <una razón>
> ```
>
> Empieza con `cargo new card`. Solo necesitas `println!`. Si no compila, lee la primera línea del
> error y fíjate en el número de línea.

## Ponte a prueba

> **Ponte a prueba.**
>
> 1.  ¿Cuál es la diferencia entre `rustc` y `cargo`?
> 2.  ¿Qué comando comprueba tu código rápidamente sin generar un programa?
> 3.  ¿Qué te indica el `!` de `println!`?
> 4.  Un error del compilador termina con `--> src/main.rs:7:5`. ¿Qué significan `7` y `5`?
> 5.  ¿Por qué Rust se niega a compilar un programa que tiene un error, aunque sea pequeño?
>
> [Las respuestas están al final del libro.](answers.md#answers-01-hello-cargo)

> **Resumen.**
>
> - `rustup` instala Rust. `cargo new` crea un proyecto. `cargo run` lo ejecuta.
> - Todo programa empieza en `fn main`. `println!` imprime una línea.
> - `cargo check` es la forma rápida de preguntarle al compilador qué opina.
> - Un error del compilador tiene un titular, un lugar, código marcado y, a menudo, una solución.
>   Léelo de arriba abajo.
