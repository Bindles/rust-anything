<!-- i18n: source=ab0214e4 status=draft -->

# Projekt: ein Wortzähler

<div class="lede">

Du kennst jetzt genug Rust, um ein echtes Werkzeug zu bauen. In diesem Kapitel schreiben wir
`wordfreq`: ein Befehlszeilenprogramm, das eine Textdatei liest und ihre häufigsten Wörter ausgibt.
Wir bauen es in kleinen Schritten, testen es und benutzen fast jede Idee aus dem Buch.

</div>

> **Das lernst du.**
>
> - Wie du ein Programm in kleine, testbare Teile planst.
> - Wie du `HashMap`, `Vec`, Closures, `Result` und `?` in einem Programm kombinierst.
> - Wie du Befehlszeilenargumente, Dateien und die Standardeingabe liest.
> - Wie du die Logik getrennt von Eingabe und Ausgabe testest.

## Was wir bauen

**Terminal**

``` bash
wordfreq story.txt 3
```

**Ausgabe**

``` text
   8  the
   4  fox
   3  was
```

Das erste Argument ist eine Datei, das zweite gibt an, wie viele Wörter angezeigt werden. Gibst du
keine Datei an, liest das Programm von der Standardeingabe, sodass es auch in einer Pipe
funktioniert. Gibst du keine Anzahl an, zeigt es fünf.

Bevor du Code schreibst, teile die Aufgabe in Teile auf. Das ist die wichtigste Gewohnheit beim
Programmieren:

1.  **Die Wörter zählen**, die in einem Text vorkommen. Dafür braucht es keine Dateien, also ist es
    leicht zu testen.
2.  **Die Spitzenreiter auswählen**, also die paar häufigsten aus den Zählungen.
3.  **Den Text holen**, aus einer Datei oder von der Standardeingabe.
4.  **Das Ergebnis ausgeben** und Fehler melden.

Die ersten beiden Teile sind reine Logik: Text rein, Daten raus. Die anderen berühren die Außenwelt.
Wir halten sie getrennt, damit sich die Logik ganz ohne Dateien testen lässt.

## Schritt 1: die Wörter zählen

Lege ein Projekt an:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Öffne `src/main.rs`. Wir brauchen eine Funktion, die Text entgegennimmt und eine Map von jedem Wort
auf seine Anzahl zurückgibt. Was soll als Wort gelten? Halte es einfach: An Leerraum trennen,
Satzzeichen an beiden Enden entfernen und die Groß- und Kleinschreibung ignorieren. So sind `The`,
`the,` und `THE!` alle `the`.

> **Erst raten.**
>
> Denke nach, bevor du den Code liest: Welche Sammlung aus [Kapitel 8](08-collections.md) passt zu
> „zähle, wie oft jedes Ding vorkommt“? Welche Methode davon haben wir für dieselbe Aufgabe benutzt?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Ausgabe**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Lies den Schleifenrumpf wie eine Geschichte:

- `raw` ist ein Stück Text wie `"HAT."`. Es ist ein `&str`, der von `text` ausgeliehen ist, also
  wird noch nichts kopiert.
- `trim_matches(...)` entfernt Zeichen an beiden Enden. Die Closure `|c: char| !c.is_alphanumeric()`
  ist für jedes Zeichen wahr, das weder Buchstabe noch Ziffer ist, etwa ein Satzzeichen ([Kapitel
  11](11-closures-and-iterators.md)).
- `.to_lowercase()` erzeugt einen neuen `String`, den wir besitzen. Wir müssen ihn besitzen, weil
  die Map ihn speichern wird.
- `if word.is_empty() { continue; }` überspringt ein „Wort“, das nur aus Satzzeichen bestand, etwa
  `...`.
- `*counts.entry(word).or_insert(0) += 1;` ist die Zählzeile aus [Kapitel 8](08-collections.md).
  Hier wird `word` in die Map **verschoben**. Nach dieser Zeile gehört es nicht mehr uns ([Kapitel
  4](04-ownership.md)).

Beachte, dass die Funktion `&str` nimmt und nicht `String`. Sie liest den Text nur, also leiht sie
ihn aus ([Kapitel 5](05-borrowing.md)). Aufrufer können ein Literal übergeben, einen mit `&`
ausgeliehenen `String` oder einen Teil davon.

## Schritt 2: die Spitzenreiter auswählen

Eine `HashMap` hat keine Reihenfolge, also machen wir daraus einen `Vec` aus Paaren und sortieren
den. Wir wollen die größte Anzahl zuerst und bei gleicher Anzahl die Wörter von A bis Z, damit die
Ausgabe immer dieselbe ist.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Ausgabe**

``` text
   3  b
   2  a
```

