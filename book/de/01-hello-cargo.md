<!-- i18n: source=d3597609 status=draft -->

# Hallo, Cargo

<div class="lede">

In diesem Kapitel installierst du Rust, führst dein erstes Programm aus und lernst das Werkzeug
kennen, das du jeden Tag benutzen wirst. Außerdem machst du das Programm absichtlich kaputt, damit
die erste Fehlermeldung, die du siehst, eine freundliche ist.

</div>

> **Das lernst du.**
>
> - Wie du Rust installierst und prüfst, dass es funktioniert.
> - Was `fn main` und `println!` tun.
> - Wie `cargo new`, `cargo run` und `cargo check` zusammenpassen.
> - Wie du die ersten Zeilen eines Compiler-Fehlers liest.

## Rust installieren

Rust wird mit einem kleinen Werkzeug namens `rustup` installiert. Es installiert den Compiler
(`rustc`) und das Build-Werkzeug (`cargo`) und hält beide auf dem neuesten Stand.

Unter macOS, Linux oder Windows mit WSL gibst du das in einem Terminal ein:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Unter Windows ohne WSL lädst du `rustup-init.exe` von
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install) herunter und führst es aus.
Möglicherweise sollst du zuerst die Visual-Studio-C++-Build-Tools installieren. Folge den
Anweisungen auf dem Bildschirm.

Schließe das Terminal und öffne ein neues. Prüfe dann beide Werkzeuge:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Ausgabe**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Wenn du zwei Versionszeilen siehst, bist du bereit. Wenn du „command not found“ (Befehl nicht
gefunden) siehst, hat das neue Terminal die Installation noch nicht mitbekommen. Schließe es und
öffne ein weiteres.

