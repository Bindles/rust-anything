<!-- i18n: source=611137c1 status=draft -->

# Module, Crates und Tests

<div class="lede">

Ein Programm mit einer Datei und fünfzig Funktionen ist schwer zu lesen. Dieses Kapitel zeigt, wie
du Code in Module und Dateien aufteilst, wie du die Bibliotheken anderer benutzt und wie du Tests
schreibst, damit du Code ohne Angst ändern kannst.

</div>

> **Das lernst du.**
>
> - Wie `mod`, `pub` und `use` Code ordnen.
> - Wie du ein Programm in mehrere Dateien aufteilst.
> - Wie du mit `cargo add` eine Bibliothek (ein *Crate*) hinzufügst.
> - Wie du mit `cargo test` Tests schreibst und ausführst.

## Wörter, die du hören wirst

- Ein **Paket** (*package*) ist das, was `cargo new` erzeugt: ein Ordner mit einer `Cargo.toml`.
- Ein **Crate** ist eine Kompilierungseinheit: entweder ein Programm (ein *Binär-Crate*, das bei
  `src/main.rs` beginnt) oder eine Bibliothek (ein *Bibliotheks-Crate*, das bei `src/lib.rs`
  beginnt). Ein Paket enthält ein oder mehrere Crates.
- Ein **Modul** (*module*) ist eine benannte Gruppe von Code innerhalb eines Crates.

## Module

Ein Modul fasst zusammengehörige Elemente zusammen und entscheidet, welche davon von außen sichtbar
sind. Du schreibst eines mit `mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Ausgabe**

``` text
planted beans
carrot
```

Module bilden einen Baum (Abbildung 16). Du gehst ihn mit `::` entlang, wie Ordner in einem Pfad.

<figure>
<img src="figures/module-tree.svg"
alt="Abbildung 16. Ein Crate ist ein Baum aus Modulen. Das Crate selbst ist die Wurzel. Ein Pfad wie crate::kitchen::cook benennt eine Funktion, indem er den Baum hinabläuft." />
<figcaption aria-hidden="true"><strong>Abbildung 16.</strong> Ein Crate ist ein Baum aus Modulen.
Das Crate selbst ist die Wurzel. Ein Pfad wie crate::kitchen::cook benennt eine Funktion, indem er
den Baum hinabläuft.</figcaption>
</figure>

### Elemente sind standardmäßig privat

> **Erst raten.**
>
> `plant` steht ohne `pub`. `main` liegt außerhalb des Moduls `garden` und ruft `plant` auf. Wird
> das kompilieren?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Das sagt der Compiler**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Elemente in einem Modul sind privat: Code außerhalb kommt nicht an sie heran. Schreibe `pub` davor,
um eines öffentlich zu machen. Das ist ein guter Standard. Ein Modul kann seine Hilfsfunktionen
verstecken und dem Rest des Programms nur eine kleine, aufgeräumte Auswahl an Funktionen zeigen.

### Kürzere Namen mit use

Lange Pfade zu schreiben wird mühsam. `use` holt einen Namen in den Gültigkeitsbereich:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Ausgabe**

``` text
27
16
```

Du hast `use` schon für `std::collections::HashMap` benutzt. In einem Modul bedeutet `super::` „das
Modul über mir“ und `crate::` „die Wurzel dieses Crates“.

## In Dateien aufteilen

Wenn ein Modul wächst, gib ihm eine eigene Datei. Lege den Code in `src/garden.rs` ab und schreibe
in `src/main.rs` `mod garden;` mit einem Semikolon statt geschweifter Klammern. Rust lädt die Datei
für dich.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      enthält die Zeile  mod garden;
    └── garden.rs    enthält den Code des Moduls garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

Der Code ist genau derselbe wie in `mod garden { ... }`, nur verschoben. Die geschweiften Klammern
werden zur Datei, und `garden::plant` funktioniert weiter.

## Eine Bibliothek benutzen

Rust-Bibliotheken heißen Crates, und sie werden auf [crates.io](https://crates.io) geteilt. Mit
`cargo add` fügst du eine hinzu. Nimm als Beispiel `itertools`, eine Bibliothek mit zusätzlichen
Iterator-Methoden.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo ändert die `Cargo.toml` für dich:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Die Versionsnummer kann neuer sein, wenn du das liest, und das ist in Ordnung. Benutze es jetzt in
`src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Ausgabe**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo hat das Crate und seine Abhängigkeit heruntergeladen, beide kompiliert und dein Programm
ausgeführt. Der erste Build dauert länger, spätere Builds verwenden die Arbeit wieder. Cargo hat
außerdem eine Datei namens `Cargo.lock` geschrieben. Sie hält die genauen Versionen fest, die es
benutzt hat, damit dein Build morgen derselbe ist.