Die neue Funktion ist `top_n`. Sehen wir uns ihre Teile an.

- `counts: HashMap<...>` nimmt die Map **als Wert** entgegen. Diese Funktion ist die letzte, die die
  Map benutzt, also übernimmt sie den Besitz, und `into_iter()` verschiebt die Paare heraus, ohne
  sie zu kopieren.
- `.sort_by(|a, b| ...)` sortiert mit einer Closure. `b.1.cmp(&a.1)` vergleicht die Anzahlen mit `b`
  zuerst, was die Reihenfolge umkehrt, sodass die größte Anzahl zuerst kommt. `.then(...)` kommt nur
  zum Zug, wenn die Anzahlen gleich sind, und vergleicht dann die Wörter, `a` vor `b`.
- `truncate(n)` kürzt die Liste auf höchstens `n` Elemente. Sind es weniger, tut es nichts.

Die Paare sind Tupel `(String, usize)`. Das `.0` ist das Wort und das `.1` die Anzahl ([Kapitel
2](02-values-and-variables.md)).

## Schritt 3: die Logik testen

Beide Funktionen sind rein, was Tests leicht macht. Wir fügen unten ein Test-Modul hinzu ([Kapitel
12](12-modules-crates-tests.md)). Jeder Test ruft eine Funktion mit einer kleinen Eingabe auf und
prüft die Antwort.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Ausgabe**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Alles grün. Der mittlere Test ist der interessante: Er prüft einen Fall, den man leicht vergisst,
nämlich eine Eingabe, die nur aus Satzzeichen besteht. Wenn du später einen Fehler findest, füge
zuerst so einen Test hinzu.

## Schritt 4: Dateien, Argumente und Fehler

Jetzt die Außenwelt. Wir müssen die Befehlszeilenargumente lesen, den Text aus einer Datei oder von
der Standardeingabe holen und Probleme höflich melden. Jedes davon kann scheitern, also geben wir
aus `main` ein `Result` zurück und benutzen `?` ([Kapitel 9](09-errors.md)).

Ersetze `main` durch diese Version:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Lies es langsam. Es benutzt viele Dinge, die du kennst.

- `env::args()` liefert einen Iterator über die Wörter der Befehlszeile. Das erste ist der Name des
  Programms selbst, also wirft `.skip(1)` es weg. `args.next()` holt das nächste als
  `Option<String>`: `Some`, wenn der Benutzer es eingegeben hat, `None`, wenn nicht.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` liest die optionale Anzahl. Hat der
  Benutzer etwas eingegeben, das keine Zahl ist, gibt `?` den Fehler aus `main` zurück. Hat er
  nichts eingegeben, ist der Standardwert 5.
- `match path { ... }` wählt, woher der Text kommt. `fs::read_to_string(path)?` liest eine ganze
  Datei in einen `String`, und `?` kümmert sich um eine fehlende Datei. Ohne Datei liest
  `io::read_to_string(io::stdin())?` alles, was über eine Pipe hereinkommt.
- Die `for`-Schleife gibt jedes Paar aus. `{count:>4}` richtet die Anzahl in vier Spalten
  rechtsbündig aus.
- `Ok(())` sagt: Alles hat funktioniert, und es gibt nichts zurückzugeben.

Füge oben die `use`-Zeilen hinzu, und hier ist das ganze Programm:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Die `///`-Kommentare sind *Dokumentationskommentare* (*doc comments*): Sie beschreiben das Element
darunter, und Werkzeuge können daraus eine Dokumentation erzeugen.

## Schritt 5: ausprobieren

Lege im Projektordner eine kleine Textdatei namens `story.txt` an:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Führe es jetzt mit einer Anzahl, ohne Anzahl und durch eine Pipe aus:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Ausgabe**

``` text
   8  the
   4  fox
   3  was
```

