# Antworten

<a id="answers-01-hello-cargo"></a>

## Kapitel 1: Hallo, Cargo

1.  `rustc` ist der Compiler für eine einzelne Datei. `cargo` ist das Build-Werkzeug: Es legt
    Projekte an, ruft `rustc` für dich auf, lädt Bibliotheken herunter und führt Tests aus.
2.  `cargo check`.
3.  Dass es ein Makro ist und keine gewöhnliche Funktion.
4.  Zeile 7, Spalte 5 der Datei `src/main.rs`.
5.  Rust prüft ein Programm, bevor es läuft, damit dich ein Fehler jetzt Sekunden kostet statt
    später einen Absturz. Wenn es einen Fehler gibt, gibt es kein Programm, das laufen könnte.

<a id="answers-02-values-and-variables"></a>

## Kapitel 2: Werte und Variablen

1.  `mut`, wie in `let mut x = 1;`.
2.  `mut` lässt eine Variable ihren Wert ändern, und der Typ bleibt gleich. Shadowing legt eine neue
    Variable mit demselben Namen an, der Typ darf sich also ändern. Benutze Shadowing, um einen Wert
    in eine andere Form zu bringen, etwa Text in eine Zahl.
3.  `x` ist `f64`. `y` ist `i32`.
4.  Nein. `5` ist eine Ganzzahl und `2.5` eine Gleitkommazahl, und Rust mischt sie nicht. Schreibe
    `let total: f64 = 5.0 + 2.5;`, damit die Zahlen und der deklarierte Typ alle Gleitkommazahlen
    sind.
5.  `cargo check`.
6.  Es gibt einen Wert im Debug-Format aus, das für Tupel, Arrays und viele andere Typen
    funktioniert.

