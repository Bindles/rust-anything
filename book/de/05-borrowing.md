<!-- i18n: source=e6fe90b8 status=draft -->

# Referenzen und Ausleihe

<div class="lede">

Das letzte Kapitel endete mit einem Problem: Einen Wert an eine Funktion zu übergeben heißt, ihn zu
verlieren. Die Lösung ist, die Funktion den Wert stattdessen *ausleihen* (*borrow*) zu lassen. Für
die Ausleihe gilt eine einfache Regel, und die meisten Fehler beim Ausleihen, die du sehen wirst,
entstehen, weil du sie verletzt.

</div>

> **Das lernst du.**
>
> - Wie `&` Code einen Wert ansehen lässt, ohne ihn zu besitzen.
> - Wie `&mut` Code erlaubt, einen ausgeliehenen Wert zu ändern, und warum es davon immer nur eine
>   gleichzeitig geben darf.
> - Die Regel: viele Leser oder ein einziger Schreiber, nie beides.
> - Was ein Slice (ein Ausschnitt) ist und warum `&str` der richtige Typ für Textparameter ist.

## Ausleihen: ansehen, nicht nehmen

Eine **Referenz** (*reference*) ist eine Adresse, der du folgen kannst, um einen Wert zu erreichen,
den jemand anderes besitzt. Du erzeugst sie mit `&`. Eine Referenz zu erzeugen heißt **Ausleihe**
(*borrowing*): Wie bei einem Buch aus der Bibliothek darfst du den Wert benutzen, und du musst ihn
zurückgeben. Er gehört dir nicht.

Vergleiche dieses Programm mit dem umständlichen am Ende von [Kapitel 4](04-ownership.md):

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Ausgabe**

``` text
'Ada Lovelace' has 12 bytes
```

Zwei kleine Zeichen leisten die ganze Arbeit. `&name` im Aufruf *verleiht* `name` an die Funktion.
`s: &String` in der Signatur sagt, dass der Parameter eine Referenz auf einen `String` ist. Wenn
`length` endet, verlässt `s` den Gültigkeitsbereich, besitzt den Text aber nicht, also wird nichts
verworfen. Nach dem Aufruf besitzt `main` weiterhin `name` und kann den Text ausgeben.

Das Wort *ausleihen* trifft es genau. Der Besitzer bleibt die ganze Zeit der Besitzer.

## Einen ausgeliehenen Wert ändern

> **Erst raten.**
>
> Diese Funktion versucht, an den ausgeliehenen String ein Ausrufezeichen anzuhängen. Lässt sie sich
> kompilieren?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**Das sagt der Compiler**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

Eine einfache `&`-Referenz ist schreibgeschützt, genauso wie eine Variable unveränderlich ist,
solange du nicht `mut` schreibst. Um einen ausgeliehenen Wert zu ändern, brauchst du eine
**veränderliche Referenz** (*mutable reference*), `&mut`. Die Variable, der Aufruf und der Parameter
müssen es alle sagen:

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Ausgabe**

``` text
hi!!
```

An drei Stellen steht `mut`: bei der Variable (`let mut s`), beim Aufruf (`&mut s`) und beim
Parameter (`&mut String`). Das ist Absicht. Wer den Code liest, sieht allein am Aufruf, dass sich
`s` ändern kann.

## Die Regel: viele Leser oder ein einziger Schreiber

Hier ist die Regel, die Rusts Referenzen sicher macht. Zu jedem Zeitpunkt darfst du entweder haben:

- **beliebig viele `&`-Referenzen** (Leser) **oder**
- **genau eine `&mut`-Referenz** (einen Schreiber),

und nie beides gleichzeitig.

Es ist dieselbe Idee wie bei einer Anschlagtafel. Viele Leute können sie gleichzeitig lesen. Während
jemand sie neu streicht, sollte niemand sonst sie lesen oder streichen, denn sie sähen nur ein
Durcheinander. Rust prüft diese Regel beim Kompilieren des Programms, also kostet sie zur Laufzeit
nichts.

