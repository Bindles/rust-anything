<!-- i18n: source=768e7a61 status=draft -->

# Spickzettel

<div class="lede">

Alles aus dem Buch auf ein paar Seiten. Benutze ihn zum Nachschlagen. Er ersetzt die Kapitel nicht.

</div>

## Variablen und Typen

| Du willst                                          | Du schreibst                                             |
|----------------------------------------------------|----------------------------------------------------------|
| Eine feste Variable                                | `let x = 5;`                                             |
| Eine veränderliche Variable                        | `let mut x = 5;`                                         |
| Eine Konstante                                     | `const MAX: u32 = 100;`                                  |
| Eine neue Variable mit demselben Namen (Shadowing) | `let x = x + 1;`                                         |
| Einen ausdrücklichen Typ                           | `let x: i64 = 5;`                                        |
| Zwischen Zahlen umwandeln                          | `x as f64`                                               |
| Ganzzahlen                                         | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Gleitkommazahlen                                   | `f32 f64`                                                |
| Weitere                                            | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Ein Tupel und seine Teile                          | `let t = (1, "a");` `t.0` `t.1`                          |
| Ein Array mit drei Elementen, mit fünf Nullen      | `[1, 2, 3]`, `[0; 5]`                                    |

## Funktionen und Kontrollfluss

| Du willst                          | Du schreibst                                           |
|------------------------------------|--------------------------------------------------------|
| Eine Funktion                      | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Vorzeitig zurückkehren             | `return x;`                                            |
| If / else                          | `if a > b { ... } else if a == b { ... } else { ... }` |
| If als Wert                        | `let v = if ok { 1 } else { 2 };`                      |
| Endlos wiederholen, mit einem Wert | `let r = loop { break 5; };`                           |
| While                              | `while n > 0 { n -= 1; }`                              |
| For über einen Bereich             | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For über eine Liste                | `for x in &list { }`, `for x in &mut list { }`         |
| Rückwärts                          | `for i in (0..5).rev() { }`                            |
| Einen Kommentar                    | `// text`                                              |

## Besitz und Ausleihe

| Regel                  | In Worten                                                                                     |
|------------------------|-----------------------------------------------------------------------------------------------|
| Besitzer               | Jeder Wert hat genau einen Besitzer.                                                          |
| Move                   | Wer einen Wert, den er besitzt, zuweist oder übergibt, verschiebt ihn. Der alte Name ist tot. |
| Verwerfen              | Wenn der Besitzer den Gültigkeitsbereich verlässt, wird der Wert verworfen.                   |
| Kopie                  | Zahlen, `bool`, `char` und Tupel aus ihnen werden kopiert, nicht verschoben.                  |
| Klon                   | `x.clone()` macht auf Wunsch eine echte Kopie.                                                |
| Geteilte Ausleihe      | `&x`. Viele erlaubt. Nur lesen.                                                               |
| Veränderliche Ausleihe | `&mut x`. Nur eine, und kein `&` daneben.                                                     |
| Eine Ausleihe dauert   | Von der Stelle, an der sie entsteht, bis zu ihrer letzten Benutzung.                          |
| Nichts hängt ins Leere | Eine Referenz kann nicht länger leben als der Wert, auf den sie zeigt.                        |

| Parameter        | Bedeutung                                                   |
|------------------|-------------------------------------------------------------|
| `s: String`      | Den Besitz übernehmen.                                      |
| `s: &str`        | Sich den Text ansehen. Nimm das für Text, den du nur liest. |
| `s: &mut String` | Ausleihen, um zu ändern.                                    |
| `xs: &[i32]`     | Sich eine Liste oder ein Array ansehen.                     |

## Strukturen, Enums und match

| Du willst                 | Du schreibst                                                               |
|---------------------------|----------------------------------------------------------------------------|
| Eine Struktur             | `struct P { x: i32, y: i32 }`                                              |
| Eine anlegen              | `let p = P { x: 1, y: 2 };`                                                |
| Eine Methode              | `impl P { fn len(&self) -> i32 { self.x } }`                               |
| Eine assoziierte Funktion | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, aufgerufen als `P::new()` |
| Zum Debuggen ausgeben     | `#[derive(Debug)]`, dann `{:?}` oder `{:#?}`                               |
| Ein Enum                  | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`               |
| Match                     | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`         |
| Match-Muster              | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                        |
| Nur ein Fall              | `if let Some(x) = opt { }`                                                 |

## Option und Result

