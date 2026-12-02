<!-- i18n: source=a09ed981 status=draft -->

# Sammlungen: Vec, String und HashMap

<div class="lede">

Arrays haben eine feste Größe. Echte Programme brauchen Listen, die wachsen, Text, der sich ändert,
und das Nachschlagen über einen Namen. Dafür gibt dir die Standardbibliothek drei Sammlungen
(*collections*), und sie decken das meiste ab, was Einsteiger brauchen.

</div>

> **Das lernst du.**
>
> - Wie du `Vec<T>` benutzt, eine Liste, die wachsen kann.
> - Wie `String` wirklich funktioniert und warum du ihn nicht mit einer Zahl indizieren kannst.
> - Wie du mit `HashMap<K, V>` Dinge über einen Schlüssel nachschlägst.
> - Wie Besitz und Ausleihe für Werte in Sammlungen gelten.

## Vec: eine Liste, die wächst

Ein `Vec<T>` (sprich „Vektor“) enthält beliebig viele Werte eines Typs `T`, einen nach dem anderen.
Die Werte liegen auf dem Heap, deshalb kann die Liste wachsen, während das Programm läuft.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Ausgabe**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` erzeugt eine leere Liste, und `push` hängt hinten etwas an. Das Makro `vec![...]`
erzeugt eine Liste mit Startwerten. Ein Element liest du mit `scores[0]`, wobei du bei null zu
zählen beginnst.

### Wenn der Index falsch ist

> **Erst raten.**
>
> Was passiert, wenn du nach einem Element fragst, das nicht da ist, etwa `v[99]` in einer Liste mit
> drei Elementen?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Das sagt das Programm**

``` text
index out of bounds: the len is 3 but the index is 99
```

Das Programm bricht mit einer *Panic* ab. Das ist eine sichere Art zu scheitern: Das Programm endet
mit einer Meldung, statt Speicher zu lesen, der dir nicht gehört, wie es in C passieren könnte. Wenn
ein fehlendes Element normal ist und kein Fehler, benutze `get`, das eine `Option` zurückgibt:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Ausgabe**

``` text
no item at 99
Some(2)
```

### Einen Vec durchlaufen

Benutze `for`. Leihe die Liste mit `&` aus, um zu lesen, oder mit `&mut`, um jedes Element zu
ändern. Wenn du `for x in v` ohne Ausleihe schreibst, **nimmt** die Schleife die Liste, denn `for`
verschiebt das, was es durchläuft.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Ausgabe**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

In der zweiten Schleife ist `x` ein `&mut i32`: eine Referenz auf das Element. Das `*` in `*x *= 10`
bedeutet „das, worauf `x` zeigt“. Du brauchst es, um die Zahl selbst zu ändern.

Auch hier ist dir die Regel aus [Kapitel 5](05-borrowing.md) begegnet. Du kannst kein `push` auf `v`
ausführen, während eine Schleife es liest. Die Schleife hält eine `&`-Referenz, also muss der
Schreiber warten.

### Wie ein Vec wächst

Ein `Vec` hält Platz in Reserve, damit die meisten `push`-Aufrufe keinen neuen Speicher brauchen.
Seine *Länge* (*length*) ist die Zahl der Elemente, die er enthält. Seine *Kapazität* (*capacity*)
ist die Zahl der Elemente, für die er Platz hat. Ist er voll, fordert er einen größeren Block an,
meist doppelt so groß, und lagert die Elemente dorthin um. Wir haben es gemessen (Abbildung 13).
Darum musst du dich nicht kümmern. Es ist aber gut zu wissen, denn es erklärt, warum das `push` in
[Kapitel 5](05-borrowing.md) eine Referenz ungültig machen kann.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Ausgabe**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Abbildung 13. Kapazität eines Vec&lt;i32&gt;, während 100 Werte angehängt werden. Die genauen Zahlen sind ein Implementierungsdetail und können sich in anderen Rust-Versionen ändern." />
<figcaption aria-hidden="true"><strong>Abbildung 13.</strong> Kapazität eines
<code>Vec&lt;i32&gt;</code>, während 100 Werte angehängt werden. Die genauen Zahlen sind ein
Implementierungsdetail und können sich in anderen Rust-Versionen ändern.</figcaption>
</figure>

## String: Text, der wächst

Ein `String` ist ein `Vec` aus Bytes, von dem bekannt ist, dass er gültigen Text enthält. Deshalb
verhalten sich beide ähnlich. Du erzeugst einen, hängst etwas an und fügst Zeichenketten zusammen:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Ausgabe**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Sieh dir `a + "-" + &b` an. Das `+` nimmt `a` als Wert, also wird `a` verschoben und kann nicht noch
einmal benutzt werden. Die rechte Seite ist ausgeliehener Text. Das Makro `format!` ist der einfache
Weg: Es funktioniert wie `println!`, gibt aber einen neuen `String` zurück, und es verschiebt
nichts.

### Warum du einen String nicht indizieren kannst

Wahrscheinlich hast du in einer anderen Sprache schon `s[0]` probiert. Rust sagt nein.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Das sagt der Compiler**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

Der Grund ist Unicode. Text wird als UTF-8 gespeichert, und darin kann ein Zeichen ein bis vier
Bytes belegen. Byte 0 könnte die Hälfte eines Zeichens sein. Zähle die Bytes und die Zeichen von
`"héllo"`:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Ausgabe**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` zählt **Bytes**. Das `é` belegt zwei. Benutze `.chars()`, um die Zeichen zu durchlaufen (ein
Buchstabe mit Akzent, der aus zwei Teilen geschrieben ist, zählt als zwei), und schneide mit einem
Bereich (`&s[0..2]`) nur, wenn du dir der Byte-Positionen sicher bist. Ein Slice, der ein Zeichen
halbiert, löst eine Panic aus. Dass Rust hier streng ist, verhindert eine ganze Familie von
Textfehlern.