> **Achtung.**
>
> Ein Crate ist fremder Code und läuft mit denselben Rechten wie dein eigener. Bevorzuge Crates, die
> weit verbreitet sind und gepflegt werden, lies ihre Dokumentation auf [docs.rs](https://docs.rs)
> und halte deine Liste der Abhängigkeiten kurz.

## Tests

Ein Test ist eine Funktion, die prüft, ob anderer Code funktioniert. Rust hat das Testen eingebaut,
ohne zusätzliche Bibliothek. Du markierst eine Funktion mit `#[test]` und vergleichst mit
`assert_eq!(left, right)`. Ein Test besteht, wenn er zu Ende läuft, und schlägt fehl, wenn er eine
Panic auslöst.

Üblich ist es, Tests in ein Modul am Ende derselben Datei zu legen. Es wird mit `#[cfg(test)]`
markiert, damit es nur gebaut wird, wenn du testest:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` holt alles aus dem darüberliegenden Modul in die Tests. Führe sie so aus:

**Terminal**

``` bash
cargo test
```

**Ausgabe**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` gibt noch ein paar weitere Zeilen darüber aus, was kompiliert wird und wo die Tests
liegen. Das hier sind die, auf die es ankommt.) Jetzt zerstöre einen Test absichtlich. Ändere den
erwarteten Wert des zweiten Tests auf `-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Das sagt der Compiler**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Eine gute Fehlermeldung nennt dir den Namen des Tests, die Zeile und beide Werte. Beachte, dass ein
fehlgeschlagener Test die anderen nicht aufhält. Korrigiere die Zahl, führe es noch einmal aus, und
die Zeile wird grün.

> **Tipp.**
>
> Schreibe einen Test, wenn du einen Fehler findest: Schreibe zuerst einen Test, der wegen des
> Fehlers fehlschlägt, und korrigiere dann den Code, bis er besteht. So kann der Fehler nie
> unbemerkt zurückkehren. Das größte Beispiel dafür in diesem Buch ist [Kapitel
> 13](13-project-wordfreq.md), wo uns Tests die Sicherheit geben, den Code zu ändern.

Du kannst auch testen, dass etwas schiefgeht, mit `#[should_panic]`, und Tests dürfen ein `Result`
zurückgeben, sodass du in ihnen `?` benutzen kannst. Für den Anfang decken `assert_eq!` und
`assert!` das meiste ab.

> **Kommst du aus einer anderen Sprache?.**
>
> - **JavaScript:** `cargo test` ist wie Jest oder Vitest, nur eingebaut. **Python:** wie `pytest`,
>   mit dem Test direkt neben dem Code.
> - **Java:** `mod tests` ist wie eine JUnit-Klasse in derselben Datei. **Go:** dieselbe Idee wie
>   `go test`.
> - **npm, pip, Maven:** `Cargo.toml` ist die `package.json`, und `Cargo.lock` ist die
>   `package-lock.json`.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm hat ein Modul mit einer öffentlichen Funktion, die `main` über ein `use` aufruft.
> Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Entferne das `pub` von `garden::vegetables` und lies den Fehler.
> 2.  Füge einen `#[test]` für `cube` hinzu (im Modulbeispiel) und führe `cargo test` aus.
> 3.  Führe `cargo add fastrand` in einem neuen Projekt aus und sieh nach, was sich in der
>     `Cargo.toml` geändert hat.
> 4.  Schreibe einen Test, von dem du erwartest, dass er fehlschlägt, und lies die ganze
>     Fehlermeldung.

## Bau es selbst

> **Bau es selbst.**
>
> Lege ein Projekt mit einem Modul `temperature` an, das die beiden öffentlichen Funktionen `c_to_f`
> und `f_to_c` aus [Kapitel 2](02-values-and-variables.md) enthält. Verschiebe das Modul in eine
> eigene Datei. Füge ein Test-Modul hinzu, das prüft, dass `c_to_f(100.0) == 212.0` gilt und dass
> Hin- und Zurückrechnen denselben Wert ergibt (für einen Wert, der in Gleitkommazahlen exakt
> darstellbar ist, wie `0.0`).

## Teste dich

> **Teste dich.**
>
> 1.  Was ist der Unterschied zwischen einem Paket, einem Crate und einem Modul?
> 2.  Sind die Elemente eines Moduls standardmäßig öffentlich oder privat? Wie änderst du das?
> 3.  Was macht `use`?
> 4.  Welcher Befehl fügt deinem Projekt eine Bibliothek hinzu?
> 5.  Was bewirkt `#[cfg(test)]`?
> 6.  *Aus [Kapitel 10](10-traits-and-generics.md):* Was ist ein Trait-Bound?
> 7.  *Aus [Kapitel 11](11-closures-and-iterators.md):* Was macht `.collect()`?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-12-modules-crates-tests)

> **Zusammenfassung.**
>
> - Ein Paket enthält Crates. Ein Crate ist ein Baum aus Modulen. Pfade benutzen `::`.
> - Elemente sind privat, bis du `pub` schreibst. `use` kürzt Pfade ab.
> - `mod name;` lädt ein Modul aus `name.rs`.
> - `cargo add` fügt eine Bibliothek hinzu. `Cargo.lock` hält die genauen Versionen fest.
> - `#[test]` und `assert_eq!` schreiben einen Test. `cargo test` führt alle aus.
