<!-- i18n: source=c739cd00 status=draft -->

# Strukturen und Methoden

<div class="lede">

Zahlen und Text reichen für die meisten Programme nicht aus. Ein Bankkonto hat einen Inhaber und
einen Kontostand. Ein Buch hat einen Titel und eine Seitenzahl. Mit einer *Struktur* (*struct*)
fasst du zusammengehörige Werte unter einem Namen zusammen und gibst ihnen ein Verhalten.

</div>

> **Das lernst du.**
>
> - Wie du eine Struktur definierst und Werte von ihr erzeugst.
> - Wie du eine Struktur zum Debuggen ausgibst.
> - Wie du mit `impl` Methoden und assoziierte Funktionen hinzufügst.
> - Wie `&self`, `&mut self` und `self` mit Besitz und Ausleihe zusammenhängen.

## Daten in einer Struktur bündeln

Eine **Struktur** (*struct*) ist ein Typ, den du selbst entwirfst. Du listest ihre **Felder**
(*fields*) auf, jedes mit einem Namen und einem Typ.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**Ausgabe**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Einen Wert erzeugst du, indem du den Namen der Struktur schreibst und jedem Feld einen Wert gibst,
in beliebiger Reihenfolge. Auf ein Feld greifst du mit einem Punkt zu.

Um ein Feld zu ändern, muss die ganze Variable `mut` sein. Rust erlaubt es nicht, einzelne Felder
als veränderlich zu markieren.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**Ausgabe**

``` text
Dune (412 pages) finished: true
```

Wenn eine Variable denselben Namen hat wie ein Feld, darfst du den Namen nur einmal schreiben. Das
ist die *Kurzschreibweise für Felder* (*field init shorthand*):

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**Ausgabe**

``` text
(3, 4)
```

### Die Struktur besitzt ihre Felder

Eine Struktur *besitzt* die Werte in ihrem Inneren. Das `Book` oben besitzt seinen `title`-String.
Wird das `Book` verworfen, wird sein `title` mit verworfen. Alle Regeln aus [Kapitel
4](04-ownership.md) gelten weiter: Wenn du eine Struktur verschiebst, verschiebst du alles, was in
ihr steckt, und eine Struktur ist nur dann `Copy`, wenn du das ausdrücklich verlangst und jedes Feld
`Copy` ist.

## Eine Struktur ausgeben

Wenn du `println!("{}", book)` versuchst, lässt sich das nicht kompilieren, denn Rust weiß nicht,
wie ein `Book` aussehen soll. Zum Debuggen schreibst du eine Zeile über die Struktur:
`#[derive(Debug)]`. Damit bittest du den Compiler, den Code für dich zu schreiben. Danach benutzt du
`{:?}` oder `{:#?}` für eine Darstellung, die sich über mehrere Zeilen erstreckt.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**Ausgabe**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Methoden

Eine **Methode** (*method*) ist eine Funktion, die zu einer Struktur gehört. Du schreibst Methoden
in einen `impl`-Block (kurz für *implementation*, „Implementierung“). Der erste Parameter einer
Methode ist immer `self`. Er steht für den Wert, auf dem die Methode aufgerufen wird.

> **Erst raten.**
>
> Dieser Code hat eine Methode namens `area`. Überlege, bevor du ihn ausführst, was er ausgibt. Sieh
> dir die drei Schreibweisen von `self` an. Was bedeutet jede davon, glaubst du?

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**Ausgabe**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Eine Methode rufst du mit einem Punkt auf: `big.area()`. Rust übergibt `big` für dich als `self`.
Die drei Formen von `self` sind die Besitzregeln in neuem Gewand:

| Geschrieben als | Bedeutung                                      | Kapitel |
|-----------------|------------------------------------------------|---------|
| `&self`         | Leiht den Wert aus, um ihn zu **lesen**.       | 5       |
| `&mut self`     | Leiht den Wert aus, um ihn zu **ändern**.      | 5       |
| `self`          | **Nimmt** den Wert. Der Aufrufer verliert ihn. | 4       |

Die meisten Methoden verwenden `&self`. Nimm `&mut self`, wenn die Methode den Wert ändert, und
`self` nur selten: zum Beispiel, wenn eine Methode einen Wert in etwas anderes verwandelt.

## Assoziierte Funktionen