## HashMap: Dinge über einen Schlüssel nachschlagen

Eine `HashMap<K, V>` speichert Paare: einen Schlüssel vom Typ `K` und einen Wert vom Typ `V`. Du
fragst über den Schlüssel nach einem Wert, und er wird schnell gefunden. Andere Sprachen nennen das
Dictionary, Map oder Objekt.

Sie gehört nicht zum Prelude (der Grundausstattung, die Rust ohne `use` bereitstellt), also holst du
sie mit `use` herein:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Ausgabe**

``` text
Some(36)
None
2
Some(37)
```

`get` gibt eine `Option` zurück, weil der Schlüssel nicht vorhanden sein muss. Wer einen vorhandenen
Schlüssel einfügt, ersetzt dessen Wert. Weil die Schlüssel hier `String`-Werte sind, also Text, der
seinen Besitzer hat (*owned*), übernimmt `insert` sie: Die Hash-Map wird zum neuen Besitzer.

### Zählen mit entry

Eine sehr häufige Aufgabe lautet: „Erhöhe den Zähler für diesen Schlüssel um eins, und fange bei
null an, wenn er neu ist.“ Die Methode `entry` erledigt das in einer Zeile:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Ausgabe**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Lies die Schlüsselzeile in Teilen. `counts.entry(word)` schlägt den Schlüssel nach. `.or_insert(0)`
setzt eine `0` ein, wenn er neu ist, und gibt in beiden Fällen eine veränderliche Referenz auf den
Wert zurück. Das `*` und das `+= 1` addieren dann eins.

> **Achtung.**
>
> Eine `HashMap` hat **keine feste Reihenfolge**. Wenn du sie in einer Schleife ausgibst, kann die
> Reihenfolge von Lauf zu Lauf anders sein. Sammle die Elemente in einem `Vec` und sortiere ihn
> zuerst, wie es das Beispiel macht, wann immer die Reihenfolge wichtig ist.

> **Kommst du aus einer anderen Sprache?.**
>
> - **Python:** `Vec` ist eine `list`, `HashMap` ist ein `dict`. Das `dict` in Python merkt sich die
>   Einfügereihenfolge, eine `HashMap` in Rust nicht. Der sortierte `Vec` entspricht
>   `sorted(d.items())`.
> - **JavaScript:** `Vec` ist ein `Array`, `HashMap` ist eine `Map`. Listen in Rust enthalten nur
>   einen Typ.
> - **Java und C#:** `Vec<T>` entspricht `ArrayList<T>`/`List<T>`, `HashMap<K, V>` entspricht
>   `HashMap`/`Dictionary`.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm behält die Punktzahlen über 50 aus einer Liste und gibt aus, wie viele es sind.
> Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Füge eine Zeile hinzu, die das letzte Element von `scores` entfernt:
>     `let last = scores.pop();`. Welchen Typ hat `last`?
> 2.  Zähle im Zählbeispiel die **Buchstaben** eines Wortes statt seiner Wörter. Benutze `.chars()`.
> 3.  Probiere `let c = s.chars().nth(0);` auf einem `String`. Was gibt es zurück?
> 4.  Setze `v.push(4)` in die Schleife `for x in &v` und lies den Fehler.

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe ein Programm, das eine Zuordnung von Namen zu Telefonnummern speichert, drei Einträge
> hinzufügt und dann zwei Namen nachschlägt, einen vorhandenen und einen fehlenden. Gib für den
> fehlenden mit `match` `not found` aus.
>
> Zusatzaufgabe: Schreibe `fn longest(words: &[String]) -> Option<&String>`, die das längste Wort
> zurückgibt, oder `None` bei einer leeren Liste.

## Teste dich

> **Teste dich.**
>
> 1.  Was gibt `Vec::get(i)` zurück, und wie unterscheidet es sich von `v[i]`?
> 2.  Warum kannst du `v` nach `for x in v` nicht mehr benutzen, und was schreibst du, um `v` zu
>     behalten?
> 3.  Warum erlaubt Rust `my_string[0]` nicht?
> 4.  Was macht `*counts.entry(word).or_insert(0) += 1;`?
> 5.  Warum solltest du eine `HashMap` vor der Ausgabe sortieren?
> 6.  *Aus [Kapitel 7](07-enums-and-match.md):* Welche zwei Varianten hat `Option<T>`?
> 7.  *Aus [Kapitel 5](05-borrowing.md):* Warum kannst du kein `push` auf einen `Vec` ausführen,
>     solange du eine Referenz auf eines seiner Elemente hältst?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-08-collections)

> **Zusammenfassung.**
>
> - `Vec<T>` ist eine Liste, die wachsen kann. Benutze `get`, wenn ein fehlendes Element normal ist.
> - `String` ist wachsender Text, der als UTF-8 gespeichert ist. Du kannst ihn nicht mit einer Zahl
>   indizieren, aber du kannst seine `chars()` durchlaufen.
> - `HashMap<K, V>` schlägt Werte über einen Schlüssel nach. `entry(...).or_insert(...)` ist der
>   Weg, um zu zählen oder zu gruppieren.
> - Sammlungen besitzen ihre Elemente. Leihe sie aus (`&`, `&mut`), um sie zu lesen oder zu ändern,
>   ohne sie zu nehmen.
