<!-- i18n: source=5a18260a status=draft -->

# Enums, Option und match

<div class="lede">

Eine Struktur sagt: „Ein Wert hat *dies und dies und dies*.“ Ein Enum sagt: „Ein Wert ist *dies oder
das oder jenes*.“ Zusammen mit `match` sind Enums Rusts Antwort auf das, was andere Sprachen `null`,
Flags und Kommentaren überlassen.

</div>

> **Das lernst du.**
>
> - Wie du ein Enum definierst, mit und ohne Daten im Inneren.
> - Wie `match` eine Aktion auswählt und warum es jeden Fall abdecken muss.
> - Was `Option` ist und wie Rust `null` vermeidet.
> - Wie `if let` einen einzelnen Fall behandelt.

## Zwischen Arten wählen

Manche Werte gibt es in einigen klar getrennten Arten. Eine Ampel ist rot, gelb oder grün. Eine
Münze ist ein Penny, ein Nickel, ein Dime oder ein Quarter. Ein **Enum** (eine Aufzählung, *enum*,
kurz für *enumeration*) listet die Arten auf. Jede Art heißt **Variante** (*variant*).

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Ausgabe**

``` text
stop
slow down
go
```

Eine Variante schreibst du mit dem Namen des Enums und `::`, zum Beispiel `Light::Red`. Ein Wert vom
Typ `Light` ist genau eine der drei Varianten, nie zwei und nie etwas anderes.

## match

`match` vergleicht einen Wert von oben nach unten mit einer Liste von **Mustern** (*patterns*). Das
erste Muster, das passt, führt seinen Code aus (Abbildung 11). Jede Zeile heißt *Zweig* (*arm*): ein
Muster, `=>` und ein Ausdruck. Auch ein `match` ist ein Ausdruck und liefert deshalb einen Wert.

<figure>
<img src="figures/match.svg"
alt="Abbildung 11. So wählt match aus. Es prüft den Wert von oben nach unten gegen jedes Muster, und das erste passende gewinnt. Fehlt ein Fall, lässt sich der Code nicht bauen." />
<figcaption aria-hidden="true"><strong>Abbildung 11.</strong> So wählt match aus. Es prüft den Wert
von oben nach unten gegen jedes Muster, und das erste passende gewinnt. Fehlt ein Fall, lässt sich
der Code nicht bauen.</figcaption>
</figure>

### match muss jeden Fall abdecken

> **Erst raten.**
>
> Dieses `match` hat keinen Zweig für `Dime`. Was, glaubst du, macht der Compiler?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**Das sagt der Compiler**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

Das Programm wird abgelehnt. Ein `match` muss **vollständig** (*exhaustive*) sein: Jeder mögliche
Wert braucht einen Zweig. Das ist ein Geschenk. Wenn du einem Enum später eine neue Variante
hinzufügst, zeigt dir der Compiler jedes `match` im Programm, das nun eine Lücke hat (es sei denn,
es endet mit einem `_`-Zweig, der das Problem versteckt). Du kannst keines vergessen.

Für „alles andere“ benutzt du das Muster `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Ausgabe**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Hier kommen mehrere neue Muster vor: `1 | 2 | 3` bedeutet „1 oder 2 oder 3“, `4..=10` ist ein
Bereich, und `x if x % 2 == 0` bindet den Wert an `x` und fügt eine Bedingung hinzu (einen *Guard*,
eine Zusatzbedingung). `_` passt auf alles.

## Varianten mit Daten

Die eigentliche Stärke: Eine Variante kann Werte enthalten. Jede Variante darf etwas anderes
enthalten.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Ausgabe**

``` text
saying: hello
moving by 3,-1
bye
```

Im Zweig `Command::Say(text)` *packt* das Muster die Daten *aus* und gibt ihnen einen Namen. An den
Text kommst du nur heran, wenn der Wert tatsächlich ein `Say` ist. In vielen Sprachen würdest du
eine Klassenhierarchie nehmen oder eine Struktur mit einem „Art“-Feld und weiteren Feldern, die nur
für manche Arten sinnvoll sind. Hier sorgt der Compiler dafür, dass du nie das falsche Feld liest.

Auch Enums können Methoden haben, in einem `impl`-Block, genau wie Strukturen.

## Option: das Ende von null

Viele Sprachen kennen einen besonderen Wert, `null`, `None` oder `nil`, den jede Variable heimlich
enthalten kann. Ihn aus Versehen zu benutzen, ist eine berüchtigte Absturzursache. Rust hat kein
`null`. Stattdessen definiert die Standardbibliothek ein Enum für die Idee „Es gibt vielleicht einen
Wert, vielleicht auch nicht“:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` steht für einen beliebigen Typ. Eine `Option<i32>` ist entweder `Some(5)`, eine Kiste mit einer
Zahl darin, oder `None`, eine leere Kiste (Abbildung 12). Du musst nicht `Option::` davorschreiben:
`Some` und `None` sind überall verfügbar.

