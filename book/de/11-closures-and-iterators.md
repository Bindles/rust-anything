<!-- i18n: source=73d54996 status=draft -->

# Closures und Iteratoren

<div class="lede">

Schleifen mit Zählern und `if` funktionieren, und viele, die in Rust programmieren, bevorzugen einen
kürzeren Stil: Beschreibe Schritt für Schritt, was mit einer Liste geschehen soll, und überlasse
Rust das Durchlaufen. Dieser Stil beruht auf zwei Ideen: kleinen Funktionen ohne Namen, den
Closures, und den Iteratoren.

</div>

> **Das lernst du.**
>
> - Was eine Closure ist und wie sie Variablen aus ihrer Umgebung benutzen kann.
> - Was ein Iterator ist und wie `map`, `filter`, `sum` und `collect` zusammenpassen.
> - Warum Iterator-Code faul ist.
> - Der Unterschied zwischen `iter()`, `iter_mut()` und `into_iter()`.

## Closures

Eine **Closure** (*closure*) ist eine kleine Funktion ohne Namen, die mitten in anderem Code steht.
Ihre Parameter stehen zwischen senkrechten Strichen `| |`, danach folgt ihr Rumpf.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Ausgabe**

``` text
5
42
```

Die Typen kannst du weglassen, denn Rust leitet sie daraus ab, wie die Closure benutzt wird. Für
mehr als eine Zeile nimmst du geschweifte Klammern, genau wie bei einer Funktion.

Eine Closure kann außerdem **die Variablen um sich herum benutzen**. Eine normale Funktion kann das
nicht.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Ausgabe**

``` text
15
30
```

Die Closure *erfasst* (*captures*) `factor`, indem sie die Variable ausleiht, also gelten die
üblichen Regeln: Solange die Closure existiert, kann `factor` nicht verändert werden. Wenn die
Closure den Besitz übernehmen soll, schreibe das Wort `move` vor die senkrechten Striche. Du
brauchst das meistens erst, wenn du Threads startest, deshalb heben wir es uns für später auf.

Closures werden meistens an andere Funktionen übergeben, die ein wenig Verhalten von dir brauchen.
Die bekanntesten sind die Iterator-Methoden im nächsten Abschnitt.

## Iteratoren

Ein **Iterator** ist etwas, das dir Elemente eins nach dem anderen gibt. Einen benutzt du schon in
`for x in &v`. Die `for`-Schleife fragt den Iterator nach dem nächsten Element, bis keines mehr da
ist.

Iteratoren haben viele nützliche Methoden. Hier ist das häufigste Muster in Rust, eine *Pipeline*:
Du beginnst mit einigen Elementen, veränderst sie Schritt für Schritt und sammelst das Ergebnis ein
(Abbildung 15).

<figure>
<img src="figures/iterator.svg"
alt="Abbildung 15. Eine Iterator-Pipeline. Jeder Schritt tut eine kleine Sache. Nichts läuft, bis collect nach den Ergebnissen fragt." />
<figcaption aria-hidden="true"><strong>Abbildung 15.</strong> Eine Iterator-Pipeline. Jeder Schritt
tut eine kleine Sache. Nichts läuft, bis collect nach den Ergebnissen fragt.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Ausgabe**

``` text
[20, 40, 60]
```

Lies es von oben wie einen Satz: *Nimm die Zahlen, behalte die geraden, multipliziere jede mit zehn,
sammle sie in einer Liste.*

- `.iter()` startet einen Iterator, der jedes Element **ausleiht** (also ist jedes `n` ein `&i32`).
- `.filter(|n| ...)` behält die Elemente, für die die Closure `true` zurückgibt. Hier ist `n` ein
  `&&i32`. Das `*n` entfernt ein `&`, und Rust kann ein `&i32` trotzdem mit `%` benutzen. Um die
  reine Zahl zu bekommen, schreibst du `**n`, wie im nächsten Beispiel.
- `.map(|n| n * 10)` macht aus jedem Element etwas anderes.
- `.collect()` sammelt die Ergebnisse in einer neuen Sammlung. Die Typangabe `Vec<i32>` sagt, welche
  Art.