**Bring die Zeilen in die richtige Reihenfolge.** `width` und `height` kommen vor `area`, weil
`area` sie benutzt. Alles andere steht zwischen `fn main() {` und `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Ausgabe**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Kapitel 3: Funktionen und Kontrollfluss

1.  Der Compiler sagt `mismatched types`: Er hat `i32` erwartet und `()` gefunden. Entferne das
    Semikolon, damit `a * b` der zurückgegebene Ausdruck ist.
2.  `3`. Die letzte Zeile hat kein Semikolon, also ist sie der Wert des Blocks.
3.  Nein. Der Bereich `1..5` hört vor der 5 auf. Mit `1..=5` ist sie dabei.
4.  Die Bedingung eines `if` muss ein `bool` sein. Rust behandelt Zahlen nicht als wahr oder falsch,
    deshalb kann sich ein Fehler wie `if x = 5` nicht einschleichen.
5.  Es überschattet `x`: Das zweite `let` legt eine neue Variable an, und die alte ist verdeckt. Es
    funktioniert, weil Shadowing eine neue Variable erzeugt, und die darf einen anderen Typ haben.
6.  Schreibe `let mut x = ...;`.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Ausgabe**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Kapitel 4: Der Besitz

1.  Jeder Wert hat einen Besitzer. Es gibt immer nur einen Besitzer gleichzeitig. Wenn der Besitzer
    den Gültigkeitsbereich verlässt, wird der Wert verworfen.
2.  Du kannst `a` weiter benutzen, wenn sein Typ `Copy` ist, zum Beispiel eine Ganzzahl, eine
    Gleitkommazahl, ein `bool` oder ein `char`. Du kannst es nicht, wenn es Heap-Daten besitzt, wie
    ein `String`, denn dann wurde es nach `b` verschoben.
3.  `.clone()` macht eine vollständige, unabhängige Kopie, einschließlich der Heap-Daten. Ein Move
    ändert nur den Besitzer und kopiert keine Heap-Daten.
4.  Wenn sein Besitzer den Gültigkeitsbereich verlässt, also an der schließenden Klammer des Blocks,
    in dem der Besitzer lebt. Wurde der Wert verschoben, entscheidet der Gültigkeitsbereich des
    neuen Besitzers.
5.  Der `String` wird in die Funktion verschoben. `name` lässt sich in `main` nicht mehr benutzen,
    und der Text wird verworfen, wenn `takes` endet, es sei denn, er wird zurückgegeben.
6.  `()`, das bedeutet „nichts“. Das Semikolon macht die letzte Zeile zu einer Anweisung.

**Bring die Zeilen in die richtige Reihenfolge.** `a` muss existieren, bevor es geklont wird, und
`b` muss existieren (und `mut` sein), bevor `push` aufgerufen wird.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Ausgabe**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Kapitel 5: Referenzen und Ausleihe

1.  `&` ist eine schreibgeschützte Ausleihe, und davon kann es viele geben. Mit `&mut` kannst du den
    Wert ändern, und davon kann es immer nur eine gleichzeitig geben, und zur selben Zeit darf kein
    `&` leben.
2.  Zu jedem Zeitpunkt darfst du viele Leser (`&`) oder einen Schreiber (`&mut`) haben, nie beides.
3.  `first` ist ein Leser, `push` ist ein Schreiber, und `first` wird benutzt, nachdem der Schreiber
    begonnen hat. `push` könnte die Daten umlagern, sodass `first` auf freigegebenen Speicher zeigen
    würde.
4.  `&str`, eine Referenz auf Text, der im Programm selbst liegt.
5.  Ein `&str`-Parameter akzeptiert String-Literale, Slices von Strings und ganze `String`-Werte
    (mit `&` ausgeliehen). Ein `&String`-Parameter akzeptiert nur einen `String`.
6.  Der `String` wurde von `a` nach `b` verschoben. `b` ist jetzt der Besitzer, und `a` ist nicht
    mehr gültig.
7.  `()`, weil das Semikolon daraus eine Anweisung macht. Das ist ein Typfehler, wenn die Funktion
    etwas anderes versprochen hat.

**Bring die Zeilen in die richtige Reihenfolge.** Die Funktion steht zuerst. In `main` muss `text`
mit `mut` deklariert werden, bevor es mit `&mut` verliehen wird.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Ausgabe**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Kapitel 6: Strukturen und Methoden

1.  Eine Methode hat `self` (in irgendeiner Form) als ersten Parameter und wird mit einem Punkt
    aufgerufen, etwa `r.area()`. Eine assoziierte Funktion hat kein `self` und wird mit `::`
    aufgerufen, etwa `Rectangle::new(3, 4)`.
2.  `&self` leiht zum Lesen aus, `&mut self` leiht zum Ändern aus, und `self` übernimmt den Besitz,
    sodass der Aufrufer den Wert danach nicht mehr benutzen kann.
3.  `#[derive(Debug)]`.
4.  Nein. Die ganze Variable ist entweder `mut` oder nicht.
5.  `grow` braucht eine veränderliche Referenz, und die setzt `let mut big` voraus. Ein einfaches
    `let` macht die Variable schreibgeschützt.
6.  Der Wert wird in die Funktion verschoben, und deine Variable kann nicht mehr benutzt werden, es
    sei denn, die Struktur ist `Copy` oder die Funktion gibt sie zurück.

