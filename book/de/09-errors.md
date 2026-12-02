<!-- i18n: source=ea6859c1 status=draft -->

# Fehler behandeln

<div class="lede">

Es geht immer etwas schief: Eine Datei fehlt, jemand tippt „forty“, wo eine Zahl stehen sollte, ein
Netzwerkaufruf scheitert. Rust macht solche Fälle zum Teil des Typs einer Funktion, sodass du sie
nicht vergessen kannst. Dieses Kapitel zeigt, wie das geht.

</div>

> **Das lernst du.**
>
> - Der Unterschied zwischen einem Fehler im Programm (einer Panic) und einem erwarteten Misserfolg
>   (einem `Result`).
> - Wie `Result<T, E>` funktioniert und wie du es mit `match` behandelst.
> - Wie der Operator `?` einen Fehler an den Aufrufer weiterreicht.
> - Wann `unwrap` und `expect` in Ordnung sind.

## Zwei Arten des Scheiterns

Rust teilt Misserfolge in zwei Gruppen ein.

- **Fehler im Programm.** Das Programm ist in einem Zustand, der unmöglich sein sollte: ein Index
  hinter dem Ende, ein Wert, der eigentlich da sein sollte. Die richtige Reaktion ist, laut
  anzuhalten. Rust nennt das eine **Panic**.
- **Erwartete Misserfolge.** Eine Datei existiert vielleicht nicht. Eine Eingabe ist vielleicht
  keine Zahl. Das ist normal, und das Programm soll entscheiden, was dann passiert. Rust gibt sie
  als **`Result`** zurück.

Panics kennst du schon: `v[99]` bei einer kurzen Liste. Du kannst auch selbst eine auslösen, mit
`panic!("message")` oder indem du `unwrap` auf etwas aufrufst, das fehlgeschlagen ist:

> **Erst raten.**
>
> `"forty"` ist keine Zahl. Was, glaubst du, macht `parse`, und was macht `unwrap` mit dem Ergebnis?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Das sagt das Programm**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Eine Panic gibt die Stelle und den Grund aus, und das Programm endet mit einem Exit-Code, der nicht
null ist. Das ist in Ordnung, wenn es ein Fehler im Programm ist. Es ist nicht in Ordnung bei etwas,
das ein Benutzer durch Tippen auslösen kann. Deshalb ist der nächste Abschnitt wichtig.

## Result: Erfolg oder Misserfolg als Wert

`parse` rät nicht. Es gibt ein `Result` zurück, ein Enum (eine Aufzählung) aus der
Standardbibliothek:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` enthält den erfolgreichen Wert vom Typ `T`. `Err(error)` enthält den Fehler vom Typ `E`.
Das ist dieselbe Idee wie `Option` in [Kapitel 7](07-enums-and-match.md), nur mit einem Grund für
den Misserfolg. Mit `match` behandelst du beide Fälle:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Ausgabe**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` sagt `parse`, welchen Typ es erzeugen soll. Das kleine `::<i32>` heißt Turbofish
(„Turbofisch“). Du schreibst es, wenn Rust den Typ nicht selbst herausfinden kann.

## Result aus eigenen Funktionen zurückgeben

Wenn deine eigene Funktion scheitern kann, gib ein `Result` zurück. Hier ist der Fehler ein
einfacher `String`, was für ein erstes Programm genügt:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Ausgabe**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

Die Signatur `Result<u32, String>` ist ein Versprechen an jeden Aufrufer: *Du bekommst ein Alter,
oder du bekommst eine Meldung, die erklärt, warum nicht.* Ein Aufrufer kann das Alter nicht
benutzen, ohne sich vorher um den Fall `Err` zu kümmern.

## Der Operator ?

Wenn eine Funktion mehrere Dinge aufruft, die scheitern können, wird es unübersichtlich, jedes
einzelne mit `match` zu behandeln. Der Operator `?` erledigt das Übliche für dich: Ist der Wert
`Ok`, nimmt er den Wert heraus und macht weiter. Ist er `Err`, **gibt er diesen Fehler sofort aus
der aktuellen Funktion zurück** (Abbildung 14).