Außerdem brauchst du einen Text-Editor. [Visual Studio Code](https://code.visualstudio.com/) mit der
Erweiterung *rust-analyzer* ist eine gute, kostenlose Wahl. Er unterstreicht Fehler schon beim
Tippen. Für dieses Buch geht jeder Editor.

## Dein erstes Programm

> **Erst raten.**
>
> Lies dieses Programm. Führe es noch nicht aus. Was erwartest du als Ausgabe? Wie viele Zeilen?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Speichere es in einer Datei namens `main.rs`. Kompiliere es dann und führe es aus:

**Terminal**

``` bash
rustc main.rs
./main
```

Unter Windows führst du statt `./main` die Datei `main.exe` aus.

**Ausgabe**

``` text
Hello, Rust!
This is my first program.
```

Zwei Zeilen, eine für jedes `println!`. Wenn du das geraten hast, liest du Rust schon richtig. Das
macht jeder Teil:

**`fn main() { ... }`** definiert eine *Funktion* namens `main`. Eine Funktion ist ein Code-Block
mit einem Namen. Jedes Rust-Programm beginnt seine Ausführung bei `main`. Die geschweiften Klammern
`{ }` zeigen, wo der Rumpf der Funktion beginnt und endet.

**`println!("...")`** gibt Text aus und springt dann in eine neue Zeile. Das `!` ist wichtig. Es
bedeutet, dass `println!` ein *Makro* ist und keine normale Funktion. Stelle dir ein Makro vorerst
als eine Funktion vor, die besondere Dinge tun darf. Dieses hier nimmt einen Text mit Platzhaltern
`{}` entgegen, die du bald benutzen wirst.

**`;`** beendet eine Anweisung. Fast jede Zeile in einer Funktion endet mit einem Semikolon.

**Einrückung** besteht aus vier Leerzeichen. Rust braucht sie nicht, aber alle benutzen sie, und das
Werkzeug `rustfmt` erledigt sie für dich.

## Cargo erledigt den Rest

`rustc` von Hand aufzurufen funktioniert bei einer einzelnen Datei. Echte Programme bestehen aus
vielen Dateien und benutzen Bibliotheken anderer Leute. Dafür benutzt du `cargo`. Es ist das
Build-Werkzeug, die Paketverwaltung und der Test-Runner von Rust in einem Programm (Abbildung 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Abbildung 4. Von der Quelldatei zum laufenden Programm. rustc prüft deinen Code, bevor es etwas erzeugt. Bestehen die Prüfungen, erhältst du ein Programm. Schlagen sie fehl, erhältst du Meldungen und kein Programm." />
<figcaption aria-hidden="true"><strong>Abbildung 4.</strong> Von der Quelldatei zum laufenden
Programm. rustc prüft deinen Code, bevor es etwas erzeugt. Bestehen die Prüfungen, erhältst du ein
Programm. Schlagen sie fehl, erhältst du Meldungen und kein Programm.</figcaption>
</figure>

Lege ein neues Projekt an:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Ausgabe**

``` text
    Creating binary (application) `hello` package
```

Cargo hat einen Ordner mit dieser Struktur angelegt:

``` text
hello/
├── Cargo.toml     Name, Version und Bibliotheken des Projekts
└── src/
    └── main.rs    dein Code; er gibt schon "Hello, world!" aus
```

Führe es jetzt aus:

**Terminal**

``` bash
cargo run
```

**Ausgabe**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo hat den Code kompiliert, das Programm in einen Ordner namens `target` gelegt und es
ausgeführt. Der Pfad nach `Compiling` zeigt bei dir auf deinen eigenen Ordner. Drei Befehle wirst du
ständig benutzen:

| Befehl                  | Was er tut                                                                                  | Wann du ihn benutzt                                                 |
|-------------------------|---------------------------------------------------------------------------------------------|---------------------------------------------------------------------|
| `cargo run`             | Baut und führt dann aus.                                                                    | Um dein Programm laufen zu sehen.                                   |
| `cargo check`           | Prüft den Code, baut aber kein Programm.                                                    | Beim Schreiben. Er ist viel schneller.                              |
| `cargo build --release` | Baut ein Programm, das länger zum Bauen braucht, aber schneller läuft, in `target/release`. | Wenn du ein Programm weitergeben oder seine Laufzeit messen willst. |

> **Tipp.**
>
> Gewöhne dir an, nach jeweils ein paar Zeilen `cargo check` auszuführen. Der Compiler gibt dir
> sofort Rückmeldung, solange die Änderung dir noch frisch im Kopf ist.

> **Kommst du aus einer anderen Sprache?.**
>
> - **Python und JavaScript:** Rust wird *im Voraus* kompiliert. Du baust zuerst und führst dann das
>   Ergebnis aus. Es gibt keine Read-Eval-Schleife, aber `cargo check` liefert dir eine ähnlich
>   schnelle Antwort.
> - **Java und C#:** Es gibt keine virtuelle Maschine. Dein Programm ist nativer Maschinen-Code.
> - **C und C++:** `cargo` ersetzt auf einen Schlag `make`, `cmake` und eine Paketverwaltung. Rust
>   hat keine Header-Dateien.

## Dein erster Fehler

Der Compiler von Rust ist streng. Am Anfang nervt das. Nach einer Woche fühlt es sich an, als würde
ein aufmerksamer Freund dir über die Schulter schauen. Lernen wir ihn kennen.

> **Erst raten.**
>
> Hier ist ein Programm mit einem Fehler. Wo, glaubst du, liegt der Fehler? Was, glaubst du, wird
> der Compiler sagen?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Führe `cargo run` oder `cargo check` aus. Du bekommst Folgendes:

**Das sagt der Compiler**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Lies einen Fehler von oben nach unten. Jeder Rust-Fehler hat dieselben vier Teile:

1.  **Eine Überschrift.** `error: expected ';', found 'println'`. Sie sagt, was schiefgelaufen ist.
2.  **Eine Stelle.** `--> src/main.rs:2:20` bedeutet: Datei `src/main.rs`, Zeile 2, Spalte 20.
3.  **Der Code, mit Markierungen darunter.** Das `^` zeigt auf die genaue Stelle. Hier steht es
    direkt hinter `println!("one")`, wo ein Semikolon hingehört.
4.  **Ein Vorschlag.** `help: add ';' here`. Der Compiler nennt dir oft die Lösung.

Behebe den Fehler, indem du das Semikolon einfügst. Fertig. Die Fähigkeit besteht nicht darin,
Fehler zu vermeiden. Die Fähigkeit besteht darin, die erste Zeile zu lesen, die Stelle zu finden und
anzusehen, was die Markierungen sagen. Das üben wir in jedem Kapitel.

## Probier es aus

> **Probier es aus.**
>
> 1.  Ändere den Text des ersten `println!` und führe das Programm noch einmal aus.
> 2.  Füge eine dritte Zeile hinzu, die deinen Namen ausgibt.
> 3.  Lösche absichtlich ein schließendes Anführungszeichen `"` und führe `cargo check` aus. Lies
>     den Fehler. Ist er so klar wie der mit dem Semikolon?
> 4.  Lösche das `!` hinter einem `println`. Was schlägt der Compiler vor?

## Bau es selbst

> **Bau es selbst.**
>
> Schreibe ein Programm, das eine dreizeilige Karte ausgibt:
>
> ``` text
> Name: <dein Name>
> Ich lerne: Rust
> Weil: <ein Grund>
> ```
>
> Beginne mit `cargo new card`. Du brauchst nur `println!`. Wenn es nicht kompiliert, lies die erste
> Zeile des Fehlers und sieh dir die Zeilennummer an.

## Teste dich

> **Teste dich.**
>
> 1.  Was ist der Unterschied zwischen `rustc` und `cargo`?
> 2.  Welcher Befehl prüft deinen Code schnell, ohne ein Programm zu bauen?
> 3.  Was sagt dir das `!` in `println!`?
> 4.  Ein Compiler-Fehler endet mit `--> src/main.rs:7:5`. Was bedeuten `7` und `5`?
> 5.  Warum weigert sich Rust, ein Programm zu bauen, das einen Fehler hat, und sei er noch so
>     klein?
>
> [Die Antworten stehen am Ende des Buches.](answers.md#answers-01-hello-cargo)

> **Zusammenfassung.**
>
> - `rustup` installiert Rust. `cargo new` legt ein Projekt an. `cargo run` führt es aus.
> - Jedes Programm beginnt bei `fn main`. `println!` gibt eine Zeile aus.
> - `cargo check` ist der schnelle Weg, den Compiler zu fragen, was er denkt.
> - Ein Compiler-Fehler hat eine Überschrift, eine Stelle, markierten Code und oft eine Lösung. Lies
>   ihn von oben nach unten.
