<!-- i18n: source=8bdb175a status=draft -->

# Adónde ir después

<div class="lede">

Ya tienes el núcleo de Rust. Esta página enumera lo que dejamos fuera a propósito, en el orden en
que la mayoría de la gente lo encuentra, y dónde aprender cada parte.

</div>

## Lo que este libro dejó fuera

| Tema                                       | Qué es                                                                                               | Cuándo lo necesitarás                                                      |
|--------------------------------------------|------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------|
| **Tiempos de vida (lifetimes), a fondo**   | Estructuras que guardan referencias, y más de un `'a`.                                               | Cuando una estructura necesita tomar prestado en lugar de ser propietaria. |
| **Punteros inteligentes (smart pointers)** | `Box<T>`, `Rc<T>`, `RefCell<T>`: formas adicionales de ser propietario de valores y de compartirlos. | Para árboles, grafos y estado compartido.                                  |
| **Objetos de rasgo (trait objects)**       | `Box<dyn Trait>`: elegir el tipo en tiempo de ejecución.                                             | Una lista de tipos distintos que comparten un rasgo.                       |
| **Hilos (threads)**                        | `std::thread`, canales, `Arc`, `Mutex`.                                                              | Hacer varias cosas a la vez en una misma máquina.                          |
| **Async**                                  | `async` / `await` y un entorno de ejecución (runtime) como Tokio.                                    | Servidores de red y muchas tareas en espera.                               |
| **Macros que escribes tú**                 | `macro_rules!` y macros procedurales.                                                                | Eliminar código repetido que las funciones no pueden.                      |
| **`unsafe`**                               | Código en el que *tú* prometes lo que el compilador no puede comprobar.                              | Hablar con bibliotecas de C, y trabajo de bajo nivel poco frecuente.       |
| **Bibliotecas de errores**                 | `thiserror`, `anyhow`.                                                                               | Programas más grandes con muchos tipos de error.                           |
| **Crates útiles**                          | `serde` (leer y escribir datos), `clap` (opciones de línea de comandos), `reqwest` (HTTP), `rand`.   | La mayoría de los proyectos reales.                                        |

Ninguno de estos temas necesita más de lo que ya sabes para *empezar*. Son los siguientes temas
habituales, y puedes abordarlos en el orden que te pidan tus proyectos.

## Migrar una aplicación existente a Rust

Si ya tienes una aplicación en TypeScript, JavaScript, Python, C, Go, Ruby o Java y quieres migrarla
a Rust, para eso existe [Rust Anything](https://rustanything.ai). Planifica qué partes migrar
primero, registra lo que hace el original y comprueba que cada parte en Rust da las mismas
respuestas antes de que pases a usarla. Este libro enseña el lenguaje. Rust Anything te ayuda a
aplicarlo a una base de código real. El artículo que mencionamos en *Lee esto primero* describe la
misma idea a una escala mucho mayor: mantener lo viejo y lo nuevo uno al lado del otro, y demostrar
que coinciden.

## Libros y cursos

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, el libro oficial, al que a
  menudo se llama «el libro». Leímos el texto oficial mientras escribíamos este, y trata a fondo los
  tiempos de vida, los punteros inteligentes y los hilos.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. El mismo libro con
  cuestionarios interactivos y diagramas adicionales de la propiedad (ownership). La investigación
  que hay detrás se describe en el [Apéndice E](a5-about.md). (No pudimos abrir este sitio mientras
  escribíamos, así que lo enlazamos sin haberlo leído.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Ejemplos cortos y ejecutables
  de cada característica.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Programas pequeños y rotos que tú
  arreglas, lo cual es una práctica excelente para leer errores del compilador.
- **[La documentación de la biblioteca estándar](https://doc.rust-lang.org/std/)**. Aprende a leerla
  pronto. Cada tipo y cada método está ahí, con ejemplos.
- **[docs.rs](https://docs.rs)**. La documentación de todos los crates de crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Todo sobre `Cargo.toml` y los comandos.
- **[The Rust Playground](https://play.rust-lang.org)**. Ejecuta un fragmento en el navegador, sin
  instalar nada.

## Ideas de proyectos

Construye algo pequeño cada semana. Un proyecto es el mejor maestro, y cada uno de estos usa solo lo
que ya sabes:

1.  **Una lista de tareas** que guarda las tareas en un archivo. (Estructuras, `Vec`, archivos,
    `Result`.)
2.  **Un conversor de unidades** con varias unidades. (Enumeraciones, `match`, funciones.)
3.  **Un juego de adivinanzas** que elige un número. (Un crate para números aleatorios, bucles,
    entrada.)
4.  **Un resumidor de registros** que cuenta las líneas de error por tipo. (`HashMap`, iteradores,
    archivos.)
5.  **Un banco diminuto** con cuentas y transferencias. (Estructuras, `Result`, pruebas.)

## Formas de seguir aprendiendo

- **Lee el Rust de otras personas.** Elige un crate pequeño en [docs.rs](https://docs.rs), haz clic
  en *source* y lee.
- **Ejecuta siempre `cargo clippy`.** Sus sugerencias te enseñan los modismos del lenguaje.
- **Vuelve a los [capítulos 4](04-ownership.md) y [5](05-borrowing.md) dentro de un mes.** Te
  sorprenderá lo mucho más claros que están.
- **Escribe primero las pruebas** de los errores que encuentres.
- **Pide ayuda con un ejemplo pequeño.** Recorta tu problema hasta que lo único que quede sea el
  error del compilador ([Apéndice A](a1-reading-errors.md)), y publícalo con el mensaje completo.

No necesitas saberlo todo para escribir Rust útil. Necesitas ser capaz de leer el error, y ahora
puedes.
