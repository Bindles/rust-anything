<!-- i18n: source=b9eac050 status=draft -->

# Ein Leitfaden zu Compiler-Fehlern

<div class="lede">

Du wirst jeden Tag Compiler-Fehler sehen, und sie sind der schnellste Lehrer, den Rust hat. Diese
Seite zeigt, wie du einen Fehler liest, und listet die Fehler auf, denen Einsteiger am häufigsten
begegnen, in einfachen Worten und mit der üblichen Lösung.

</div>

## Fünf Schritte für jeden Fehler

1.  **Lies die Überschrift.** Das ist die erste Zeile, sie beginnt mit `error[E....]`. Der Code in
    den eckigen Klammern, zum Beispiel `E0382`, ist der Name des Fehlers. Du kannst nach ihm suchen
    oder `rustc --explain E0382` ausführen, um eine lange Erklärung mit Beispielen zu bekommen.
2.  **Finde die Stelle.** Die Zeile, die mit `-->` beginnt, nennt Datei, Zeile und Spalte.
3.  **Lies die Markierungen unter dem Code.** Rust zeichnet Striche (`^^^` und `---`) mit kurzen
    Anmerkungen. Zusammen erzählen sie eine Geschichte: wo etwas begann, wo es sich änderte, wo es
    benutzt wurde.
4.  **Suche nach `help:` und `note:`.** Oft steht die Lösung schon da. Lies sie, bevor du sie
    übernimmst. Es ist ein Vorschlag, und manchmal ist er nicht der richtige Entwurf.
5.  **Behebe den ersten Fehler und führe das Programm dann erneut aus.** Spätere Fehler werden oft
    vom ersten verursacht. Wenn du ihn behebst, verschwinden vielleicht fünf andere.

Führe nach jeder kleinen Änderung `cargo check` aus. Das ist der schnellste Weg, den Compiler zu
fragen, was er davon hält.

## Die Fehler, denen du am häufigsten begegnest

| Code    | Überschrift, in einfachen Worten                                                              | Die übliche Lösung                                                                                                                  | Kapitel                                                                |
|---------|-----------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Du hast einen Wert benutzt, nachdem er verschoben wurde.                                      | Leihe ihn aus (`&x`), statt ihn zu verschieben, oder nimm `.clone()`, wenn du wirklich eine zweite Kopie brauchst.                  | [4](04-ownership.md)                                                   |
| `E0502` | Du wolltest etwas ändern, während es gelesen wird.                                            | Beende zuerst die Nutzung durch den Leser oder ändere die Reihenfolge der Zeilen.                                                   | [5](05-borrowing.md)                                                   |
| `E0499` | Zwei `&mut` auf dieselbe Sache gleichzeitig.                                                  | Benutze immer nur eine. Beende die erste, bevor du die zweite beginnst.                                                             | [5](05-borrowing.md)                                                   |
| `E0596` | Du wolltest etwas über eine `&`-Referenz ändern oder über eine Variable, die nicht `mut` ist. | Schreibe `let mut x`, oder nimm `&mut` in die Signatur und übergib `&mut x`.                                                        | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Du hast einer Variable etwas zugewiesen, die nicht `mut` ist.                                 | Schreibe `let mut x`.                                                                                                               | [2](02-values-and-variables.md)                                        |
| `E0308` | Nicht passende Typen: Erwartet wurde ein Typ, gefunden wurde ein anderer.                     | Wandle um (`as`, `.to_string()`, `.parse()`) oder korrigiere den Typ. Achte auf ein überflüssiges Semikolon am Ende einer Funktion. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Eine Referenz lebt länger als das, worauf sie zeigt.                                          | Halte den Besitzer länger am Leben oder gib einen Wert zurück, den du besitzt.                                                      | [5](05-borrowing.md)                                                   |
| `E0004` | Ein `match` deckt nicht jeden Fall ab.                                                        | Füge den fehlenden Zweig hinzu oder `_ =>`.                                                                                         | [7](07-enums-and-match.md)                                             |
| `E0277` | Einem Typ fehlt eine Fähigkeit, die der Code braucht (Trait fehlt).                           | Füge den Bound hinzu, leite das Trait mit `derive` ab oder nimm einen anderen Typ. Bei `?`: Gib ein `Result` zurück.                | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Fehlende Lebensdauer-Angabe.                                                                  | Füge das `'a` hinzu, das der Compiler vorschlägt.                                                                                   | [10](10-traits-and-generics.md)                                        |
| `E0603` | Du hast etwas Privates benutzt.                                                               | Füge `pub` hinzu.                                                                                                                   | [12](12-modules-crates-tests.md)                                       |

Vier weitere tauchen oft auf, und sie haben einfache Ursachen. Hier sind sie, jeweils mit dem Code,
der sie auslöst.

### E0425: cannot find value

Ein falsch geschriebener Name. Der Compiler rät sogar, was du gemeint hast.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Das sagt der Compiler**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

Du hast eine Methode aufgerufen, die der Typ nicht hat. Prüfe die Schreibweise und sieh in der
Dokumentation nach, was der Typ bietet. Ganzzahlen haben zum Beispiel `abs` und `pow`, aber kein
`length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Das sagt der Compiler**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

Du hast einen Namen benutzt, der nicht importiert wurde. Füge die `use`-Zeile hinzu, die der
Compiler vorschlägt.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Das sagt der Compiler**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

Rust konnte einen Typ nicht aus dem Code ableiten. Teile ihm den Typ mit, mit einer Typangabe oder
mit dem Turbofish.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Das sagt der Compiler**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Die Liste bekommt in diesem Programm nie ein Element, also kann Rust ihren Typ nicht wissen.
Schreibe `let items: Vec<i32> = Vec::new();` oder füge ein Element hinzu.

## Ein paar Gewohnheiten, die Zeit sparen

- **Kämpfe nicht durch Raten gegen den Compiler.** Frage dich, um welche Idee es in dem Fehler geht.
  Fast alle gehören zu einer von diesen: *nach dem Move benutzt* ([Kapitel 4](04-ownership.md)),
  *zweimal ausgeliehen* oder *beim Ändern ausgeliehen* ([Kapitel 5](05-borrowing.md)).
- **Zeichne es.** Schreibe die Variablen als Kästchen und zeichne für jede Referenz einen Pfeil. Das
  Bild aus [Kapitel 4](04-ownership.md) erklärt die meisten Fehler.
- **Mache das Beispiel kleiner.** Lösche Code, bis nur noch der Fehler übrig ist. Die Form des
  Problems wird klar, und es ist der beste Weg, um Hilfe zu bitten.
- **Vertraue der `help:`-Zeile, aber prüfe sie.** Ein `.clone()` oder `mut`, wo der Compiler es
  sagt, ist oft richtig und versteckt manchmal ein Entwurfsproblem.
- **Lies den Fehler morgen noch einmal.** Ein Fehler, der am Montag keinen Sinn ergab, liest sich am
  Freitag oft wie einfaches Deutsch.
