<!-- i18n: source=35654892 status=draft -->

# Traits und generischer Code – ein sanfter Einstieg

<div class="lede">

Bisher hat jede Funktion mit einem bestimmten Typ gearbeitet. Oft willst du, dass derselbe Code für
viele Typen funktioniert: das Größte in einer beliebigen Liste von Dingen finden, die sich
vergleichen lassen, oder alles ausgeben, was seinen Namen nennen kann. Mit generischem Code und
Traits macht Rust genau das. Wir machen hier nur den ersten, sanften Schritt.

</div>

> **Das lernst du.**
>
> - Was eine generische Funktion ist und was `T` bedeutet.
> - Was ein Trait ist und wie du eines für deine eigenen Typen implementierst.
> - Wie du mit einem Trait-Bound „jeder Typ, der das kann“ ausdrückst.
> - Die Traits, die du ständig brauchen wirst: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Was der Compiler meint, wenn er eine *Lebensdauer* (*lifetime*) erwähnt, und was du vorerst
>   dagegen tust.

## Generischen Code kennst du schon

Sieh zurück: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. Der Teil in den spitzen Klammern
ist ein *Typparameter*. `Vec<T>` ist eine einzige Definition, die für jedes `T` funktioniert. Das
ist ein **generischer** Typ (*generic*).

Du kannst auch generische Funktionen schreiben. Beginne mit einer Funktion, die die größte Zahl in
einer Liste findet, nur für `i32`:

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**Ausgabe**

``` text
9
```

Damit sie für jeden Typ funktioniert, ersetze `i32` durch einen Typparameter `T`:

> **Erst raten.**
>
> Wir haben `i32` in `T` geändert und sonst nichts. Wird das kompilieren? Was könnte daran falsch
> sein, zwei Werte eines unbekannten Typs zu vergleichen?

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**Das sagt der Compiler**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T` könnte *jeder* Typ sein, und nicht jeder Typ lässt sich mit `>` vergleichen. Ein Typ, der für
„alles“ steht, kann nichts, bis du sagst, was er können muss. Die Hilfezeile des Compilers zeigt
genau, wie: **schränke `T` mit einem Trait ein**.

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**Ausgabe**

``` text
9
1.5
zebra
```

Eine einzige Funktion funktioniert jetzt für Ganzzahlen, Gleitkommazahlen und Text. `T: PartialOrd`
liest sich als „jeder Typ `T`, der sich der Reihenfolge nach vergleichen lässt“. Diese Bedingung ist
ein **Trait-Bound** (eine Einschränkung, die ein Typ erfüllen muss).

## Traits: gemeinsames Verhalten

Ein **Trait** ist eine Liste von Dingen, die ein Typ kann. Es ist ein Versprechen: *Jeder Typ, der
dieses Trait implementiert, hat diese Methoden.* Wenn du Interfaces aus Java, C# oder TypeScript
kennst: Ein Trait ist ihnen sehr ähnlich.

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**Ausgabe**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` listet die Signatur der Methode auf. `impl Speak for Dog { ... }` sagt „`Dog`
hält dieses Versprechen“ und liefert den Rumpf. Ein Typ kann viele Traits implementieren.

Schreibe jetzt eine Funktion, die **jeden** Typ akzeptiert, der `Speak` implementiert:

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**Ausgabe**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` und `<T: Speak>` bedeuten dasselbe. Die erste Schreibweise ist kürzer, die zweite
flexibler. Rust macht aus jeder davon für jeden Typ, den du tatsächlich benutzt, eigens
zugeschnittenen Maschinen-Code. Es gibt also keine Suche zur Laufzeit, und die Geschwindigkeit
entspricht einer Funktion, die du für jeden Typ von Hand geschrieben hättest. Den Preis zahlst du
beim Bauen: mehr Code zu kompilieren und ein größeres Programm. (Rust kann auch erst zur Laufzeit
entscheiden. Das kommt später.)

Ein Trait kann eine *Standardmethode* enthalten, die Typen so übernehmen oder ersetzen können:

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**Ausgabe**

``` text
Hello, Ada!
```

## Traits, die du jeden Tag brauchst

Die Standardbibliothek definiert viele Traits. Ein paar davon kommen in fast jedem Programm vor.

| Trait        | Was es dir gibt                                                         | Wie du es bekommst                 |
|--------------|-------------------------------------------------------------------------|------------------------------------|
| `Debug`      | Ausgabe mit `{:?}`                                                      | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                              | `#[derive(Clone)]`                 |
| `Copy`       | Kopieren statt verschieben (kleine Typen, die nur auf dem Stack liegen) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` und `!=`                                                           | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` und so weiter                                                  | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Ausgabe mit `{}`                                                        | Du schreibst es von Hand           |

`derive` bittet den Compiler, die Implementierung für dich zu schreiben. Hier ist ein Typ mit
mehreren abgeleiteten Traits:

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**Ausgabe**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Weil `Point` ein `Copy`-Typ ist, kopiert `let b = a;`, statt zu verschieben (vergleiche [Kapitel
4](04-ownership.md)).

`Display` lässt sich nicht ableiten, denn nur du weißt, wie dein Typ aussehen soll. Ohne es ist
`println!("{}", p)` ein Fehler:

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**Das sagt der Compiler**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Schreibe es also selbst:

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**Ausgabe**

``` text
(1, 2)
(1, 2)
```

Die Form von `fmt` ist immer dieselbe: Du schreibst mit `write!` in `f`. Als Zugabe bekommt alles,
was `Display` implementiert, `.to_string()` geschenkt.

