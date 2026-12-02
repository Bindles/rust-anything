<!-- i18n: source=3a447e01 status=draft -->

# Sobre este libro

<div class="lede">

Cómo se hizo Rust para todos, en qué se basa, con cuánta seguridad lo afirmamos y qué no pudimos
comprobar. Creemos que un libro que enseña también debe mostrar cómo trabajó.

</div>

## En qué se basa

- **La documentación oficial de Rust.** *The Rust Programming Language* (la copia que viene con Rust
  1.97) se usó para planificar el orden y la cobertura. Recorrimos su tabla de contenidos y los
  encabezados de cada capítulo del 1 al 10, y leímos de cerca los capítulos sobre la propiedad
  (ownership) y el préstamo (borrowing), porque ahí es donde más se atascan los principiantes. No
  leímos todas las páginas. Los ejemplos de este libro son nuestros, y cada uno se ejecutó.
- **El artículo de Anthropic [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (noviembre de 2026). Lo usamos
  de dos maneras. Los resultados de *Lee esto primero* salen de él, y las cifras (cerca de un 70 %
  menos de CPU por solicitud, más de un 80 % menos de memoria por solicitud, cerca de un 20 % menos
  en la mediana del tiempo hasta el primer token) se comprobaron dos veces con la página. También
  aprendimos de cómo está escrito: encabezados claros, una figura por idea, figuras numeradas que se
  mencionan en el texto, pies de figura que dicen la conclusión, notas honestas sobre lo que una
  figura no muestra, y un tono tranquilo con números reales.
- **Investigación sobre cómo aprenden los principiantes.** Se describe más abajo.

Rust para todos es un libro de [Rust Anything](https://rustanything.ai), la herramienta que migra
una aplicación a Rust pieza por pieza y comprueba que sigue comportándose igual. No está afiliado a
Anthropic, a la Rust Foundation, al proyecto Rust ni a Brown University.

## El método de enseñanza y la evidencia

Elegimos un método antes de escribir, a partir de la investigación de abajo. Donde la evidencia es
escasa, lo decimos.

| Principio                                                                                    | Lo que hicimos                                                                                                                               | Fuente principal                                                                                                                         | Solidez                                                                                                                                                                                                                                                                                                           |
|----------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Practicar con pruebas y espaciar el estudio funcionan mejor que releer.                      | *Ponte a prueba* en cada capítulo, con preguntas de capítulos anteriores mezcladas. Las respuestas están al final, no debajo de la pregunta. | Dunlosky, Rawson, Marsh, Nathan y Willingham (2013), *Psychological Science in the Public Interest*                                      | Esa revisión calificó la práctica con pruebas y el espaciado de «utilidad alta». Estudió sobre todo hechos, no programación. Mezclar preguntas antiguas es intercalar (interleaving), que tiene menos respaldo.                                                                                                   |
| Leer y predecir el código antes de escribirlo.                                               | Los recuadros *Predice primero*, luego *Pruébalo*, luego *Créalo*.                                                                           | Sentance, Waite y Kallia (2019), el enfoque PRIMM, *Computer Science Education*                                                          | Un marco bien fundamentado. Las evaluaciones en clase fueron positivas, pero por lo que vimos no eran ensayos controlados.                                                                                                                                                                                        |
| Los principiantes aprenden de ejemplos resueltos, y el beneficio disminuye con la habilidad. | Ejemplos completos al principio, ejercicios abiertos más largos después.                                                                     | La teoría de la carga cognitiva de Sweller (no volvimos a comprobar qué artículo citar); Kalyuga (2007), *Educational Psychology Review* | Bien establecido para principiantes, y el beneficio se invierte a medida que crece la habilidad. Solo leímos los resúmenes.                                                                                                                                                                                       |
| Poner etiquetas a los pasos de un ejemplo ayuda a resolver problemas nuevos.                 | Los recorridos nombran cada parte del código en orden.                                                                                       | Margulieux, Catrambone y Guzdial (2016), *Computer Science Education*                                                                    | Prometedor para principiantes en programación.                                                                                                                                                                                                                                                                    |
| Enseñar el modelo mental, no solo la sintaxis.                                               | Imágenes de la pila (stack) y del montículo (heap), y las mismas imágenes de la propiedad reutilizadas en cada capítulo.                     | Sorva (2013), *ACM Transactions on Computing Education*, sobre las «máquinas nocionales» (notional machines)                             | Una revisión muy citada que defiende esta idea. No es un experimento. Leímos el resumen.                                                                                                                                                                                                                          |
| La propiedad necesita un modelo, y una visión basada en permisos ayuda.                      | El [capítulo 5](05-borrowing.md) explica el préstamo como permisos que un préstamo quita y devuelve.                                         | Crichton, Gray y Krishnamurthi (2023), OOPSLA                                                                                            | Un estudio de los propios autores del modelo, que informa de mejores puntuaciones en una prueba de propiedad (un efecto de tamaño moderado) para quienes leyeron el capítulo reescrito. Según lo que entendemos por los resúmenes, comparó a lectores de dos versiones del libro y no fue un ensayo aleatorizado. |
| Muchos lectores del libro oficial de Rust se detienen en la propiedad.                       | Los [capítulos 4](04-ownership.md) y [5](05-borrowing.md) reciben el mayor cuidado, más imágenes y más práctica.                             | Crichton y Krishnamurthi (2024), OOPSLA, un estudio de más de 60 000 lectores                                                            | Un estudio grande. Zhu et al. (2022), ICSE, estudió qué les resulta difícil a los programadores de Rust, pero no pudimos leer sus resultados, así que no nos apoyamos en él para esto.                                                                                                                            |
| Reordenar código es una práctica eficiente.                                                  | *Pon las líneas en orden*, sin líneas de más.                                                                                                | Hou, Ericson y Wang (2023), ITiCSE; Harms, Chen y Kelleher (2016), ICER                                                                  | Los problemas de Parsons dieron el mismo aprendizaje más rápido, no más aprendizaje, en estudiantes universitarios. Las líneas «distractoras» adicionales restan eficiencia a los principiantes jóvenes, aunque trabajos posteriores lo discuten. Las dejamos fuera para mantenerlo simple.                       |
| Los errores del compilador pueden enseñar, pero la evidencia es mixta.                       | Cada error es real, y luego se explica con la idea que hay detrás, no solo con el mensaje.                                                   | Becker (2016); Pettit y Homer (2017)                                                                                                     | Mixta: uno encontró menos errores, el otro ningún beneficio, ambos con principiantes de Java. No encontramos ningún estudio sobre esto para Rust.                                                                                                                                                                 |

### Lo que no pudimos comprobar

El entorno aislado (sandbox) que se usó para escribir este libro podía leer resultados de búsqueda y
algunas páginas web, pero no el texto completo de la mayoría de los artículos, ni la edición de
Brown del libro de Rust. Por eso:

- Leímos **resúmenes y sinopsis** de los artículos de arriba, y no todos los artículos completos.
  Las cifras que salen de ellos son de segunda mano, y este libro no cita ninguna.
- **No hemos leído la edición de Brown** del libro. Lo que decimos sobre ella viene de los artículos
  de investigación que la describen.
- **Ningún estudio probó esta combinación exacta de métodos.** El patrón de los capítulos es un
  diseño propio a partir de las partes anteriores. Si a ti te funciona, o no, nos gustaría saberlo.
- La afirmación de que Rust es más difícil de aprender que otros lenguajes sale de encuestas a
  quienes lo aprenden. Es una percepción, y puede ser distinta para ti.

## Cómo se comprobó el código

Cada programa de este libro se compiló con un compilador real y, cuando termina con normalidad, se
ejecutó, y la salida se comparó con el texto. El mismo programa que construye el libro hace esto, y
hace fallar la construcción si algo difiere. En concreto:

- Programas que deben compilar y dar la salida impresa: se comprobaron ejecutándolos.
- Programas que deben fallar: se comprobó que fallan, y cada línea del error mostrado en el libro
  debe aparecer en el mensaje real del compilador. Acortamos los mensajes largos, pero nunca
  cambiamos una línea.
- Programas que deben entrar en pánico o fallar una prueba: se comprobaron del mismo modo.
- Unos pocos ejemplos necesitan algo más que un archivo: un segundo archivo, un crate de internet o
  la salida de `cargo test`. Los construimos como proyectos reales de Cargo y los ejecutamos. Su
  salida en el libro es lo que imprimieron.

Las versiones usadas: `rustc 1.97.0` y `cargo 1.97.0`, edición 2024, en Linux de 64 bits. Dos
figuras usan números medidos y lo dicen en sus pies: los tamaños de los tipos (Figura 5) y el
crecimiento de un `Vec` (Figura 13). Los números de crecimiento son un detalle de implementación de
la biblioteca estándar y pueden cambiar en otras versiones.

## Cómo se construyó

El libro está escrito en Markdown, un archivo por capítulo. Un pequeño script de compilación lo
convierte en cuatro formas: un PDF, una página web única que funciona sin conexión, un libro
electrónico (EPUB) y páginas Markdown sencillas al estilo de la documentación de rust-anything. Las
figuras las dibuja un script como archivos SVG, con una versión oscura para quienes usan el modo
oscuro. Las fuentes son IBM Plex Sans e IBM Plex Mono (SIL Open Font License), con una fuente con
serifa para los encabezados.

## Errores y correcciones

Si encuentras un error, una frase que te confundió o un ejemplo que ya no compila con una versión
más nueva de Rust, eso es un fallo del libro. El script de compilación hace fácil arreglarlo: cambia
el Markdown, ejecuta la compilación y cada ejemplo se comprueba de nuevo.

## Autor

Escrito por [erKam Yaman](https://github.com/erkamyaman), hecho en Türkiye. Encuentra al autor y el
proyecto aquí:

| Dónde            | Enlace                                                                     |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
