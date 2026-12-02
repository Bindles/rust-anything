<!-- i18n: source=5b41a157 status=draft -->

# Der Besitz

<div class="lede">

Das ist die Idee des Besitzes (*ownership*), die Rust von jeder Sprache unterscheidet, die du
vielleicht kennst. Es dauert ein wenig, bis du sie siehst. Lies dieses Kapitel langsam, führe jedes
Beispiel aus und rechne damit, es zweimal zu lesen. Das ist normal und kein Zeichen dafür, dass du
dich schlecht anstellst.

</div>

> **Das lernst du.**
>
> - Wo Werte im Speicher liegen: auf dem Stack und auf dem Heap.
> - Die drei Besitzregeln.
> - Was ein *Move* (eine Verschiebung des Besitzes) ist und warum der Compiler dich daran hindert,
>   einen verschobenen Wert zu benutzen.
> - Der Unterschied zwischen Verschieben, Kopieren und Klonen.
> - Was passiert, wenn du einen Wert an eine Funktion übergibst.

## Das Problem, das der Besitz löst

Jedes Programm braucht Speicher für seine Daten. Ein Teil dieses Speichers wird erst angefordert,
während das Programm läuft, zum Beispiel wenn du eine Datei liest oder aus Eingaben des Benutzers
eine Liste baust. Jemand muss den Speicher zurückgeben, wenn er nicht mehr gebraucht wird. Dafür
gibt es drei verbreitete Wege.

- **Ein Garbage Collector** (die automatische Speicherbereinigung; Java, Go, JavaScript und in
  verwandter Form Python). Ein Teil der Laufzeitumgebung sucht nach unbenutzten Daten und gibt sie
  frei. Für dich ist das bequem, und es kostet Zeit und Speicher, während das Programm läuft.
- **Von Hand** (C, C++). Du gibst den Speicher selbst frei. Das ist schnell und leicht falsch zu
  machen: Gibst du ihn zu früh frei, benutzt du tote Daten; gibst du ihn zweimal frei, beschädigst
  du den Speicher; vergisst du es, entsteht ein Speicherleck.
- **Besitz** (Rust). Eine kleine Menge von Regeln, die der Compiler prüft, legt fest, wann welches
  Stück Speicher freigegeben wird. Es gibt keinen Collector und kein manuelles `free`. Verletzt dein
  Code eine Regel, lässt er sich nicht kompilieren.

Der Preis des Rust-Wegs ist, dass du die Regeln lernen musst. Der Rest dieses Kapitels besteht aus
diesen Regeln.

## Zwei Orte für Daten: der Stack und der Heap

Der Computer legt deine Daten an zwei Orten ab. Von beiden brauchst du nur ein grobes Bild.

Der **Stack** (der Stapelspeicher) ist schnell und aufgeräumt. Stelle dir einen Stapel Teller vor.
Du kannst nur oben einen Teller auflegen und nur oben einen wegnehmen. Jede Variable, deren Größe
vorher bekannt ist, wie ein `i32`, liegt hier. Wenn eine Funktion endet, werden ihre Teller
abgeräumt.

Der **Heap** (die Halde) ist ein großer, offener Platz. Brauchst du Platz für etwas, dessen Größe
vorher nicht bekannt ist, zum Beispiel für einen Text, den jemand eintippt, forderst du ein Stück
des Heaps an und bekommst dessen Adresse. Diese Adresse ist klein und hat eine feste Größe, deshalb
kann sie auf dem Stack liegen. Die Daten, auf die sie zeigt, bleiben auf dem Heap, bis jemand sie
freigibt.

Ein `String` benutzt beides (Abbildung 6). Auf dem Stack hält er drei kleine Felder: einen Zeiger
auf die Zeichen, die Anzahl der Zeichen, die er gerade hat (die *Länge*, *length*), und die Menge an
Platz, die er reserviert hat (die *Kapazität*, *capacity*). Die Zeichen selbst liegen auf dem Heap.