**Bring die Zeilen in die richtige Reihenfolge.** Zuerst kommt die Struktur, dann ihr `impl`, dann
`main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Ausgabe**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Kapitel 7: Enums, Option und match

1.  Jeder mögliche Wert muss einen Zweig haben, sonst lässt sich der Code nicht bauen. Das ist
    nützlich, weil dir der Compiler, wenn du später eine Variante hinzufügst, jedes `match` zeigt,
    das angepasst werden muss.
2.  `Some(5)` ist eine Kiste, die die Zahl 5 enthält. `None` ist eine leere Kiste. Beide haben den
    Typ `Option<i32>`.
3.  Es sind verschiedene Typen. Die `Option` könnte leer sein, und Rust zwingt dich zu entscheiden,
    was dann passieren soll, bevor du die Zahl darin benutzen kannst.
4.  Wenn dich nur ein Muster interessiert und du den Rest ignorieren willst.
5.  „Alles andere“. Es passt auf jeden Wert und bindet ihn nicht an einen Namen.
6.  `&self` leiht den Wert zum Lesen aus. `&mut self` leiht ihn zum Ändern aus.
7.  Eine, und gleichzeitig dürfen keine `&`-Referenzen leben.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Ausgabe**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Kapitel 8: Sammlungen: Vec, String und HashMap

1.  `v.get(i)` gibt eine `Option` zurück: `Some(&item)` oder `None`. `v[i]` gibt das Element zurück
    oder löst eine Panic aus, wenn `i` außerhalb des Bereichs liegt.
2.  Eine `for`-Schleife über einen `Vec` als Wert nimmt ihn (ein Move). Schreibe `for x in &v`, um
    ihn stattdessen auszuleihen.
3.  Text ist UTF-8, und ein Zeichen kann mehrere Bytes belegen, ein einzelner Index würde also kein
    Zeichen bedeuten. Benutze stattdessen `.chars()` oder einen Byte-Bereich, wenn du sicher bist.
4.  Es erhöht den Zähler für `word` um eins und beginnt bei null, wenn das Wort neu ist.
5.  Eine `HashMap` hat keine feste Reihenfolge, die Ausgabe könnte sich also von Lauf zu Lauf
    ändern.
6.  `Some(value)` und `None`.
7.  `push` kann die Elemente in einen größeren Speicherblock umlagern, sodass die Referenz auf
    freigegebenen Speicher zeigen könnte. Rust setzt die Regel für Leser und Schreiber schon beim
    Kompilieren durch.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Ausgabe**

``` text
2
```

<a id="answers-09-errors"></a>

## Kapitel 9: Fehler behandeln

1.  Eine Panic ist für Fehler im Programm und beendet es: ein Index hinter dem Ende eines `Vec`. Ein
    `Result` ist für erwartete Misserfolge, die der Aufrufer behandeln soll: Text parsen, der keine
    Zahl ist.
2.  `Ok(T)` für Erfolg und `Err(E)` für Misserfolg.
3.  Bei `Err` gibt es diesen Fehler sofort aus der aktuellen Funktion zurück. Bei `Ok` liefert es
    dir den Wert darin, und die Funktion macht weiter.
4.  `?` braucht einen Ort, an den es den Fehler zurückgeben kann. `main` gibt standardmäßig `()`
    zurück, und das kann keinen Fehler aufnehmen. Ändere `main` so, dass es ein `Result` zurückgibt.
5.  In Ordnung: in einem Test, in einem schnellen Experiment oder bei einem Literal, von dem du
    weißt, dass es gültig ist. Nicht in Ordnung: bei Benutzereingaben, Dateiinhalten oder
    Netzwerkdaten.
6.  `Option` sagt „ein Wert oder nichts“ (`Some` / `None`). `Result` sagt „ein Wert oder ein Fehler,
    der erklärt, was schiefgegangen ist“ (`Ok` / `Err`).
7.  `None`. Die Methode `get` gibt eine `Option` zurück, und an Index 99 gibt es kein Element.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Ausgabe**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Kapitel 10: Traits und generischer Code – ein sanfter Einstieg

1.  `T` steht für einen beliebigen Typ. `: PartialOrd` schränkt ihn auf Typen ein, die sich mit `<`
    und `>` vergleichen lassen. Genau das erlaubt der Funktion, zwei davon zu vergleichen.
2.  Eine benannte Liste von Methoden, die ein Typ zu liefern verspricht, sodass sich Code für „jeden
    Typ, der diese hat“ schreiben lässt.
3.  `Debug` gibt eine Form für Programmierer aus (`{:?}`), und du kannst es ableiten. `Display` gibt
    die Form für Benutzer aus (`{}`), und du musst es selbst schreiben.
4.  Die Struktur wird bei der Zuweisung und beim Übergeben an Funktionen kopiert statt verschoben,
    sodass die alte Variable benutzbar bleibt. Alle ihre Felder müssen ebenfalls `Copy` sein.
5.  Von welchen Eingaben die zurückgegebene Referenz ausgeliehen ist, damit er prüfen kann, dass das
    Ergebnis sie nicht überlebt. Sie ändert nichts daran, wie lange irgendetwas lebt.
6.  Ein generisches Enum mit zwei Varianten, `Some(T)` und `None`.
7.  Ein Move wechselt den Besitzer und lässt die alte Variable unbenutzbar zurück. Eine Kopie
    dupliziert einen kleinen Wert, der nur auf dem Stack liegt, und beide bleiben benutzbar.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Ausgabe**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Kapitel 11: Closures und Iteratoren

1.  Eine Closure mit zwei Parametern, `a` und `b`, die deren Summe zurückgibt.
2.  Eine Closure erfasst Variablen von der Stelle, an der sie erzeugt wurde, meist indem sie sie
    ausleiht. Eine Funktion hat keine solche Umgebung.
3.  Methoden wie `map` und `filter` bauen nur einen Plan. Die Arbeit passiert, wenn jemand
    Ergebnisse verlangt, etwa `collect`, `sum` oder eine `for`-Schleife.
4.  `.iter()` leiht jeden `String` aus (`&String`) und lässt die Liste in Ruhe. `.into_iter()` nimmt
    jeden `String` aus der Liste heraus und braucht die Liste auf.
5.  Es muss wissen, welche Sammlung es bauen soll. Sage es ihm mit einer Typangabe
    (`let v: Vec<i32> = ...`) oder dem Turbofish (`.collect::<Vec<i32>>()`).
6.  Es gibt diesen Fehler sofort aus der aktuellen Funktion zurück.
7.  Eine `Option`: `Some(&item)`, wenn der Index oder Schlüssel existiert, sonst `None`.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Ausgabe**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Kapitel 12: Module, Crates und Tests

1.  Ein Paket ist das, was Cargo baut: ein Ordner mit einer `Cargo.toml`. Ein Crate ist ein Programm
    oder eine Bibliothek darin. Ein Modul ist eine benannte Gruppe von Code innerhalb eines Crates.
2.  Privat. Schreibe `pub` vor ein Element, damit es außerhalb des Moduls sichtbar wird.
3.  Es holt einen Namen in den Gültigkeitsbereich, sodass du einen kurzen Namen statt des
    vollständigen Pfads benutzen kannst.
4.  `cargo add <name>`.
5.  Es markiert Code, der nur kompiliert wird, wenn du die Tests ausführst, sodass
    Test-Hilfsfunktionen nicht in deinem normalen Programm landen.
6.  Eine Bedingung an einen generischen Typ, wie `T: PartialOrd`, die festlegt, was der Typ können
    muss.
7.  Es führt die Iterator-Pipeline aus und sammelt die Elemente in einer neuen Sammlung, etwa einem
    `Vec`.

**Bring die Zeilen in die richtige Reihenfolge.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Ausgabe**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Kapitel 13: Projekt: ein Wortzähler

1.  Sie nimmt Text entgegen und gibt einen Wert zurück, ganz ohne Dateien oder Eingabe, sodass ein
    Test sie mit einem kleinen String aufrufen und das Ergebnis vergleichen kann. `main` liest
    Dateien und gibt aus, was schwerer zu prüfen ist.
2.  Sie liest den Text nur. Ein `&str` leiht aus, also behält der Aufrufer den Besitz und kann ein
    Literal, einen `String` oder einen Slice übergeben.
3.  Es löst Gleichstände auf. Sind zwei Elemente nach der Anzahl gleich, vergleicht `then` sie
    stattdessen nach dem Wort.
4.  Alles hat funktioniert, und es gibt keinen Wert zurückzugeben. `Ok` ist die Erfolgsvariante, und
    `()` bedeutet „nichts“.
5.  `fs::read_to_string(path)?` gibt ein `Err` zurück, und `?` gibt diesen Fehler aus `main` zurück,
    sodass das Programm ihn ausgibt und mit einem Fehler-Code endet.
6.  Sie kann den Wert benutzen, ohne ihn zu besitzen. Der Besitzer behält ihn, und die Ausleihe
    endet, wenn die Funktion zurückkehrt.
7.  Nein. `word` wurde in die Map verschoben, also gehört es jetzt der Map. `String` ist nicht
    `Copy`.