Weitere Methoden, die du ständig brauchen wirst:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Ausgabe**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` addiert alles. `count` zählt. `find` gibt den ersten Treffer zurück, als `Option`, weil es
auch keinen geben kann. `any` und `all` beantworten Ja-Nein-Fragen. `enumerate` verbindet jedes
Element mit seiner Position, und `zip` läuft zwei Listen nebeneinander ab. `take(2)` hört nach zwei
Elementen auf.

### Iteratoren sind faul

Methoden wie `map` und `filter` tun nichts, wenn du sie aufrufst. Sie bauen einen *Plan*. Die Arbeit
passiert erst, wenn jemand Ergebnisse verlangt, etwa `collect`, `sum` oder eine `for`-Schleife. Das
nennt man faul (*lazy*).

> **Erst raten.**
>
> Dieses Programm baut einen Iterator mit einem `println!` darin, gibt dann „before collect“ aus und
> sammelt danach. In welcher Reihenfolge erscheinen die Zeilen?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Ausgabe**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Vor `collect` wurde nichts durchlaufen. Faulheit ist gut: Eine Pipeline geht nur einmal über die
Daten und legt zwischen den Schritten keine Zwischenlisten an, deshalb läuft sie in einem
Release-Build meist ungefähr so schnell wie die Schleife, die du von Hand geschrieben hättest.

## Drei Wege, einen Iterator zu starten

Wie ein Iterator die Elemente behandelt, ist für den Besitz wichtig. Es gibt drei gängige Anfänge:

| Methode                                        | Gibt dir                                             | Die Liste danach     |
|------------------------------------------------|------------------------------------------------------|----------------------|
| `.iter()`                                      | `&T`: eine Ausleihe jedes Elements                   | Gehört dir weiterhin |
| `.iter_mut()`                                  | `&mut T`: eine veränderliche Ausleihe jedes Elements | Gehört dir weiterhin |
| `.into_iter()` auf einem `Vec`, der dir gehört | `T`: jedes Element selbst                            | **Aufgebraucht**     |

(`.into_iter()` auf einer *ausgeliehenen* Liste, wie in `for x in &v`, gibt `&T` und lässt die Liste
in Ruhe.) Benutze `.iter()`, wenn du keinen Grund für etwas anderes hast. `into_iter()` ist für den
Fall gedacht, dass du die Elemente herausnehmen willst, zum Beispiel um `String`-Werte in eine neue
Liste zu verschieben. Danach ist die alte Liste weg, und das ist derselbe Move, den du in [Kapitel
4](04-ownership.md) gelernt hast:

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Das sagt der Compiler**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

Der Compiler nennt den Schuldigen sogar mit dem Hinweis *moved due to this method call*. Die Lösung
ist, `.iter()` und `.map(|n| n.to_uppercase())` zu benutzen, was jeden Namen nur ausleiht.

## Sortieren mit einer Closure

Sortieren ist ein guter Ort für eine Closure:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Ausgabe**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` sortiert nach einem Wert, den die Closure berechnet. Gleiche Schlüssel behalten ihre
frühere Reihenfolge (also bleibt `kiwi` vor `pear`). `sort_by` gibt dir zwei Elemente zum
Vergleichen, und `b.cmp(a)` kehrt die Reihenfolge um.

> **Kommst du aus einer anderen Sprache?.**
>
> - **Python:** `filter(...).map(...)` ist wie eine Generator-Pipeline oder eine List Comprehension:
>   `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` entspricht `array.filter().map()`. Der
>   Unterschied: In Rust ist es faul und legt keine temporären Arrays an.
> - **Java:** Das ist die `Stream`-API. **C#:** Das ist LINQ. **C++:** Das sind Ranges.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm quadriert jede Zahl und gibt die Summe aus. Bring die Zeilen in die richtige
> Reihenfolge.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Ändere den Filter in der ersten Pipeline so, dass er Zahlen größer als 3 behält.
> 2.  Mache aus einer Liste von Wörtern eine Liste ihrer Längen, mit `.map(|w| w.len())`.
> 3.  Benutze `.iter().max()` und `.iter().min()` auf einer Liste. Welchen Typ geben sie zurück?
>     Warum?
> 4.  Schreibe eine `for`-Schleife aus einem früheren Kapitel als Iterator-Pipeline um.

## Bau es selbst

> **Bau es selbst.**
>
> Gegeben ist `let text = "the quick brown fox jumps over the lazy dog";`. Schreibe ein Programm,
> das Folgendes ausgibt:
>
> 1.  wie viele Wörter mehr als 3 Buchstaben haben,
> 2.  das längste Wort, mit `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  einen `Vec<String>` mit den Wörtern in Großbuchstaben.

## Teste dich

> **Teste dich.**
>
> 1.  Was bedeutet `|a, b| a + b`?
> 2.  Warum kann eine Closure eine Variable benutzen, die außerhalb von ihr definiert ist, eine
>     Funktion aber nicht?
> 3.  Was bedeutet *faul* bei Iteratoren? Wann passiert die Arbeit?
> 4.  Was ist der Unterschied zwischen `.iter()` und `.into_iter()` bei einem `Vec<String>`?
> 5.  Was muss `.collect()` wissen, und wie sagst du es ihm?
> 6.  *Aus [Kapitel 9](09-errors.md):* Was macht `?` bei einem `Err`?
> 7.  *Aus [Kapitel 8](08-collections.md):* Was gibt `get` zurück?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-11-closures-and-iterators)

> **Zusammenfassung.**
>
> - Eine Closure ist eine kleine Funktion ohne Namen: `|x| x * 2`. Sie kann die Variablen um sich
>   herum benutzen.
> - Eine Iterator-Pipeline beginnt mit `.iter()`, verändert Elemente mit `map` und `filter` und
>   endet mit `collect`, `sum` oder Ähnlichem.
> - Iteratoren sind faul: ein Durchlauf, keine Zwischenlisten, und in einem Release-Build meist so
>   schnell wie eine von Hand geschriebene Schleife.
> - `.iter()` leiht aus, `.iter_mut()` leiht veränderlich aus, `.into_iter()` nimmt die Elemente und
>   braucht die Liste auf.