<figure>
<img src="figures/stack-heap.svg"
alt="Abbildung 6. Ein String lebt an zwei Orten. Der kleine Teil mit fester Größe liegt auf dem Stack und zeigt auf den Text auf dem Heap." />
<figcaption aria-hidden="true"><strong>Abbildung 6.</strong> Ein String lebt an zwei Orten. Der
kleine Teil mit fester Größe liegt auf dem Stack und zeigt auf den Text auf dem Heap.</figcaption>
</figure>

Dieses Bild solltest du dir für den Rest des Kapitels merken. Beim Besitz geht es vor allem um den
Heap-Teil: *Wer ist dafür verantwortlich, ihn freizugeben?*

## Die drei Regeln

> **Das Bild zum Merken.**
>
> 1.  Jeder Wert hat einen **Besitzer** (*owner*): vorerst eine Variable.
> 2.  Es kann immer nur **einen Besitzer gleichzeitig** geben.
> 3.  Wenn der Besitzer den **Gültigkeitsbereich verlässt**, wird der Wert **verworfen**
>     (*dropped*): Sein Speicher wird freigegeben.

Der *Gültigkeitsbereich* (*scope*) ist der Teil des Codes, in dem eine Variable existiert. Er
beginnt beim `let` und endet an der schließenden Klammer `}` des Blocks, in dem sie steht.

Du kannst diese Regeln bei der Arbeit beobachten. Dieses Programm definiert einen kleinen Typ, der
eine Nachricht ausgibt, wenn er verworfen wird. Studiere noch nicht, wie der Typ geschrieben ist.
Lies einfach die Ausgabe.