<figure>
<img src="figures/result.svg"
alt="Abbildung 14. Drei Schritte, von denen jeder scheitern kann. An jedem ? bleibt das Programm entweder auf der Ok-Spur oder wechselt auf die Err-Spur und überspringt den Rest." />
<figcaption aria-hidden="true"><strong>Abbildung 14.</strong> Drei Schritte, von denen jeder
scheitern kann. An jedem ? bleibt das Programm entweder auf der Ok-Spur oder wechselt auf die
Err-Spur und überspringt den Rest.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Ausgabe**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

Die Zeile `part.trim().parse()?` ist der springende Punkt. Bei einer ungültigen Zahl hält
`sum_numbers` genau in diesem Moment an und gibt den Fehler an seinen Aufrufer weiter. Es gibt kein
`match`, und der Fehler lässt sich nicht übergehen. Das `?` steht kurz für „oder gib den Fehler
zurück“. Außerdem wandelt es den Fehler in den Fehlertyp der Funktion um. Deshalb kann
`Box<dyn Error>` jeden Standardfehler aufnehmen.

Du kannst `?` nur in einer Funktion benutzen, die selbst ein `Result` (oder eine `Option`)
zurückgibt. `main` gibt standardmäßig nichts zurück, also schlägt das hier fehl:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Das sagt der Compiler**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Die vollständige Compiler-Meldung schlägt auch die Lösung vor: Ändere `main` so, dass es ein
`Result` zurückgibt. Der übliche Typ für Einsteiger ist `Result<(), Box<dyn Error>>`. Lies ihn so:
„nichts bei Erfolg, oder *irgendeine Art von Fehler* bei Misserfolg“. `Box<dyn Error>` ist eine Box,
die jeden Fehlertyp aufnehmen kann, deshalb funktioniert `?` mit allen.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Das sagt das Programm**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Gibt `main` ein `Err` zurück, gibt das Programm es aus und beendet sich mit einem Fehler-Code. Wenn
alles klappt, endet `main` mit `Ok(())`: Das `()` bedeutet „nichts zurückzugeben“, und `Ok` verpackt
es. Dieses Muster ist die Grundlage des Projekts in [Kapitel 13](13-project-wordfreq.md).

## Aus einer Option ein Result machen

Manchmal hast du eine `Option` und willst einen Fehler mit Begründung. Das erledigt `ok_or`:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Ausgabe**

``` text
Ok("hello")
Err("the text is empty")
```

## Eingaben lesen

Ein echtes Programm bekommt seinen Text vom Benutzer. Dieses hier liest eine Zeile und versucht, sie
in eine Zahl umzuwandeln. Du kannst es nicht als Teil dieses Buches ausführen lassen, weil es auf
dich wartet, aber du kannst es selbst mit `cargo run` starten:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

Auch `read_line` gibt ein `Result` zurück, denn Lesen kann scheitern. Hier benutzen wir `expect`,
das mit unserer Meldung abstürzt. Für ein winziges Programm ist das akzeptabel. Ein Werkzeug, auf
das Menschen sich verlassen, würde `?` verwenden. Die Zeile `read_line(&mut input)` verleiht unseren
`String` als `&mut`, und `read_line` hängt den eingetippten Text daran an (wieder [Kapitel
5](05-borrowing.md)).

## Wann ist unwrap in Ordnung?

`unwrap()` und `expect("why this cannot fail")` machen aus einem Fehler eine Panic. Benutze sie:

- **in Beispielen und schnellen Experimenten**, wo ein Absturz nicht schlimm ist,
- **in Tests**, wo eine Panic die Art ist, wie ein Test fehlschlägt,
- **wenn du weißt, dass der Misserfolg unmöglich ist**, zum Beispiel beim Parsen eines Literals, das
  du gerade selbst geschrieben hast: `"42".parse::<i32>().unwrap()`.

