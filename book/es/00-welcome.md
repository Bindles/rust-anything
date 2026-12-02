<!-- i18n: source=698390e4 status=draft -->

# Lee esto primero

<div class="lede">

Rust es un lenguaje que detecta familias enteras de errores antes de que tu programa llegue a
ejecutarse. Este libro te enseña la parte de Rust que necesitas para escribir programas reales, con
palabras sencillas y una idea cada vez.

</div>

## A quién va dirigido este libro

Este libro está pensado para dos tipos de lector.

- **Estás empezando a programar.** Nada de lo que sigue da por hecho que hayas escrito código antes.
  Cada palabra nueva se explica la primera vez que aparece, y al final hay un glosario.
- **Ya sabes programar en otro lenguaje.** Avanzarás más rápido. Busca los cuadros llamados *¿Vienes
  de otro lenguaje?*. Comparan Rust con Python, JavaScript, Java y C o C++.

Nos detenemos antes de la parte avanzada. No verás código `unsafe`, programación asíncrona, macros
escritas por ti, hilos ni las reglas completas de los tiempos de vida (lifetimes). Todo eso existe y
es útil, pero resulta más fácil cuando lo básico ya te sale con naturalidad. El [Apéndice
D](a4-next-steps.md) los enumera como tus próximos pasos.

Al terminar, podrás leer la mayor parte del código Rust para principiantes, escribir pequeños
programas de línea de comandos y entender los mensajes de error que te da el compilador. Esa última
habilidad es la que más importa. En Rust, el compilador es un maestro estricto, y pasarás mucho
tiempo hablando con él.

## ¿Por qué aprender Rust?

La mayoría de los programas se escriben en un lenguaje que comprueba muy poco antes de ejecutarlos.
Los errores se descubren más tarde, cuando los encuentra un usuario. Rust comprueba más desde el
principio. Se niega a compilar un programa que podría leer memoria ya liberada, o cambiar un valor
mientras otra parte del código lo está leyendo. Eso hace más difíciles las primeras semanas y más
tranquilos los años siguientes.