> **Erst raten.**
>
> Es werden drei Werte erzeugt: `a`, `b` und `c`. In welcher Reihenfolge erscheinen deiner Meinung
> nach die „drop“-Zeilen?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Ausgabe**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` wird verworfen, sobald sein Block endet. Am Ende von `main` werden die Werte in der
**umgekehrten** Reihenfolge verworfen, in der sie erzeugt wurden: zuerst `c`, dann `a`. Du hast
nirgends eine Zeile geschrieben, die etwas freigibt. Rust hat den Aufruf für dich eingefügt, an der
schließenden Klammer.

## Einen Wert verschieben

Jetzt kommt der Teil, der Leute überrascht. Hier ist ein Programm mit Zahlen:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Ausgabe**

``` text
x = 5, y = 5
```

Beide Variablen lassen sich benutzen. Jetzt dieselbe Form mit einem `String`.

> **Erst raten.**
>
> Lässt sich das kompilieren? Es gibt nur zwei mögliche Antworten, und die drei Regeln kennst du
> schon.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Das sagt der Compiler**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Es lässt sich nicht kompilieren. Lies den Fehler wie eine Geschichte (Abbildung 7): `s1` wurde in
Zeile 2 geboren, in Zeile 3 *verschoben* und in Zeile 5 benutzt, als es schon weg war.

<figure>
<img src="figures/error-anatomy.svg"
alt="Abbildung 7. Die Teile einer Compiler-Fehlermeldung, am Beispiel des Fehlers oben. Lange Zeilen sind gekürzt. Lies die Nummern der Reihe nach: was, wo, wie es anfing, wohin der Wert verschoben wurde, welche Zeile die Regel verletzt und ein Korrekturvorschlag." />
<figcaption aria-hidden="true"><strong>Abbildung 7.</strong> Die Teile einer Compiler-Fehlermeldung,
am Beispiel des Fehlers oben. Lange Zeilen sind gekürzt. Lies die Nummern der Reihe nach: was, wo,
wie es anfing, wohin der Wert verschoben wurde, welche Zeile die Regel verletzt und ein
Korrekturvorschlag.</figcaption>
</figure>

Warum ist `s1` weg? Sieh dir an, was `let s2 = s1;` mit dem Speicher macht (Abbildung 8). Rust
kopiert die drei kleinen Felder auf dem Stack: Zeiger, Länge, Kapazität. Den Text auf dem Heap
kopiert es **nicht**, denn das könnte bei einem großen Text langsam sein. Jetzt zeigen `s1` und `s2`
auf dieselben Heap-Daten. Dürften beide weiterleben, würden beide am Ende versuchen, sie
freizugeben, und der Speicher würde zweimal freigegeben. Das ist ein schwerer Fehler.

Die Regeln 1 und 2 verhindern das. Es kann nur einen Besitzer geben, also ist nach der Zeile
`let s2 = s1;` der Besitzer `s2`, und `s1` ist nicht mehr gültig. Wir sagen: Der Wert wurde von `s1`
nach `s2` **verschoben** (ein **Move**).

<figure>
<img src="figures/move.svg"
alt="Abbildung 8. Was let s2 = s1 macht. Nur der kleine Stack-Teil wird kopiert. Die alte Variable ist durchgestrichen, damit nur ein Besitzer den Text auf dem Heap freigibt." />
<figcaption aria-hidden="true"><strong>Abbildung 8.</strong> Was let s2 = s1 macht. Nur der kleine
Stack-Teil wird kopiert. Die alte Variable ist durchgestrichen, damit nur ein Besitzer den Text auf
dem Heap freigibt.</figcaption>
</figure>

Ein Move ändert, wer für das Aufräumen verantwortlich ist. Der Text auf dem Heap wird nicht kopiert,
und nichts wird freigegeben. Nur der kleine Stack-Teil wird kopiert (Abbildung 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Abbildung 9. Wer den Text besitzt, Zeile für Zeile. Der Besitz geht in der zweiten Zeile des Beispiels von s1 auf s2 über, und die schließende Klammer von s2 gibt den Speicher frei." />
<figcaption aria-hidden="true"><strong>Abbildung 9.</strong> Wer den Text besitzt, Zeile für Zeile.
Der Besitz geht in der zweiten Zeile des Beispiels von s1 auf s2 über, und die schließende Klammer
von s2 gibt den Speicher frei.</figcaption>
</figure>

> **Kommst du aus einer anderen Sprache?.**
>
> - **Python und JavaScript:** `s2 = s1` macht zwei Namen für dasselbe Objekt, und beide Namen
>   bleiben gültig. Rust erlaubt das nicht für Daten, die einen Besitzer haben (*owned*), weil es
>   nicht wüsste, wer den Speicher freigibt.
> - **C++:** In C++ macht `s2 = s1` eine Kopie. Rusts `let s2 = s1;` verhält sich wie
>   `s2 = std::move(s1)`, nur dass kein Move-Konstruktor läuft und der Compiler es **verbietet**,
>   `s1` danach zu benutzen.
> - **Java und Go:** Darüber denkst du nie nach, weil ein Garbage Collector sich darum kümmert. Rust
>   verlangt ein wenig Nachdenken im Voraus, und dafür gibt es zur Laufzeit keinen Collector.

## Copy: wenn ein Move kein Move ist

Warum hat das Beispiel mit dem `i32` funktioniert? Weil eine Ganzzahl komplett auf dem Stack liegt.
Sie hat keine Heap-Daten, also muss niemand etwas freigeben, und es gibt nichts, was sich
verwechseln ließe. Ein Typ wie dieser ist als `Copy` markiert: Wird er zugewiesen, entsteht eine
echte, unabhängige Kopie, und beide Variablen bleiben gültig.

Von den Typen, die du bisher kennst, sind diese `Copy`: alle Ganzzahlen, die Gleitkommazahlen,
`bool`, `char`, `&`-Referenzen sowie Tupel und Arrays, die nur aus `Copy`-Typen bestehen. Ein
`String` ist es nicht, weil er Heap-Daten besitzt.

## Clone: eine Kopie auf Wunsch

Wenn du wirklich zwei getrennte `String`-Werte willst, sage es mit `.clone()`. Das kopiert auch die
Heap-Daten.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Ausgabe**

``` text
s1 = hello, s2 = hello
```

Jetzt gibt es zwei Besitzer von zwei getrennten Stücken Heap-Daten. Das Wort `.clone()` im Code ist
ein kleines Signal: *Das kann teuer sein.* Rust kopiert Heap-Daten nie hinter deinem Rücken, und das
Wort `.clone()` zeigt dir, dass es passiert.

> **Achtung.**
>
> Behebe nicht jeden Besitzfehler, indem du `.clone()` einfügst. Es funktioniert, verdeckt aber die
> eigentliche Frage: *Soll dieser Teil des Codes die Daten besitzen oder sie sich nur ansehen?* Das
> nächste Kapitel gibt dir eine bessere Antwort.

## Besitz und Funktionen

Einen Wert an eine Funktion zu übergeben funktioniert genauso wie `let`. Er wird verschoben.

> **Erst raten.**
>
> `takes` bekommt einen `String`. Nach dem Aufruf gibt `main` `name` aus. Wird das funktionieren?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Das sagt der Compiler**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` hat den `String` an die Funktion gegeben. Der Parameter `s` der Funktion wurde zum
Besitzer, und als `takes` endete, verließ `s` den Gültigkeitsbereich, und der Text wurde verworfen.
In Zeile 8 ist nichts mehr da, was sich ausgeben ließe.