Wenn du `expect` benutzt, schreibe den *Grund*, warum der Aufruf funktionieren sollte. Scheitert er,
erfährst du, was beim Schreiben des Codes angenommen wurde:

``` text
the list should not be empty
```

Benutze sie nicht für alles, was ein Benutzer, eine Datei oder ein Netzwerk falsch machen kann. Gib
dafür ein `Result` zurück und verwende `?`.

> **Kommst du aus einer anderen Sprache?.**
>
> - **JavaScript, Python, Java, C#:** Ausnahmen (*exceptions*) fliegen durch den Call-Stack nach
>   oben, und in Python, JavaScript und C# warnt dich die Signatur der Funktion nicht. (Javas
>   geprüfte Ausnahmen tun es, aber nur einige davon.) In Rust steht die Möglichkeit des Scheiterns
>   im Rückgabetyp, und `?` ist eine sichtbare Möglichkeit aus einem einzigen Zeichen, sie
>   weiterzureichen.
> - **Go:** `Result` und `?` sind dieselbe Idee wie `val, err := ...; if err != nil { return err }`,
>   nur dass die Prüfung im Typ eingebaut ist.
> - **C:** Schluss mit Rückgabecodes wie `-1`, die niemand prüft. Ein `Result`, das ignoriert wird,
>   löst eine Compiler-Warnung aus.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Diese Funktion liest eine Zahl aus Text und verdoppelt sie, oder sie gibt den Parse-Fehler zurück.
> Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Füge in `parse_age` eine zweite Regel hinzu: Ein Alter unter 1 ist ebenfalls ein Fehler.
> 2.  Füge in `sum_numbers` eine Zahl hinzu, die für einen `i32` zu groß ist, etwa `99999999999`,
>     und lies den Fehler. Ist er von derselben Art wie `InvalidDigit`?
> 3.  Ersetze in `sum_numbers` das `?` durch `.unwrap()` und rufe die Funktion mit `"1, x"` auf. Was
>     ändert sich?
> 4.  Lass `main` ein `Result<(), Box<dyn Error>>` zurückgeben und benutze `?` bei einem der
>     Aufrufe.

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe `fn divide(a: f64, b: f64) -> Result<f64, String>`, die einen Fehler zurückgibt, wenn `b`
> null ist. Rufe sie mit ein paar Paaren auf und gib jeweils die Antwort oder die Meldung aus.
>
> Schreibe dann `fn average(numbers: &[f64]) -> Result<f64, String>`, die bei einem leeren Slice
> einen Fehler zurückgibt und sonst den Durchschnitt. Tipp: `numbers.iter().sum::<f64>()`.

## Teste dich

> **Teste dich.**
>
> 1.  Was ist der Unterschied zwischen einer Panic und einem `Result`? Nenne je ein Beispiel.
> 2.  Welche zwei Varianten hat `Result<T, E>`?
> 3.  Was macht `?` bei einem `Err`? Und bei einem `Ok`?
> 4.  Warum lässt sich `?` in einer `main` nicht kompilieren, die nichts zurückgibt?
> 5.  Nenne eine Stelle, an der `unwrap` in Ordnung ist, und eine, an der nicht.
> 6.  *Aus [Kapitel 7](07-enums-and-match.md):* Was ist der Unterschied zwischen `Option` und
>     `Result`?
> 7.  *Aus [Kapitel 8](08-collections.md):* Was gibt `v.get(99)` bei einer kurzen Liste zurück?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-09-errors)

> **Zusammenfassung.**
>
> - Eine Panic ist für Fehler im Programm. Ein `Result<T, E>` ist für Misserfolge, mit denen du
>   rechnest.
> - `match` behandelt `Ok` und `Err`. `?` reicht ein `Err` an den Aufrufer weiter und packt ein `Ok`
>   aus.
> - Eine Funktion, die `?` benutzt, muss selbst ein `Result` zurückgeben. Für `main` nimm
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` und `expect` lösen eine Panic aus. Hebe sie dir für Tests, Experimente und unmögliche
>   Fälle auf.
