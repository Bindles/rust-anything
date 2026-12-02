<!-- i18n: source=71eff349 status=draft -->

# Funktionen und Kontrollfluss

<div class="lede">

Jetzt kannst du Werte speichern. In diesem Kapitel geht es darum, etwas mit ihnen zu tun: Schritte
zu Funktionen zusammenfassen, mit `if` Entscheidungen treffen und Arbeit mit Schleifen wiederholen.
Außerdem lernst du die eine Idee kennen, die die meisten Neulinge überrascht: In Rust ist fast alles
ein Ausdruck.

</div>

> **Das lernst du.**
>
> - Wie du eine Funktion mit Parametern und einem Rückgabewert schreibst.
> - Der Unterschied zwischen einer Anweisung und einem Ausdruck.
> - `if`, `loop`, `while` und `for`.
> - Warum ein verirrtes Semikolon eine Funktion kaputt machen kann.

## Funktionen

Eine Funktion hast du schon geschrieben: `main`. Hier ist eine zweite.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Ausgabe**

``` text
2 + 3 = 5
```

Lies die erste Zeile in Teilen:

- `fn add` heißt „eine Funktion namens `add`“.
- `(a: i32, b: i32)` listet die *Parameter* auf. Jeder hat einen Namen und einen Typ. Rust verlangt
  hier immer, dass du die Typen hinschreibst.
- `-> i32` sagt, dass die Funktion einen `i32` *zurückgibt*.
- Der Rumpf ist `a + b`. Es gibt kein `return` und kein Semikolon. Das ist Absicht, und der nächste
  Abschnitt erklärt, warum.

Eine Funktion, die nichts zurückgibt, hat kein `->`. Das hast du bei `main` gesehen.

## Anweisungen und Ausdrücke

Rust kennt zwei Arten von Zeilen.

- Eine **Anweisung** (*statement*) tut etwas und gibt keinen Wert zurück. `let x = 5;` ist eine
  Anweisung.
- Ein **Ausdruck** (*expression*) berechnet einen Wert. `a + b` ist ein Ausdruck. `5` auch. Und ein
  Aufruf wie `add(2, 3)` ebenfalls.

Auch ein Block `{ ... }` ist ein Ausdruck. Sein Wert ist der Wert seiner letzten Zeile, **wenn diese
Zeile kein Semikolon hat**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Ausgabe**

``` text
y is 4
```

Der innere Block legt `x` an, und seine letzte Zeile `x + 1` hat kein Semikolon, also ist der Wert
des Blocks `4`. Dieser Wert landet in `y`. Ein Funktionsrumpf ist ein Block, deshalb ist der letzte
Ausdruck ohne Semikolon der Wert, den die Funktion zurückgibt. Darum hat `a + b` oben funktioniert.

### Die Semikolon-Falle

Ein Semikolon macht aus einem Ausdruck eine Anweisung, und eine Anweisung hat keinen Wert.

> **Erst raten.**
>
> Diese Version von `add_one` hat ein Semikolon hinter `x + 1`. Wird sie kompilieren? Was wird der
> Compiler sagen?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Das sagt der Compiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

Die Funktion hat einen `i32` versprochen und `()` zurückgegeben, Rusts Name für „nichts“. Der
Compiler zeigt auf das Semikolon und sagt dir, dass du es entfernen sollst. Das ist einer der
häufigsten Anfängerfehler, und jetzt erkennst du ihn auf den ersten Blick.

Du kannst eine Funktion auch mit `return` vorzeitig verlassen. Benutze es, wenn du mittendrin
aufhören willst:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Ausgabe**

``` text
negative
zero
positive
```

Ignoriere `&'static str` vorerst: Das ist der Typ von Text, der im Code zwischen Anführungszeichen
steht. Richtig lernst du ihn in den nächsten beiden Kapiteln kennen.

## Entscheidungen mit if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Ausgabe**

``` text
mild
```

Zwei Regeln unterscheiden sich von vielen anderen Sprachen:

1.  Um die Bedingung brauchst du keine runden Klammern.
2.  Die Bedingung muss ein `bool` sein. Rust behandelt eine Zahl nicht als wahr oder falsch.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Das sagt der Compiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Weil `if` ein Ausdruck ist, kann es einen Wert liefern. Jeder Zweig muss denselben Typ haben:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Ausgabe**

``` text
7 is odd
```

Das Zeichen `%` liefert den Rest einer Division. Ein `if`, das einen Wert liefert, erfüllt die
Aufgabe des ternären Operators `? :` anderer Sprachen. Es ist einfach ein gewöhnliches `if`.