<figure>
<img src="figures/option.svg"
alt="Abbildung 12. Option ist eine Kiste, die leer sein kann. Rust zwingt dich, beide Fälle zu behandeln, bevor du hineinschaust." />
<figcaption aria-hidden="true"><strong>Abbildung 12.</strong> Option ist eine Kiste, die leer sein
kann. Rust zwingt dich, beide Fälle zu behandeln, bevor du hineinschaust.</figcaption>
</figure>

Eine Funktion, die vielleicht keine Antwort findet, gibt eine `Option` zurück:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Ausgabe**

``` text
found 4
no even number
```

Wer die Funktion aufruft, **muss** `None` behandeln, denn `match` ist vollständig. Und du kannst
eine `Option<i32>` nicht so benutzen, als wäre sie ein `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Das sagt der Compiler**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Das ist der ganze Trick. Der Fall „könnte fehlen“ ist Teil des Typs, also musst du dich darum
kümmern, bevor du den Wert benutzen kannst. Ein `String` kann in Rust nie null sein. Wenn etwas
fehlen darf, sagt sein Typ `Option<String>`, und der Compiler nimmt dich beim Wort.

> **Kommst du aus einer anderen Sprache?.**
>
> - **JavaScript, Python, Java, C#:** Dort kann jede Objektvariable `null` oder `None` sein, und du
>   merkst es, wenn das Programm abstürzt. In Rust kann nur eine `Option` leer sein, und der
>   Compiler prüft jede Verwendung.
> - **C und C++:** Stelle dir `Option<&T>` als einen Zeiger vor, der entweder gültig oder null ist,
>   wobei der Compiler die Prüfung auf null erzwingt.

## Abkürzungen für Option

Für jede `Option` ein vollständiges `match` zu schreiben, wird lang. Drei Abkürzungen decken die
meisten Fälle ab.

**`if let`** führt Code für ein einziges Muster aus und ignoriert den Rest:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Ausgabe**

``` text
hello, Ada
```

**`unwrap_or`** liefert einen Standardwert, wenn die Kiste leer ist:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Ausgabe**

``` text
best = 90
best = 0
```

**`unwrap` und `expect`** holen den Wert heraus und **bringen das Programm zum Absturz**, wenn die
Kiste leer ist. Für schnelle Experimente sind sie in Ordnung, oder wenn du sicher bist, dass der
Wert da ist. Benutze sie nicht für Werte, die von außen kommen. Was du stattdessen nimmst, zeigt
[Kapitel 9](09-errors.md).

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm gibt für `Red` den Text `stop` aus und für alles andere `go`. Bring die Zeilen in
> die richtige Reihenfolge.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Füge dem ersten Beispiel die Variante `Light::Flashing` hinzu und lies den Fehler. Auf welche
>     Zeile zeigt er?
> 2.  Füge im Beispiel mit `Command` eine Variante `Shout(String)` hinzu und sieh, an wie vielen
>     Stellen dich der Compiler zwingt, etwas anzupassen.
> 3.  Benutze `if let Some(n) = first_even(&[2, 4])`, um `n` auszugeben.
> 4.  Probiere `.unwrap()` auf `first_even(&[1, 3])` und lies die Panic-Meldung.

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe ein Enum `Shape` mit den Varianten `Circle(f64)` (ein Radius), `Rect { w: f64, h: f64 }`
> und `Square(f64)`. Füge eine Methode `area(&self) -> f64` hinzu, die `match` benutzt. Für den
> Kreis nimm `std::f64::consts::PI * r * r`.
>
> Schreibe dann `fn largest_area(shapes: &[Shape]) -> Option<f64>`, die die größte Fläche
> zurückgibt, oder `None` bei einer leeren Liste.

## Teste dich

> **Teste dich.**
>
> 1.  Was bedeutet es, dass `match` *vollständig* ist? Wozu ist das gut?
> 2.  Was ist der Unterschied zwischen `Some(5)` und `None`?
> 3.  Warum kannst du eine `Option<i32>` nicht zu einem `i32` addieren?
> 4.  Wann würdest du `if let` statt `match` wählen?
> 5.  Was bedeutet `_` in einem Muster?
> 6.  *Aus [Kapitel 6](06-structs-and-methods.md):* Was ist der Unterschied zwischen `&self` und
>     `&mut self`?
> 7.  *Aus [Kapitel 5](05-borrowing.md):* Wie viele `&mut`-Referenzen auf einen Wert können
>     gleichzeitig leben?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-07-enums-and-match)

> **Zusammenfassung.**
>
> - Ein Enum ist ein Wert, der eine von mehreren Varianten ist, und eine Variante kann Daten tragen.
> - `match` vergleicht einen Wert mit Mustern und muss jeden Fall abdecken.
> - `Option<T>` ist `Some(value)` oder `None`. In Rust gibt es kein `null`.
> - `if let` behandelt einen Fall. `unwrap_or` liefert einen Standardwert. `unwrap` stürzt bei
>   `None` ab.
