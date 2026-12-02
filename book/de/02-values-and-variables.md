<!-- i18n: source=45a1d5c2 status=draft -->

# Werte und Variablen

<div class="lede">

Ein Programm besteht größtenteils aus Werten, die herumgereicht werden: Zahlen, Text,
Ja-oder-Nein-Antworten. Dieses Kapitel zeigt, wie Rust sie speichert, warum Variablen sich nicht
ändern können, solange du es nicht sagst, und welche Grundtypen es gibt.

</div>

> **Das lernst du.**
>
> - Wie `let` eine Variable anlegt und warum sie von Haus aus unveränderlich ist.
> - Wofür `mut`, Shadowing (Überschattung) und `const` gut sind.
> - Die Grundtypen: Ganzzahlen, Gleitkommazahlen, `bool`, `char`, Tupel und Arrays.
> - Wie du Werte mit `{}` und `{:?}` ausgibst.

## Variablen sind von Haus aus unveränderlich

Du legst eine Variable mit `let` an. Hat sie erst einmal einen Wert, behält sie ihn.

> **Erst raten.**
>
> Wird dieses Programm kompilieren? Wenn nicht: Worüber, glaubst du, wird sich der Compiler
> beschweren?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Es kompiliert nicht. Das sagt der Compiler, gekürzt auf die wichtigen Zeilen:

**Das sagt der Compiler**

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

*Unveränderlich* (*immutable*) heißt „kann sich nicht ändern“. In Rust ist eine Variable
unveränderlich, solange du nicht das Schlüsselwort `mut` hinzufügst. Der Compiler zeigt dir sogar
die Lösung: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Ausgabe**

``` text
x is 5
x is 6
```

Warum verlangt eine Sprache, dass du um Veränderung bittest? Weil die meisten Variablen sich nie
ändern müssen, und wenn du Code liest, ist eine feste Variable eine Sache weniger, die du im Kopf
behalten musst. Ein `mut` im Code sagt dir: *Achte auf diese hier.*

## Werte ausgeben

Du hast `{x}` in `println!` schon gesehen. Ein Variablenname in geschweiften Klammern wird durch den
Wert dieser Variable ersetzt. Du kannst die Klammern auch leer lassen und die Werte hinter dem Text
auflisten.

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