Verletzen wir sie. (Abbildung 10 zeigt zuerst die Idee.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Abbildung 10. Was du mit v tun darfst, Zeile für Zeile. Solange die Referenz first lebt (die zweite und dritte Zeile des Beispiels), kann v gelesen, aber nicht verändert werden. Nach der letzten Benutzung von first lässt sich v wieder uneingeschränkt benutzen." />
<figcaption aria-hidden="true"><strong>Abbildung 10.</strong> Was du mit v tun darfst, Zeile für
Zeile. Solange die Referenz first lebt (die zweite und dritte Zeile des Beispiels), kann v gelesen,
aber nicht verändert werden. Nach der letzten Benutzung von first lässt sich v wieder
uneingeschränkt benutzen.</figcaption>
</figure>

> **Erst raten.**
>
> `first` ist eine Referenz auf das erste Element von `v`. Danach wird `v` verändert, danach wird
> `first` ausgegeben. Lässt sich das kompilieren? Wenn du denkst, dass nicht: Welche Zeile
> beanstandet der Compiler?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Das sagt der Compiler**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Warum ist das gefährlich? `push` braucht vielleicht mehr Platz und lagert deshalb womöglich alle
Zahlen an eine neue Stelle im Speicher um und gibt die alte Stelle frei. Dann würde `first` auf
freigegebenen Speicher zeigen. In C oder C++ lässt sich das kompilieren und stürzt manchmal ab. In
Rust lässt es sich gar nicht erst bauen.

Der Fehler erzählt wieder eine Geschichte in drei Zeilen: wo der Leser erzeugt wurde (Zeile 3), wo
der Schreiber zu beginnen versucht (Zeile 4) und wo der Leser **noch einmal benutzt** wird (Zeile
5). Diese letzte Zeile ist die wichtige. Eine Ausleihe dauert von der Stelle, an der sie entsteht,
bis zu ihrer **letzten Benutzung**, nicht bis zum Ende des Blocks. Setze das `println!` vor das
`push`, und das Programm lässt sich kompilieren:

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Ausgabe**

``` text
1
[1, 2, 3, 4]
```

Zwei Schreiber gleichzeitig verletzen dieselbe Regel:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**Das sagt der Compiler**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **Das Bild zum Merken.**
>
> **Stelle dir vor, jede Variable hat Rechte.** Eine `mut`-Variable, die ihren Wert besitzt, hat die
> Rechte *lesen*, *schreiben* und *besitzen*. Solange eine `&`-Referenz auf sie lebt, verliert sie
> das Recht zu schreiben und das Recht, den Wert abzugeben (ihn zu verschieben oder zu verwerfen).
> Solange eine `&mut`-Referenz lebt, verliert sie alle Rechte, bis diese Referenz fertig ist. Wenn
> die letzte Benutzung einer Referenz vorbei ist, kommen die Rechte zurück.
>
> Diese Denkweise stammt aus Forschung an der Brown University: Wer dort ein Kapitel gelesen hatte,
> das den Besitz als Rechte erklärte, schnitt in einem Test zum Besitz besser ab als die, die das
> ursprüngliche Kapitel gelesen hatten (Crichton, Gray und Krishnamurthi, 2023). Wir benutzen sie in
> der Abbildung oben genauso.

> **Kommst du aus einer anderen Sprache?.**
>
> - **C und C++:** Eine Rust-Referenz ist wie ein Zeiger oder eine C++-Referenz, nur dass sie immer
>   gültig ist und der Compiler die obige Regel prüft. Die Fehler, die sie verhindert, sind das
>   Ungültigwerden von Iteratoren, der Zugriff auf freigegebenen Speicher (*use after free*) und ein
>   Data Race (ein Wettlauf um Daten).
> - **Python, JavaScript, Java:** Dort ist jede Objektvariable schon eine Referenz, und jeder darf
>   das Objekt jederzeit ändern. Rust verlangt von dir, dass du sagst, wer was ändern darf, und
>   prüft es.

## Eine Referenz kann ihren Besitzer nicht überleben

Es gibt noch eine Garantie. Eine Referenz darf nie auf etwas zeigen, das verworfen wurde.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**Das sagt der Compiler**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` lebt nur innerhalb der inneren Klammern. Wenn der Block endet, wird `x` verworfen. `r` würde
dann ins Leere zeigen. Rust lehnt dieses Programm ab. In C lässt es sich kompilieren und gibt Müll
aus oder stürzt ab.

## Slices: ein Fenster auf Daten

Ein **Slice** (ein Ausschnitt) ist eine Referenz auf einen Teil einer Folge. Er enthält einen Zeiger
auf den Anfang und eine Länge und besitzt nichts.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Ausgabe**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` bedeutet „die Bytes von 0 bis ausschließlich 5“. Der Typ von `hello` ist `&str`: *ein
ausgeliehenes Stück Text*. Der Typ von `middle` ist `&[i32]`: *ein ausgeliehenes Stück eines Arrays
aus `i32`*.

Slices beheben einen echten Fehler. Hier ist eine Funktion, die das erste Wort findet, indem sie die
**Position** des ersten Leerzeichens zurückgibt:

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Ausgabe**

``` text
end = 5, but s is now ""
```

Das Programm lässt sich kompilieren, und es ist falsch. `end` ist eine Zahl ohne Verbindung zu `s`,
also bleibt sie `5`, nachdem `s` geleert wurde. Wolltest du damit einen Slice von `s` bilden, käme
es zu einer Panic, denn `5` liegt hinter dem Ende eines leeren Strings. Der Compiler kann nicht
wissen, dass die `5` zu `s` gehört. Gib stattdessen einen Slice zurück:

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**Das sagt der Compiler**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Jetzt fängt dieselbe Regel von vorhin den Fehler ab. `word` ist ein Leser von `s`, und `clear` ist
ein Schreiber, während der Leser noch benutzt werden soll. Ein Fehler, der vorher unbemerkt blieb,
ist jetzt ein Kompilierfehler, mit einer Meldung, die dir sagt, warum.

(In dieser Funktion bedeutet `&s[..i]` „vom Anfang bis `i`“. Der Rückgabetyp `&str` hat eine
versteckte Verbindung zum Parameter: Das Ergebnis ist von `s` ausgeliehen. Der Compiler ergänzt das
in einfachen Fällen wie diesem von selbst. Mehr dazu steht in [Anhang D](a4-next-steps.md).)

### Verwende `&str` für Textparameter

String-Literale wie `"hello"` haben den Typ `&str`: Sie sind Slices in das Programm selbst. Ihr
voller Typ ist `&'static str`, wobei `'static` bedeutet, dass der Text so lange besteht wie das
Programm. Eine Funktion, die `&str` nimmt, akzeptiert ein Literal, einen Teil eines `String` und
einen ganzen `String`, der mit `&` ausgeliehen wurde:

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Ausgabe**

``` text
LITERAL
RUST
RU
```

Bevorzuge also `&str` statt `&String` und `&[T]` statt `&Vec<T>` für Parameter, die du nur liest.
Deine Funktion lässt sich dann an mehr Stellen benutzen, und es kostet nichts.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm verleiht einen `String` an eine Funktion, die am Ende ein Wort anhängt, und gibt
> ihn dann aus. Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Setze im Beispiel mit `first` und `push` das `v.push(4)` vor `let first = &v[0];`. Lässt es
>     sich kompilieren? Warum?
> 2.  Erzeuge gleichzeitig zwei `&`-Referenzen auf denselben `String` und gib beide aus. Das
>     funktioniert. Warum verletzt es die Regel nicht?
> 3.  Erzeuge ein `&` und ein `&mut` auf denselben Wert und benutze dann beide. Lies den Fehler.
> 4.  Übergib einen Slice eines Arrays an eine Funktion mit dem Parameter `numbers: &[i32]`.

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe `fn longest_word(text: &str) -> &str`, die das längste Wort eines Textes zurückgibt.
> Benutze `text.split_whitespace()`, um die Wörter durchzugehen. Rufe sie dann mit einem Literal und
> mit einem `String` auf.
>
> Schreibe `fn make_loud(s: &mut String)`, die den Text an Ort und Stelle in Großbuchstaben
> verwandelt. (Benutze `*s = s.to_uppercase();`. Das `*` bedeutet „der Wert, auf den `s` zeigt“.)

## Teste dich

> **Teste dich.**
>
> 1.  Was ist der Unterschied zwischen `&` und `&mut`?
> 2.  Nenne die Ausleiheregel in einem Satz.
> 3.  Warum ist `let first = &v[0]; v.push(4); println!("{first}");` ein Fehler?
> 4.  Welchen Typ hat `"hello"`?
> 5.  Warum ist `fn count(text: &str)` besser als `fn count(text: &String)`?
> 6.  *Aus [Kapitel 4](04-ownership.md):* Warum kannst du `a` nach `let b = a;` nicht ausgeben, wenn
>     `a` ein `String` ist?
> 7.  *Aus [Kapitel 3](03-functions-and-control-flow.md):* Was gibt eine Funktion zurück, wenn ihre
>     letzte Zeile `x + 1;` ist?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-05-borrowing)

> **Zusammenfassung.**
>
> - `&x` leiht aus, ohne zu besitzen. `&mut x` leiht aus und erlaubt, den Wert zu ändern.
> - Viele Leser oder ein einziger Schreiber, nie beides. Eine Ausleihe dauert bis zu ihrer letzten
>   Benutzung.
> - Eine Referenz kann den Wert, auf den sie zeigt, nie überleben.
> - Ein Slice (`&str`, `&[T]`) ist ein ausgeliehenes Fenster auf eine Folge.
> - **Das Bild zum Merken:** Jede Variable hat Rechte (lesen, schreiben, besitzen), und Ausleihen
>   nehmen ihr einige davon weg, bis sie fertig sind.