Eine Funktion in einem `impl`-Block **ohne** `self` ist eine *assoziierte Funktion* (*associated
function*). Du rufst sie mit `::` und dem Namen des Typs auf. Das übliche Beispiel ist eine
Funktion, die einen Wert erzeugt und oft `new` heißt. Eine hast du schon benutzt: `String::from`.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**Ausgabe**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Du kannst beliebig viele `impl`-Blöcke haben. Sie sind nützlich, um zusammengehörige Funktionen zu
gruppieren.

> **Kommst du aus einer anderen Sprache?.**
>
> - **Python:** `&self` ist wie `self`, aber Rust vermerkt, ob eine Methode liest, ändert oder
>   verbraucht. Es gibt kein `__init__`: Eine Struktur wird mit ihren Feldern erzeugt, und `new` ist
>   nur eine Konvention.
> - **JavaScript und Java:** In Rust gibt es weder Klassen noch Vererbung. Eine Struktur hält Daten,
>   und `impl` fügt Methoden hinzu. Um Verhalten zwischen Typen zu teilen, benutzt du *Traits* in
>   [Kapitel 10](10-traits-and-generics.md).
> - **C und C++:** Eine Struktur ist wie ein C-`struct`, und `impl` entspricht Memberfunktionen. Es
>   gibt keinen versteckten Zeiger: `&self` steht ausdrücklich da.

## Tupel-Strukturen

Eine Struktur kann auch Felder ohne Namen haben. Das ist praktisch, wenn ein Name für das Ganze
nützlich ist, Namen für die Teile aber nicht.

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**Ausgabe**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` und ein einfaches `f64` sind verschiedene Typen. Du kannst also keine bloße Zahl übergeben,
wo eine Entfernung erwartet wird.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm definiert einen `Counter` mit einer Methode `increment` und benutzt ihn dann.
> Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Füge `#[derive(Debug)]` zu `Book` hinzu und gib es mit `{:#?}` aus.
> 2.  Füge `Book` eine Methode `fn is_long(&self) -> bool` hinzu, die bei mehr als 500 Seiten `true`
>     zurückgibt.
> 3.  Lass `grow` statt `&mut self` ein `&self` nehmen und lies den Fehler.
> 4.  Füge `Book` die Methode `fn finish(&mut self)` hinzu, die `finished` auf `true` setzt.

## Bau es selbst

> **Bau es selbst.**
>
> Baue eine Struktur `BankAccount` mit `owner: String` und `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` beginnt bei `0`. (Benutze `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` addiert zum Kontostand.
> - `withdraw(&mut self, amount: i64) -> bool` zieht ab und gibt nur dann `true` zurück, wenn genug
>   Geld da ist. Sonst ändert die Methode nichts und gibt `false` zurück.
> - `describe(&self) -> String` gibt einen Text wie `Ada: 80` zurück. (Benutze
>   `format!("{}: {}", ...)`, das funktioniert wie `println!`, gibt aber einen `String` zurück.)
>
> Lege ein Konto an, zahle einige Beträge ein, versuche eine Abhebung, die scheitert, und gib die
> Ergebnisse aus.

## Teste dich

> **Teste dich.**
>
> 1.  Was ist der Unterschied zwischen einer Methode und einer assoziierten Funktion?
> 2.  Welche drei Formen hat der erste Parameter, und was bedeutet jede für den Besitz?
> 3.  Was schreibst du über eine Struktur, damit `{:?}` funktioniert?
> 4.  Kannst du nur ein einzelnes Feld einer Struktur veränderlich machen?
> 5.  *Aus [Kapitel 5](05-borrowing.md):* Warum kannst du `big.grow(5)` nicht aufrufen, wenn `big`
>     mit einem einfachen `let` angelegt wurde?
> 6.  *Aus [Kapitel 4](04-ownership.md):* Was passiert mit deiner Variable, wenn eine Funktion
>     `book: Book` als Wert übernimmt?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-06-structs-and-methods)

> **Zusammenfassung.**
>
> - Eine Struktur bündelt benannte Felder zu einem Typ. Sie besitzt, was in ihr steckt.
> - `#[derive(Debug)]` lässt dich sie mit `{:?}` und `{:#?}` ausgeben.
> - Methoden stehen in `impl`-Blöcken. `&self` liest, `&mut self` ändert, `self` verbraucht.
> - Funktionen ohne `self`, etwa `new`, rufst du mit `::` auf.