| Du hast                                       | Du schreibst                                                 |
|-----------------------------------------------|--------------------------------------------------------------|
| Einen Wert, der fehlen kann                   | `Option<T>`: `Some(x)` oder `None`                           |
| Einen Standardwert, wenn er fehlt             | `opt.unwrap_or(0)`                                           |
| Ein Ergebnis, das scheitern kann              | `Result<T, E>`: `Ok(x)` oder `Err(e)`                        |
| Den Fehler nach oben weitergeben              | `let x = thing()?;` (die Funktion muss `Result` zurückgeben) |
| Text parsen                                   | `"42".parse::<i32>()`                                        |
| Option zu Result                              | `opt.ok_or("missing")`                                       |
| Einen Absturz (nur für Tests und Experimente) | `.unwrap()`, `.expect("why")`                                |
| Ein `main`, das scheitern kann                | `fn main() -> Result<(), Box<dyn std::error::Error>>`        |

## Sammlungen

| Du willst                        | Du schreibst                                                                 |
|----------------------------------|------------------------------------------------------------------------------|
| Eine Liste                       | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Sicherer Zugriff auf ein Element | `v.get(i)` gibt `Option<&T>` zurück                                          |
| Länge, letztes Element           | `v.len()`, `v.pop()`                                                         |
| Text                             | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Text zusammenbauen               | `format!("{a}-{b}")`                                                         |
| Die Zeichen eines Textes         | `s.chars()` (nie `s[0]`)                                                     |
| Eine Hash-Map                    | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Nachschlagen                     | `m.get(&k)` gibt `Option<&V>` zurück                                         |
| Mit einer Hash-Map zählen        | `*m.entry(k).or_insert(0) += 1;`                                             |
| Sortieren                        | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iteratoren und Closures

| Du willst                                                         | Du schreibst                                                           |
|-------------------------------------------------------------------|------------------------------------------------------------------------|
| Eine Closure                                                      | `\|x\| x * 2`                                                            |
| Durchlaufen per Ausleihe / per veränderlicher Ausleihe / per Wert | `.iter()` / `.iter_mut()` / `.into_iter()`                             |
| Umwandeln                                                         | `.map(\|x\| x * 2)`                                                      |
| Einige behalten                                                   | `.filter(\|x\| **x > 3)` (bei `.iter()` eine Referenz auf eine Referenz) |
| Einsammeln                                                        | `.collect::<Vec<_>>()`                                                 |
| Aufsummieren, zählen                                              | `.sum::<i32>()`, `.count()`                                            |
| Erster Treffer                                                    | `.find(\|x\| ...)` gibt `Option` zurück                                  |
| Irgendein / alle                                                  | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                       |
| Position und Element                                              | `.enumerate()`                                                         |
| Zwei Listen zusammen                                              | `a.iter().zip(b.iter())`                                               |

## Traits und generischer Code

| Du willst                   | Du schreibst                                               |
|-----------------------------|------------------------------------------------------------|
| Eine generische Funktion    | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Ein Trait                   | `trait Speak { fn speak(&self) -> String; }`               |
| Es implementieren           | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Jeden solchen Typ annehmen  | `fn f(x: &impl Speak)` oder `fn f<T: Speak>(x: &T)`        |
| Häufige Traits per derive   | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Ausgabe für Benutzer        | `impl std::fmt::Display for T { ... }`                     |
| Eine Lebensdauer-Annotation | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Ausgabe

| Format                              | Gibt aus                                                 |
|-------------------------------------|----------------------------------------------------------|
| `{}`                                | Normalen Text (braucht `Display`)                        |
| `{:?}` / `{:#?}`                    | Debug-Form / auf mehrere Zeilen verteilt                 |
| `{x}`                               | Die Variable `x`, direkt eingesetzt                      |
| `{:.2}`                             | Zwei Nachkommastellen                                    |
| `{:>6}` `{:<6}` `{:^6}`             | Rechts, links, zentriert in sechs Spalten                |
| `{:04}`                             | Mit Nullen auf vier Stellen aufgefüllt                   |
| `println!` / `print!` / `eprintln!` | Mit Zeilenumbruch / ohne / auf die Standardfehlerausgabe |

## Module und Cargo

| Du willst                            | Du schreibst oder führst aus                   |
|--------------------------------------|------------------------------------------------|
| Ein Modul                            | `mod garden { pub fn plant() {} }`             |
| Ein Modul in einer Datei             | `mod garden;` und den Code in `src/garden.rs`  |
| Kürzere Namen                        | `use garden::plant;`                           |
| Ein neues Projekt                    | `cargo new name`                               |
| Schnell prüfen / ausführen / testen  | `cargo check` / `cargo run` / `cargo test`     |
| Argumente an dein Programm übergeben | `cargo run -- arg1 arg2`                       |
| Release-Build                        | `cargo build --release`                        |
| Eine Bibliothek hinzufügen           | `cargo add name`                               |
| Formatieren / Linter                 | `cargo fmt` / `cargo clippy`                   |
| Einen Fehler erklären                | `rustc --explain E0382`                        |
| Einen Test                           | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
