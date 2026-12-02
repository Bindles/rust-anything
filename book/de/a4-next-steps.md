<!-- i18n: source=8bdb175a status=draft -->

# Wie es weitergeht

<div class="lede">

Du hast den Kern von Rust gelernt. Diese Seite listet auf, was wir mit Absicht weggelassen haben, in
der Reihenfolge, in der die meisten darauf stoßen, und wo du jeden Teil lernen kannst.

</div>

## Was dieses Buch weggelassen hat

| Thema                                   | Was es ist                                                                                     | Wann du es brauchst                                                      |
|-----------------------------------------|------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------|
| **Lebensdauern im Detail**              | Strukturen, die Referenzen halten, und mehr als ein `'a`.                                      | Wenn eine Struktur etwas ausleihen soll, statt es zu besitzen.           |
| **Smart Pointer (intelligente Zeiger)** | `Box<T>`, `Rc<T>`, `RefCell<T>`: zusätzliche Wege, Werte zu besitzen und zu teilen.            | Für Bäume, Graphen und gemeinsam genutzten Zustand.                      |
| **Trait-Objekte**                       | `Box<dyn Trait>`: den Typ erst zur Laufzeit wählen.                                            | Eine Liste verschiedener Typen, die ein Trait teilen.                    |
| **Threads**                             | `std::thread`, Channels, `Arc`, `Mutex`.                                                       | Mehrere Dinge gleichzeitig auf einer Maschine tun.                       |
| **Async**                               | `async` / `await` und eine Async-Runtime wie Tokio.                                            | Netzwerkserver und viele wartende Aufgaben.                              |
| **Selbst geschriebene Makros**          | `macro_rules!` und prozedurale Makros.                                                         | Wiederholten Code entfernen, den Funktionen nicht entfernen können.      |
| **`unsafe`**                            | Code, bei dem *du* versprichst, was der Compiler nicht prüfen kann.                            | Der Austausch mit C-Bibliotheken und seltene Arbeit auf niedriger Ebene. |
| **Bibliotheken für Fehler**             | `thiserror`, `anyhow`.                                                                         | Größere Programme mit vielen Arten von Fehlern.                          |
| **Nützliche Crates**                    | `serde` (Daten lesen und schreiben), `clap` (Befehlszeilenoptionen), `reqwest` (HTTP), `rand`. | Die meisten echten Projekte.                                             |

Für keines davon brauchst du mehr als das, was du jetzt weißt, um *anzufangen*. Es sind die üblichen
nächsten Themen, und du kannst sie in der Reihenfolge angehen, die deine Projekte verlangen.

## Eine bestehende App nach Rust bringen

Wenn du schon eine App in TypeScript, JavaScript, Python, C, Go, Ruby oder Java hast und sie nach
Rust bringen willst, dafür ist [Rust Anything](https://rustanything.ai) da. Es plant, welche Teile
du zuerst portierst, zeichnet auf, was das Original tut, und prüft, dass jeder Rust-Teil dieselben
Antworten gibt, bevor du auf ihn umschaltest. Dieses Buch bringt dir die Sprache bei. Rust Anything
hilft dir, sie auf eine echte Code-Basis anzuwenden. Der Artikel, den wir in *Zuerst lesen*
erwähnen, beschreibt dieselbe Idee in viel größerem Maßstab: das Alte und das Neue nebeneinander
halten und beweisen, dass sie übereinstimmen.

## Bücher und Kurse

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, das offizielle Buch, oft
  einfach „das Buch“ genannt. Wir haben beim Schreiben den offiziellen Text gelesen, und er
  behandelt Lebensdauern, Smart Pointer und Threads ausführlich.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. Dasselbe Buch mit
  interaktiven Quizfragen und zusätzlichen Diagrammen zum Besitz. Die Forschung dahinter ist in
  [Anhang E](a5-about.md) beschrieben. (Wir konnten diese Seite beim Schreiben nicht öffnen, deshalb
  verlinken wir sie, ohne sie gelesen zu haben.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Kurze, ausführbare Beispiele
  für jede Funktion der Sprache.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Kleine kaputte Programme, die du
  reparierst, eine hervorragende Übung, um Compiler-Fehler zu lesen.
- **[Die Dokumentation der Standardbibliothek](https://doc.rust-lang.org/std/)**. Lerne früh, sie zu
  lesen. Jeder Typ und jede Methode steht dort, mit Beispielen.
- **[docs.rs](https://docs.rs)**. Die Dokumentation für jedes Crate auf crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Alles über `Cargo.toml` und die Befehle.
- **[The Rust Playground](https://play.rust-lang.org)**. Führe ein Stück Code im Browser aus, ohne
  etwas zu installieren.

## Projektideen

Baue jede Woche etwas Kleines. Ein Projekt ist der beste Lehrer, und jedes davon braucht nur das,
was du schon kennst:

1.  **Eine To-do-Liste**, die Aufgaben in einer Datei speichert. (Strukturen, `Vec`, Dateien,
    `Result`.)
2.  **Ein Einheitenumrechner** mit mehreren Einheiten. (Enums, `match`, Funktionen.)
3.  **Ein Ratespiel**, das eine Zahl auswählt. (Ein Crate für Zufallszahlen, Schleifen, Eingabe.)
4.  **Eine Log-Zusammenfassung**, die Fehlerzeilen nach Art zählt. (`HashMap`, Iteratoren, Dateien.)
5.  **Eine winzige Bank** mit Konten und Überweisungen. (Strukturen, `Result`, Tests.)

## Wege, weiterzulernen

- **Lies den Rust-Code anderer.** Suche dir auf [docs.rs](https://docs.rs) ein kleines Crate aus,
  klicke auf *source* und lies.
- **Führe immer `cargo clippy` aus.** Seine Vorschläge bringen dir die gängigen Muster bei.
- **Lies [Kapitel 4](04-ownership.md) und [5](05-borrowing.md) in einem Monat noch einmal.** Du
  wirst überrascht sein, wie viel klarer sie sind.
- **Schreibe zuerst die Tests** für Fehler, die du findest.
- **Bitte mit einem kleinen Beispiel um Hilfe.** Kürze dein Problem, bis nur noch der
  Compiler-Fehler übrig ist ([Anhang A](a1-reading-errors.md)), und poste ihn dann mit der
  vollständigen Meldung.

Du musst nicht alles wissen, um nützliches Rust zu schreiben. Du musst den Fehler lesen können, und
das kannst du jetzt.