> **Kommst du aus einer anderen Sprache?.**
>
> - **Java, C#, TypeScript:** Ein Trait ist wie ein Interface. Unterschiede: Ein Typ bekommt ein
>   Trait durch einen eigenen `impl`-Block, und du kannst dein eigenes Trait für einen Typ aus der
>   Standardbibliothek implementieren.
> - **Python:** Ein Trait ist wie ein Protokoll oder eine abstrakte Basisklasse. `Display`
>   entspricht `__str__`, `Debug` entspricht `__repr__`, `PartialEq` entspricht `__eq__`.
> - **C++:** Generischer Code ist wie Templates, mit einem Unterschied: Der Trait-Bound wird
>   geprüft, wenn die Funktion geschrieben wird, nicht bei jeder Verwendung, deshalb sind die
>   Fehlermeldungen kurz. (Die Concepts aus C++20 tun etwas Ähnliches.)
> - **Go:** Wie ein Interface, nur dass ein Typ ausdrücklich sagt, welche Traits er implementiert.

## Ein erster Blick auf Lebensdauern

Bald wirst du auf einen Fehler über *Lebensdauern* stoßen. Besser, du siehst ihn hier mit einer
ruhigen Erklärung, als dass du ihm später in Eile begegnest.

> **Für später.**
>
> Lebensdauern sind ein größeres Thema, und dieses Buch braucht nicht mehr als diese Seite. Als
> Einsteiger schreibst du sie nur selten.

Hier ist eine Funktion, die den längeren von zwei Strings zurückgibt:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Das sagt der Compiler**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

Die Funktion gibt eine Referenz zurück. Eine Referenz muss auf etwas zeigen, das lange genug lebt
([Kapitel 5](05-borrowing.md)). Der Compiler muss wissen: Ist die Antwort von `a` ausgeliehen oder
von `b`? Du sagst es ihm mit einem **Lebensdauer-Namen**, geschrieben `'a`. Er bedeutet: „Das
Ergebnis lebt nicht länger als die Eingaben, aus denen es stammt.“

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Ausgabe**

``` text
hello
```

Eine Lebensdauer ist die Zeit, in der eine Referenz gültig bleibt, und `'a` ist nur ihr Name. In
einer Signatur ist es eine Beschriftung, die die Referenzen, die hineingehen, mit der Referenz
verbindet, die herauskommt. Sie ändert nichts daran, wie lange irgendetwas lebt. Sie sagt dem
Compiler nur, wie sie zusammenhängen, damit er deinen Code prüfen kann. Wenn der Compiler eine
verlangt, füge die Beschriftung ein, die er vorschlägt, wie oben. Hat eine Funktion unter ihren
Eingaben genau eine Referenz (oder ist sie eine Methode, die `&self` nimmt), ergänzt der Compiler
die Beschriftung für dich. Deshalb hat `first_word(s: &str) -> &str` in [Kapitel 5](05-borrowing.md)
ohne sie kompiliert.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm definiert ein Trait `Area`, implementiert es für `Square` und gibt eine Fläche
> aus. Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Füge einen dritten Typ hinzu, der `Speak` implementiert, und rufe `announce` für ihn auf.
> 2.  Füge `#[derive(Debug)]` zu `Robot` hinzu und gib es mit `{:?}` aus.
> 3.  Ändere `Point` so, dass `a == b` falsch ist, leite dann `PartialOrd` ab und probiere `a < b`.
> 4.  Entferne in `longest` das `<'a>` und lies den Fehler noch einmal. Was steht jetzt bei `help:`?

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe ein Trait `Shape` mit einer Methode `fn area(&self) -> f64` und einer Methode
> `fn name(&self) -> String`. Implementiere es für `Circle { radius: f64 }` und
> `Rect { w: f64, h: f64 }`. Schreibe eine generische Funktion
> `fn describe<T: Shape>(shape: &T) -> String`, die Text wie `circle: 78.5` zurückgibt.

## Teste dich

> **Teste dich.**
>
> 1.  Wofür steht das `T` in `fn largest<T: PartialOrd>`? Was fügt `: PartialOrd` hinzu?
> 2.  Was ist ein Trait, in einem Satz?
> 3.  Was ist der Unterschied zwischen `Debug` und `Display`? Welches davon kannst du ableiten?
> 4.  Was ändert `#[derive(Clone, Copy)]` an einer Struktur?
> 5.  Was sagt eine Lebensdauer wie `'a` dem Compiler?
> 6.  *Aus [Kapitel 7](07-enums-and-match.md):* Was ist `Option<T>`?
> 7.  *Aus [Kapitel 4](04-ownership.md):* Was ist der Unterschied zwischen Verschieben und Kopieren?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-10-traits-and-generics)

> **Zusammenfassung.**
>
> - Eine generische Funktion oder ein generischer Typ nutzt einen Typparameter wie `T`, um mit
>   vielen Typen zu arbeiten.
> - Ein Trait ist eine Menge von Methoden, die ein Typ zu haben verspricht. `impl Trait for Type`
>   hält das Versprechen.
> - Ein Trait-Bound (`T: Speak` oder `&impl Speak`) sagt, was ein generischer Typ können muss.
> - `derive` schreibt häufige Traits für dich. `Display` schreibst du selbst.
> - Eine Lebensdauer-Annotation wie `'a` verbindet die Referenzen, die hineingehen, mit der, die
>   herauskommt.