Un ejemplo reciente viene de Anthropic. Su equipo de ingeniería migró de Python a Rust la API de
Messages, el servicio que hay detrás de Claude. El equipo informa de que la versión en Rust usa
aproximadamente un 70 % menos de CPU por solicitud y más de un 80 % menos de memoria por solicitud,
y de que la mediana del tiempo hasta el primer token bajó cerca de un 20 % (Figura 1). Vale la pena
leer el artículo completo: [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Figura 1. Resultados informados de la migración de Anthropic de Python a Rust. Las filas se midieron en periodos distintos y en lugares distintos, así que léelas como tres resultados separados, no como una sola puntuación." />
<figcaption aria-hidden="true"><strong>Figura 1.</strong> Resultados informados de la migración de
Anthropic de Python a Rust. Las filas se midieron en periodos distintos y en lugares distintos, así
que léelas como tres resultados separados, no como una sola puntuación.</figcaption>
</figure>

Ten cuidado con esta historia. Describe un servicio muy grande, escrito y revisado por un equipo
numeroso, y el propio equipo dice que lo difícil no fue escribir el Rust. Lo difícil fue demostrar
que el código nuevo se comportaba exactamente igual que el anterior. Para la mayoría de los lectores
de este libro, la velocidad no es la razón principal para aprender Rust. Las razones principales son
más sencillas:

- **Menos sorpresas.** En Rust seguro no pueden ocurrir familias enteras de errores.
- **Buenos mensajes de error.** El compilador te dice qué está mal y, a menudo, cómo arreglarlo.
- **Una sola herramienta para todo.** `cargo` compila, ejecuta, prueba y administra bibliotecas.
- **Funciona en todas partes.** Herramientas de línea de comandos, servidores web, videojuegos,
  teléfonos y el navegador.

También es justo decir que Rust es más difícil de aprender que Python o JavaScript. Las
investigaciones sobre quienes aprenden Rust, entre ellas un estudio con más de 60 000 lectores del
libro oficial de Rust, encuentran que la propiedad (ownership) y el préstamo, tema de la Parte II,
son el punto donde mucha gente se detiene o se atasca. Por eso este libro pone el mayor cuidado ahí.

## Cómo enseña este libro

No improvisamos un método de enseñanza. Leímos qué dice la investigación que funciona con quienes
empiezan y lo aplicamos. Aquí va la versión corta. La lista completa, con las fuentes y el grado de
certeza de cada punto, está en el [Apéndice E](a5-about.md).

1.  **Adivina antes de mirar.** Predices qué hace un programa y después lo ejecutas. Incluso una
    suposición equivocada hace que la respuesta correcta se te quede grabada. Los educadores lo
    llaman *Predecir, Ejecutar, Investigar, Modificar, Crear* (PRIMM, por sus siglas en inglés).
2.  **Estudia ejemplos resueltos y luego ve soltándolos.** Los principiantes aprenden más con un
    ejemplo terminado, con cada paso explicado, que con una página en blanco. A medida que mejoras,
    los ejemplos se hacen más cortos y los ejercicios más largos.
3.  **Ponte a prueba y vuelve a las ideas antiguas.** Recordar algo de memoria te enseña más que
    volver a leerlo. Cada serie de preguntas mezcla ideas nuevas con ideas viejas.
4.  **Dibuja la máquina.** Muchos errores nacen de una imagen equivocada de lo que hace la máquina.
    Dibujamos la memoria desde el principio y seguimos usando las mismas imágenes.
5.  **Trata los errores como información.** Verás errores reales del compilador, copiados tal cual,
    con cada parte explicada.

Cada idea pasa por los mismos seis pasos (Figura 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Figura 2. El ciclo que se usa en cada sección. Los pasos 1 y 5 te piden recordar o adivinar antes de ver la respuesta. Es a propósito." />
<figcaption aria-hidden="true"><strong>Figura 2.</strong> El ciclo que se usa en cada sección. Los
pasos 1 y 5 te piden recordar o adivinar antes de ver la respuesta. Es a propósito.</figcaption>
</figure>

## Cómo leer un capítulo

Cada capítulo empieza con una lista breve de lo que aprenderás. Después, los cuadros te dicen qué
hacer.

| Cuadro                        | Qué te pide                                                             |
|-------------------------------|-------------------------------------------------------------------------|
| **Predice primero**           | Detente. Di o escribe lo que crees que ocurre. Luego sigue leyendo.     |
| **Pruébalo**                  | Cambia el ejemplo y ejecútalo de nuevo. Se permite romperlo.            |
| **Créalo**                    | Escribe un programa pequeño desde un archivo en blanco. Incluye pistas. |
| **Ponte a prueba**            | Responde de memoria. Las respuestas están al final del libro.           |
| **Ojo**                       | Un error que cometen muchos estudiantes.                                |
| **¿Vienes de otro lenguaje?** | Una comparación para lectores que ya saben programar.                   |
| **Resumen**                   | Una lista corta para recordar y, a menudo, una imagen.                  |

Algunos capítulos tienen también *Pon las líneas en orden*: un programa corto con las líneas
desordenadas. Tú averiguas el orden. No hay trucos ni líneas de más.

No te saltes los cuadros. Leer sin más parece fácil y enseña poco. Los cuadros parecen más
difíciles, y es en ellos donde aprendes.

## Cómo ejecutar los ejemplos

Cada ejemplo de código de este libro se compiló y se ejecutó con un compilador de Rust real (versión
1.97, edición 2024) antes de imprimirse. Si un ejemplo muestra una salida, es la que produjo el
programa. Si muestra un error, es el que imprimió el compilador.

Puedes copiar cualquier ejemplo con el ratón, aunque no hace falta. En la edición web, cada bloque
de código tiene un botón Copiar. La carpeta `code/` que acompaña a este libro contiene cada programa
como un archivo, para que puedas abrirlo en tu editor.

Los comandos de terminal se muestran solos, sin `$` delante, para que puedas pegarlos directamente
en una terminal. Su salida va en un cuadro aparte, debajo.

**Terminal**

``` bash
rustc --version
```

**Salida**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Tu número de versión será distinto, y no pasa nada. Cualquier versión desde la 1.85 sirve para este
libro.

## El camino

Hay trece capítulos repartidos en cuatro partes (Figura 3). Después del [capítulo
7](07-enums-and-match.md) ya puedes escribir programas útiles. Los [capítulos 8](08-collections.md)
a [13](13-project-wordfreq.md) convierten esas ideas en herramientas reales, y el [capítulo
13](13-project-wordfreq.md) construye una de principio a fin.

<figure>
<img src="figures/book-map.svg"
alt="Figura 3. El camino a través de este libro. Los capítulos 4 y 5 son los que conviene tomar con calma." />
<figcaption aria-hidden="true"><strong>Figura 3.</strong> El camino a través de este libro. Los
capítulos 4 y 5 son los que conviene tomar con calma.</figcaption>
</figure>

> **Consejo.**
>
> Planea una sesión corta cada día en lugar de una sesión larga a la semana. Recordar funciona mejor
> cuando dejas pasar algo de tiempo entre intentos. Bastan de veinte a cuarenta minutos al día.

Cuando estés listo, pasa la página e instala Rust.