**Ausgabe**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` bedeutet „zwei Stellen nach dem Dezimalpunkt“. `{:>6}` richtet rechtsbündig in einem sechs
Zeichen breiten Feld aus, `{:<6}` linksbündig und `{:^6}` zentriert. Du musst dir das nicht merken.
Schlage es nach, wenn du es brauchst.

Für Werte ohne einfache Textform, etwa Tupel und Listen, benutzt du `{:?}`. Das `?` steht für
„Debug-Format“: eine Form, die dir beim Programmieren helfen soll.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Ausgabe**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Shadowing: eine neue Variable mit demselben Namen

Du kannst mit `let` eine neue Variable anlegen, deren Name schon existiert. Die neue *überschattet*
(*shadows*) die alte: Ab dieser Zeile bedeutet der Name die neue Variable.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Ausgabe**

``` text
3
```

Das erste `spaces` ist Text. Das zweite `spaces` ist eine Zahl. Shadowing lässt dich den Typ ändern
und trotzdem einen guten Namen behalten. Mit `mut` geht das nicht, denn eine `mut`-Variable behält
ihren Typ ein Leben lang.

> **Achtung.**
>
> `let x = 6;` ist nicht dasselbe wie `x = 6;`. Die erste Zeile legt eine **neue** Variable an. Die
> zweite **ändert** eine bestehende und funktioniert nur mit `mut`.

## Konstanten

Eine `const` ist ein Wert, der für das ganze Programm feststeht. Ihr Name wird üblicherweise in
Großbuchstaben geschrieben, und sie muss einen Typ haben.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Ausgabe**

``` text
3600
```

Benutze eine Konstante für eine Zahl, die eine Bedeutung hat, damit sich niemand fragen muss, woher
die `3600` kommt.

## Typen

Jeder Wert hat einen *Typ*: Er sagt, was für eine Art von Ding der Wert ist. Rust findet den Typ
meistens selbst heraus (*Typinferenz*), und du kannst ihn auch mit einem Doppelpunkt hinschreiben:
`let x: i32 = 5;`.

**Ganzzahlen** sind ganze Zahlen. Der Name nennt die Größe: `i8`, `i16`, `i32`, `i64`, `i128` sind
vorzeichenbehaftet (sie können negativ sein). `u8`, `u16`, `u32`, `u64`, `u128` sind vorzeichenlos
(null und aufwärts). Wenn nichts anderes den Typ festlegt, ist eine Ganzzahl ein `i32`.

**Gleitkommazahlen** sind Zahlen mit Dezimalpunkt: `f32` und `f64`. Der Standard ist `f64`.

**`bool`** ist `true` oder `false`.

**`char`** ist ein einzelnes Zeichen in einfachen Anführungszeichen: `'a'`, `'7'`, `'é'`, `'🦀'`.
Ein `char` ist vier Bytes groß, kann also jedes Unicode-Zeichen aufnehmen.

Diese Größen sind keine Schätzung, wir haben sie gemessen (Abbildung 5). Ein `char` ist vier Bytes
groß und ein `bool` eines. Beachte `String` und `&str`: Sie brauchen mehr Platz als die meisten
einzelnen Zahlen, weil sie sich auch merken, wo ihre Zeichen liegen und wie viele es sind (ein
`String` merkt sich außerdem seine Kapazität). Das sehen wir uns in [Kapitel 4](04-ownership.md) an.

<figure>
<img src="figures/type-sizes.svg"
alt="Abbildung 5. Größe gängiger Typen in Bytes, gemessen mit std::mem::size_of. Die Texttypen, in Orange, sind größer als die meisten Zahlen, weil sie einen Zeiger und eine Länge mitführen." />
<figcaption aria-hidden="true"><strong>Abbildung 5.</strong> Größe gängiger Typen in Bytes, gemessen
mit std::mem::size_of. Die Texttypen, in Orange, sind größer als die meisten Zahlen, weil sie einen
Zeiger und eine Länge mitführen.</figcaption>
</figure>

### Typen mischen sich nicht

Rust wandelt nie stillschweigend einen Zahlentyp in einen anderen um. Einen `i32` und einen `i64` zu
addieren ist ein Fehler.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Das sagt der Compiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(Der Compiler gibt eine zweite, ähnliche Meldung zu `i32 + i64` aus. Lies die erste.) Zum Umwandeln
sagst du es mit `as` ausdrücklich:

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

**Ausgabe**

``` text
15
44
3
```

Sieh dir die letzten beiden Zeilen an. `as` kann Information verlieren. `300` passt nicht in ein
`u8`, also läuft das Ergebnis über und wird zu `44`. Aus `3.99` wird `3`: Die Nachkommastellen
werden abgeschnitten. Wandle mit Absicht um und wisse, was du dabei aufgibst.

> **Kommst du aus einer anderen Sprache?.**
>
> - **JavaScript:** Dort gibt es einen einzigen Typ `number`. Rust hat viele, und du wählst. Das
>   `x | 0` von JavaScript presst eine Zahl in 32 Bit, aber der Wert bleibt eine gewöhnliche
>   `number`, und du musst den Kniff nach jeder Rechnung wiederholen. Ein Rust-`i32` hat immer 32
>   Bit.
> - **Python:** Dort laufen Ganzzahlen nie über. In Rust hat ein `i32` einen festen Wertebereich. Im
>   Debug-Build bricht das Programm mit einer Panic ab, wenn du ihn überschreitest. Im
>   `--release`-Build läuft der Wert still über, prüfe den Bereich also selbst, wenn es darauf
>   ankommt.
> - **C und C++:** Rust hat keine automatischen Umwandlungen zwischen Zahlentypen. Es lässt dich
>   auch keine Variable lesen, bevor sie einen Wert hat.

## Tupel und Arrays

Ein **Tupel** fasst einige Werte zusammen, die verschiedene Typen haben dürfen. Seine Größe steht
fest. Auf einen Teil greifst du mit einem Punkt und einer Position zu, von null aus gezählt.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Ausgabe**

``` text
Ada is 36
Ada / 36
```

Die Zeile `let (name, age, _) = person;` *packt* das Tupel in drei Teile *aus*. Der Unterstrich `_`
bedeutet „den brauche ich nicht“.

Ein **Array** enthält mehrere Werte vom **selben** Typ, ebenfalls mit fester Größe. Auf ein Element
greifst du mit eckigen Klammern zu, wieder von null aus.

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

**Ausgabe**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` bedeutet „fünf Kopien von 0“. Arrays können nicht wachsen. Wenn du eine Liste brauchst, die
wächst, benutzt du einen `Vec`, in [Kapitel 8](08-collections.md).

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Diese Zeilen ergeben ein Programm, das `area = 12` ausgibt. Bring sie in die richtige Reihenfolge.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Mache `x` im ersten Beispiel zu `mut` und ändere `x` dann dreimal.
> 2.  Überschatte `x` so, dass das erste eine Zahl ist und das zweite der Text `"five"`. Gib beide
>     aus.
> 3.  Probiere `let n: u8 = 256;` und lies den Fehler.
> 4.  Ändere `{:.2}` in `{:.0}` und in `{:.5}`. Was passiert mit `3.14159`?

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe ein Programm, das eine Temperatur von Celsius in Fahrenheit umrechnet. Benutze
> `f = c * 9.0 / 5.0 + 32.0`. Gib `100 C = 212 F` aus und benutze für beide Zahlen Variablen.
>
> Hinweis: Benutze `f64` und schreibe die Zahlen mit Dezimalpunkt (`9.0`, nicht `9`), weil Rust
> Ganzzahlen und Gleitkommazahlen nicht mischt.

## Teste dich

> **Teste dich.**
>
> 1.  Welches Schlüsselwort lässt dich eine Variable ändern?
> 2.  Was ist der Unterschied zwischen `mut` und Shadowing? Wann würdest du Shadowing benutzen?
> 3.  Welchen Typ hat `let x = 2.5;`? Welchen Typ hat `let y = 7;`?
> 4.  Kompiliert `let total: i32 = 5 + 2.5;`? Warum oder warum nicht?
> 5.  *Aus [Kapitel 1](01-hello-cargo.md):* Welcher Befehl prüft deinen Code, ohne ein Programm zu
>     bauen?
> 6.  Was macht `{:?}` in `println!`?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-02-values-and-variables)

> **Zusammenfassung.**
>
> - `let` legt eine Variable an. Sie ist unveränderlich, solange du nicht `mut` hinzufügst.
> - Shadowing legt eine neue Variable mit einem alten Namen an und kann den Typ ändern.
> - Ganzzahlen (`i32`, `u8` …), Gleitkommazahlen (`f64`), `bool`, `char`, Tupel und Arrays sind die
>   Grundtypen.
> - Rust mischt Zahlentypen nie von selbst. Benutze `as` und wisse, was du verlierst.
> - `{}` gibt einfachen Text aus. `{:?}` gibt eine Debug-Form aus.