(Das `--` sagt `cargo`, dass alles, was folgt, zu *deinem* Programm gehört und nicht zu `cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Ausgabe**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Ausgabe**

``` text
   2  be
   2  to
   1  not
   1  or
```

Bei Gleichstand wird von A bis Z sortiert, also steht `be` vor `to` und `not` vor `or`. Das ist das
Verhalten, das wir getestet haben.

Sieh dir jetzt an, wie ein Fehler aussieht, bei einer ungültigen Anzahl und bei einer fehlenden
Datei:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Ausgabe**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Beide scheitern sauber, mit einer Meldung und einem Exit-Code ungleich null, und nichts löst eine
Panic aus. Die Meldungen sind nicht sehr freundlich, was eine gute erste Verbesserung ist, die du
selbst machen kannst (siehe *Bau es selbst* weiter unten).

## Der letzte Schliff

Zwei Werkzeuge sorgen dafür, dass dein Code aussieht wie der aller anderen. Führe sie aus, bevor du
ein Projekt teilst:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` formatiert deinen Code auf die Standardweise. `cargo clippy` ist ein Linter: Er liest
deinen Code und schlägt Verbesserungen vor, oft mit einer Erklärung. Das Programm in diesem Kapitel
besteht beides ohne eine einzige Meldung.

Wenn du ein schnelleres Programm zum Weitergeben möchtest, baue es im Release-Modus:

**Terminal**

``` bash
cargo build --release
```

Das Ergebnis liegt in `target/release/wordfreq`. Du kannst diese eine Datei auf einen anderen
Computer der gleichen Art kopieren (gleiches Betriebssystem und gleiche CPU), ohne dass dort Rust
installiert sein muss.

## Ein Blick zurück auf das, was du benutzt hast

Dieses kleine Programm hat einen großen Teil des Buches benutzt:

| Idee                                | Wo sie vorkam                                     | Kapitel |
|-------------------------------------|---------------------------------------------------|---------|
| Funktionen, `if`, `for`, `continue` | `count_words`                                     | 3       |
| Ausleihe mit `&str`                 | der Parameter `text`                              | 5       |
| Besitz und Moves                    | `word` in die Map verschoben, `counts` in `top_n` | 4       |
| Tupel                               | `(String, usize)`                                 | 2       |
| `HashMap`, `Vec`, `String`          | die Daten                                         | 8       |
| `Option` und `match`                | die Argumente                                     | 7       |
| `Result`, `?`, `Box<dyn Error>`     | `main`                                            | 9       |
| Closures, Sortieren                 | `trim_matches`, `sort_by`                         | 11      |
| `mod tests`, `assert_eq!`           | die Tests                                         | 12      |

## Bau es selbst

> **Bau es selbst.**
>
> Suche dir eine oder mehrere aus und mache sie nacheinander, mit einem Test-Lauf nach jeder.
>
> 1.  **Eine freundlichere Fehlermeldung.** Wenn die Datei nicht geöffnet werden kann, gib
>     `could not read 'missing.txt'` statt des rohen Fehlers aus. (Hinweis: Benutze `match` auf
>     `fs::read_to_string(&path)` und `std::process::exit(1)`, nachdem du mit `eprintln!` auf die
>     Standardfehlerausgabe geschrieben hast.)
> 2.  **Eine Mindestlänge.** Füge ein drittes Argument hinzu, die Mindestlänge eines Wortes, und
>     ignoriere kürzere Wörter. Schreibe zuerst einen Test.
> 3.  **Einen Prozentsatz anzeigen.** Gib für jedes Wort auch aus, wie viel Prozent aller Wörter es
>     ausmacht. Dafür brauchst du die Gesamtzahl.
> 4.  **Längste Wörter.** Füge eine Funktion `longest_words(counts, n)` und einen Test dafür hinzu.
> 5.  **Eine Struktur.** Ersetze die Tupel durch `struct WordCount { word: String, count: usize }`
>     mit `#[derive(Debug, PartialEq)]`. Passe die Tests an.

## Teste dich

> **Teste dich.**
>
> 1.  Warum ist `count_words` im Vergleich zu `main` eine gut testbare Funktion?
> 2.  Warum nimmt `count_words` einen `&str` und keinen `String`?
> 3.  Was macht `.then(...)` in der Closure von `sort_by`?
> 4.  Was bedeutet `Ok(())` am Ende von `main`?
> 5.  Was würde passieren, wenn der Benutzer eine Datei angibt, die nicht existiert? Welche Zeile
>     entscheidet das?
> 6.  *Aus [Kapitel 5](05-borrowing.md):* Was bedeutet es, dass eine Funktion einen Wert ausleiht?
> 7.  *Aus [Kapitel 4](04-ownership.md):* Kannst du `word` nach
>     `*counts.entry(word).or_insert(0) += 1;` noch benutzen? Warum oder warum nicht?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-13-project-wordfreq)

> **Zusammenfassung.**
>
> - Teile ein Programm in reine Logik (leicht zu testen) und Eingabe/Ausgabe (schlank gehalten).
> - Plane in kleinen Schritten und führe den Code nach jedem aus.
> - `main` kann `Result<(), Box<dyn Error>>` zurückgeben, damit `?` für Dateien und Zahlen
>   funktioniert.
> - Tests schützen die Logik. `cargo fmt` und `cargo clippy` halten den Code aufgeräumt.
> - Du kennst jetzt den Kern von Rust. Die Anhänge geben dir einen Wegweiser, einen Spickzettel, ein
>   Glossar und Vorschläge für die nächsten Schritte.