## Arbeit wiederholen

Rust hat drei Schleifen.

**`loop`** wiederholt für immer, bis du `break` sagst. Du kannst `break` einen Wert mitgeben, und
dann ist auch die Schleife ein Ausdruck.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Ausgabe**

``` text
result is 40
```

`count += 1` ist die Kurzform von `count = count + 1`.

**`while`** wiederholt, solange eine Bedingung wahr ist.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Ausgabe**

``` text
3...
2...
1...
liftoff
```

**`for`** geht die Elemente von etwas durch. Es ist die Schleife, die du am häufigsten benutzen
wirst.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Ausgabe**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` ist ein Zahlenbereich (*range*): Er beginnt bei 1 und hört **vor** 4 auf. `1..=3` schließt
die letzte Zahl ein. `.rev()` geht rückwärts. Wenn du direkt über die Elemente selbst läufst, wie in
`for name in names`, kannst du dich beim Index nicht verzählen.

`continue` überspringt den Rest dieser Runde und geht zur nächsten. `break` verlässt die Schleife.

## Alles zusammen

Dieses Programm gibt eine Zahl aus oder, bei Zahlen, die durch 3 oder 5 teilbar sind, ein Wort. Es
benutzt eine Funktion, eine Schleife und eine `if`-Kette.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Ausgabe**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

Die Funktion gibt einen `String` zurück, ein Stück Text, das zur Laufzeit entstehen kann und seinen
Besitzer hat (*owned*). (`String::from("fizz")` erzeugt einen aus einem Literal in
Anführungszeichen.) Warum es zwei Arten von Text gibt, erklären wir in [Kapitel 4](04-ownership.md).
Achte vorerst nur darauf, dass jeder Zweig des `if` einen `String` liefert und keiner mit einem
Semikolon endet.

## Kommentare

Alles hinter `//` ignoriert der Compiler. Benutze Kommentare, um zu sagen, **warum** etwas so ist,
nicht, **was** es tut.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Ausgabe**

``` text
90
```

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Diese Zeilen ergeben ein Programm, das `3`, `2`, `1` und dann `go!` ausgibt. Bring sie in die
> richtige Reihenfolge.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Ändere im Fizzbuzz-Programm die Schleife auf `1..=30`.
> 2.  Lass `label` auch `"bang"` für Zahlen zurückgeben, die durch 7 teilbar sind.
> 3.  Setze ein Semikolon hinter den letzten Ausdruck von `label` und lies den Fehler.
> 4.  Schreibe eine `for`-Schleife, die die geraden Zahlen von 2 bis 10 ausgibt. Benutze
>     `.step_by(2)`: `for i in (2..=10).step_by(2)`.

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe eine Funktion `fn is_leap(year: u32) -> bool`. Ein Jahr ist ein Schaltjahr, wenn es durch
> 4 teilbar ist, außer bei Jahren, die durch 100 teilbar sind, es sei denn, sie sind auch durch 400
> teilbar. Gib dann für jedes Jahr von 1896 bis 1912 aus, ob es ein Schaltjahr ist.
>
> Hinweis: Du kannst Bedingungen mit `&&` (und), `||` (oder) und `!` (nicht) verknüpfen.

## Teste dich

> **Teste dich.**
>
> 1.  Eine Funktion endet mit `a * b;`, mit Semikolon, und hat `-> i32`. Was sagt der Compiler, und
>     wie behebst du es?
> 2.  Welchen Wert hat dieser Block? `{ let a = 2; a + 1 }`
> 3.  Schließt `for i in 1..5` die 5 ein?
> 4.  Warum lehnt Rust `if 1 { ... }` ab?
> 5.  *Aus [Kapitel 2](02-values-and-variables.md):* Was bewirkt `let x = 5;` gefolgt von
>     `let x = "five";`, und warum funktioniert das?
> 6.  *Aus [Kapitel 2](02-values-and-variables.md):* Wie machst du eine Variable, die du ändern
>     kannst?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-03-functions-and-control-flow)

> **Zusammenfassung.**
>
> - Eine Funktion listet Parameter mit Typen und nach `->` einen Rückgabetyp auf. Der letzte
>   Ausdruck ohne Semikolon ist ihr Wert.
> - Ein Semikolon macht aus einem Ausdruck eine Anweisung, die keinen Wert hat.
> - Die Bedingungen von `if` müssen `bool` sein, und `if` selbst kann einen Wert liefern.
> - `loop`, `while` und `for` wiederholen Arbeit. Am häufigsten ist `for` über einen Zahlenbereich.