Sieh dir die `note` des Compilers an: *consider changing this parameter type to borrow instead* (auf
Deutsch etwa: „erwäge, den Parametertyp zu ändern, damit er stattdessen ausleiht“). Das ist die Idee
des nächsten Kapitels.

Ein Ausweg ist, den Wert zurückzugeben, indem die Funktion ihn als Rückgabewert liefert:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Ausgabe**

``` text
Ada!
```

Das funktioniert: `name` wird in die Funktion verschoben, und der Wert kommt mit einem neuen
Besitzer wieder heraus. Es fühlt sich aber umständlich an. Wenn du nur fragen willst: „Wie lang ist
dieser Text?“, möchtest du ihn nicht abgeben und zurückbekommen. Dafür hat Rust *Referenzen*.

## Bring die Zeilen in die richtige Reihenfolge

> **Bring die Zeilen in die richtige Reihenfolge.**
>
> Dieses Programm erzeugt einen `String`, macht eine unabhängige Kopie, hängt `!` an die Kopie an
> und gibt beide aus. Bring die Zeilen in die richtige Reihenfolge.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Probier es aus

> **Probier es aus.**
>
> 1.  Entferne `.clone()` aus dem Clone-Beispiel und lies den Fehler.
> 2.  Mache `x` und `y` im Zahlenbeispiel zu `String`-Werten und sieh nach, welche Zeile sich
>     beschwert.
> 3.  Füge im `Noisy`-Beispiel in einem neuen inneren Block einen vierten Wert `_d` hinzu und sage
>     die Ausgabe voraus, bevor du das Programm ausführst.
> 4.  Ändere `takes(name)` in `takes(name.clone())`. Es lässt sich kompilieren. Ist das die richtige
>     Lösung, oder gibt es eine bessere? (Behalte deine Antwort; [Kapitel 5](05-borrowing.md) kommt
>     darauf zurück.)

## Teste dich

> **Teste dich.**
>
> 1.  Nenne die drei Besitzregeln.
> 2.  Wann kannst du `a` nach `let b = a;` noch benutzen, und wann nicht?
> 3.  Was macht `.clone()`, was ein Move nicht macht?
> 4.  Wann wird ein Wert verworfen?
> 5.  Was passiert mit `name`, wenn du `takes(name)` aufrufst und `takes` einen `String`-Parameter
>     hat?
> 6.  *Aus [Kapitel 3](03-functions-and-control-flow.md):* Welchen Wert hat ein Block, dessen letzte
>     Zeile mit einem Semikolon endet?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-04-ownership)

> **Zusammenfassung.**
>
> - Jeder Wert hat einen Besitzer. Wenn der Besitzer den Gültigkeitsbereich verlässt, wird der Wert
>   verworfen.
> - Einen Wert, der einen Besitzer hat, zuzuweisen oder zu übergeben **verschiebt** ihn. Die alte
>   Variable lässt sich nicht mehr benutzen.
> - Einfache Typen, die nur auf dem Stack liegen, wie Zahlen, sind `Copy` und werden stattdessen
>   kopiert.
> - `.clone()` macht auf Wunsch eine echte Kopie.
> - **Das Bild zum Merken:** Ein `String` ist ein kleines Ding auf dem Stack, das auf Text auf dem
>   Heap zeigt, und genau eine Variable besitzt ihn.
