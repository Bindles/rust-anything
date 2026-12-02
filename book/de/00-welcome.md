<!-- i18n: source=698390e4 status=draft -->

# Zuerst lesen

<div class="lede">

Rust ist eine Sprache, die ganze Arten von Fehlern abfängt, bevor dein Programm überhaupt läuft.
Dieses Buch bringt dir den Teil von Rust bei, den du für echte Programme brauchst: in einfachen
Worten, eine Idee nach der anderen.

</div>

## Für wen dieses Buch ist

Dieses Buch ist für zwei Gruppen gedacht.

- **Du bist neu im Programmieren.** Nichts hier setzt voraus, dass du schon einmal Code geschrieben
  hast. Jedes neue Wort wird erklärt, sobald es zum ersten Mal vorkommt, und hinten gibt es ein
  Glossar.
- **Du kannst schon in einer anderen Sprache programmieren.** Du kommst schneller voran. Achte auf
  die Kästen mit dem Titel *Kommst du aus einer anderen Sprache?* Sie vergleichen Rust mit Python,
  JavaScript, Java und C oder C++.

Das fortgeschrittene Material lassen wir weg. Du begegnest hier weder `unsafe`-Code noch asynchroner
Programmierung, noch selbst geschriebenen Makros, noch Threads, noch den vollständigen Regeln der
Lebensdauern (*lifetimes*). Sie sind echt und nützlich, aber leichter, wenn sich die Grundlagen
schon natürlich anfühlen. [Anhang D](a4-next-steps.md) listet sie als deine nächsten Schritte auf.

Wenn du fertig bist, kannst du die meisten Rust-Programme für Einsteiger lesen, kleine Programme für
die Befehlszeile schreiben und die Fehlermeldungen verstehen, die der Compiler dir gibt. Diese
letzte Fähigkeit ist die wichtigste. In Rust ist der Compiler ein strenger Lehrer, und du wirst viel
Zeit damit verbringen, mit ihm zu reden.

## Warum überhaupt Rust lernen?

Die meisten Programme sind in einer Sprache geschrieben, die vor dem Start sehr wenig prüft. Fehler
findest du später, nämlich dann, wenn jemand sie beim Benutzen des Programms findet. Rust prüft mehr
im Voraus. Es weigert sich, ein Programm zu bauen, das freigegebenen Speicher lesen könnte oder
einen Wert ändert, während jemand anderes ihn liest. Dadurch werden die ersten Wochen schwerer und
die späteren Jahre ruhiger.

Ein aktuelles Beispiel kommt von Anthropic. Das Entwicklungsteam hat die Messages API, den Dienst
hinter Claude, von Python nach Rust umgezogen. Laut Team braucht die Rust-Version etwa 70 % weniger
CPU pro Anfrage und mehr als 80 % weniger Speicher pro Anfrage, und die mittlere Zeit bis zum ersten
Token (der Median) sank um etwa 20 % (Abbildung 1). Es lohnt sich, den Artikel ganz zu lesen:
[Migrating the Claude API to Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Abbildung 1. Gemeldete Ergebnisse von Anthropics Umstieg von Python auf Rust. Die Zeilen wurden in verschiedenen Zeiträumen und an verschiedenen Orten gemessen; lies sie deshalb als drei getrennte Ergebnisse, nicht als eine Gesamtnote." />
<figcaption aria-hidden="true"><strong>Abbildung 1.</strong> Gemeldete Ergebnisse von Anthropics
Umstieg von Python auf Rust. Die Zeilen wurden in verschiedenen Zeiträumen und an verschiedenen
Orten gemessen; lies sie deshalb als drei getrennte Ergebnisse, nicht als eine
Gesamtnote.</figcaption>
</figure>

Sei vorsichtig mit dieser Geschichte. Sie beschreibt einen sehr großen Dienst, geschrieben und
geprüft von einem großen Team, und das Team sagt, dass nicht das Schreiben des Rust-Codes schwer
war. Schwer war der Beweis, dass sich der neue Code genau wie der alte verhält. Für die meisten, die
dieses Buch lesen, ist Geschwindigkeit nicht der Hauptgrund, Rust zu lernen. Die Hauptgründe sind
einfacher:

- **Weniger Überraschungen.** Ganze Familien von Fehlern können in sicherem Rust nicht auftreten.
- **Gute Fehlermeldungen.** Der Compiler sagt dir, was falsch ist, und oft auch, wie du es behebst.
- **Ein Werkzeug für alles.** `cargo` baut, führt aus, testet und verwaltet Bibliotheken.
- **Es läuft überall.** Befehlszeilenwerkzeuge, Webserver, Spiele, Handys und der Browser.

Es stimmt außerdem, dass Rust schwerer zu lernen ist als Python oder JavaScript. Untersuchungen zu
Menschen, die Rust lernen, darunter eine Studie mit mehr als 60 000 Leserinnen und Lesern des
offiziellen Rust-Buchs, zeigen: An Besitz (*ownership*) und Ausleihe (*borrowing*), dem Thema von
Teil II, hören viele auf oder tun sich schwer. Deshalb gehen wir dort am sorgfältigsten vor.

## Wie dieses Buch lehrt

Wir haben uns keine Lehrmethode ausgedacht. Wir haben gelesen, was nach der Forschung für Einsteiger
funktioniert, und es angewendet. Hier die Kurzfassung. Die vollständige Liste mit Quellen und der
Angabe, wie sicher wir uns bei jedem Punkt sind, steht in [Anhang E](a5-about.md).

1.  **Rate, bevor du hinsiehst.** Du sagst voraus, was ein Programm tut, und führst es dann aus.
    Selbst eine falsche Vermutung sorgt dafür, dass die richtige Antwort hängen bleibt. In der
    Didaktik heißt das *Predict, Run, Investigate, Modify, Make* (Vorhersagen, Ausführen,
    Untersuchen, Verändern, Selbst machen), kurz PRIMM.
2.  **Lerne an ausgearbeiteten Beispielen, dann blende sie aus.** Einsteiger lernen mehr aus einem
    fertigen Beispiel, bei dem jeder Schritt beschriftet ist, als von einer leeren Seite. Wenn du
    besser wirst, werden die Beispiele kürzer und die Aufgaben länger.
3.  **Teste dich und kehre zu alten Ideen zurück.** Etwas aus dem Gedächtnis abzurufen bringt dir
    mehr bei, als es noch einmal zu lesen. Jede Fragenreihe mischt neue Ideen mit alten.
4.  **Zeichne die Maschine.** Viele Fehler entstehen durch ein falsches Bild davon, was der Computer
    tut. Wir zeichnen den Speicher früh, und wir benutzen die gleichen Bilder immer wieder.
5.  **Sieh Fehler als Information.** Du siehst echte Compiler-Fehler, direkt aus dem Compiler
    kopiert, und jeder Teil wird erklärt.

Jede Idee durchläuft dieselben sechs Schritte (Abbildung 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Abbildung 2. Der Ablauf, der in jedem Abschnitt benutzt wird. In Schritt 1 und 5 sollst du dich erinnern oder raten, bevor du die Antwort siehst. Das ist Absicht." />
<figcaption aria-hidden="true"><strong>Abbildung 2.</strong> Der Ablauf, der in jedem Abschnitt
benutzt wird. In Schritt 1 und 5 sollst du dich erinnern oder raten, bevor du die Antwort siehst.
Das ist Absicht.</figcaption>
</figure>

## Wie du ein Kapitel liest

Jedes Kapitel beginnt mit einer kurzen Liste dessen, was du lernst. Danach sagen dir die Kästen, was
du tun sollst.

| Kasten                                   | Was er von dir verlangt                                                            |
|------------------------------------------|------------------------------------------------------------------------------------|
| **Erst raten**                           | Halte an. Sage oder schreibe, was deiner Meinung nach passiert. Lies dann weiter.  |
| **Probier es aus**                       | Ändere das Beispiel und führe es noch einmal aus. Es kaputt zu machen ist erlaubt. |
| **Bau es selbst**                        | Schreibe ein kleines Programm aus einer leeren Datei. Hinweise sind dabei.         |
| **Teste dich**                           | Antworte aus dem Gedächtnis. Die Antworten stehen hinten im Buch.                  |
| **Achtung**                              | Ein Fehler, den viele Lernende machen.                                             |
| **Kommst du aus einer anderen Sprache?** | Ein Vergleich für alle, die schon programmieren können.                            |
| **Zusammenfassung**                      | Eine kurze Liste zum Merken, oft mit einem Bild.                                   |

Manche Kapitel haben außerdem *Bring die Zeilen in die richtige Reihenfolge*: ein kurzes Programm,
dessen Zeilen durcheinandergewürfelt sind. Du findest die Reihenfolge heraus. Es gibt keine Tricks
und keine überzähligen Zeilen.

Überspringe die Kästen nicht. Nur zu lesen fühlt sich leicht an und bringt wenig. Die Kästen fühlen
sich schwerer an, und dort lernst du.

## Die Beispiele ausführen

Jedes Code-Beispiel in diesem Buch wurde mit einem echten Rust-Compiler (Version 1.97, Edition 2024)
kompiliert und ausgeführt, bevor es gedruckt wurde. Wenn ein Beispiel eine Ausgabe zeigt, hat das
Programm genau diese Ausgabe erzeugt. Wenn es einen Fehler zeigt, hat der Compiler genau diesen
Fehler ausgegeben.

Du kannst jedes Beispiel mit der Maus kopieren, musst es aber nicht. In der Web-Ausgabe hat jeder
Code-Block einen Kopieren-Knopf. Der Ordner `code/` neben diesem Buch enthält jedes Programm als
Datei, sodass du es in deinem Editor öffnen kannst.

Terminal-Befehle stehen für sich allein, ohne `$` davor, damit du sie direkt in ein Terminal
einfügen kannst. Ihre Ausgabe steht in einem eigenen Kasten darunter.

**Terminal**

``` bash
rustc --version
```

**Ausgabe**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Deine Versionsnummer wird anders sein, und das ist in Ordnung. Jede Version ab 1.85 funktioniert mit
diesem Buch.

## Der Weg

Es gibt dreizehn Kapitel in vier Teilen (Abbildung 3). Nach [Kapitel 7](07-enums-and-match.md)
kannst du schon nützliche Programme schreiben. Die [Kapitel 8](08-collections.md) bis
[13](13-project-wordfreq.md) machen aus diesen Ideen echte Werkzeuge, und [Kapitel
13](13-project-wordfreq.md) baut eines von Anfang bis Ende.

<figure>
<img src="figures/book-map.svg"
alt="Abbildung 3. Der Weg durch dieses Buch. Die Kapitel 4 und 5 solltest du langsam angehen." />
<figcaption aria-hidden="true"><strong>Abbildung 3.</strong> Der Weg durch dieses Buch. Die Kapitel
4 und 5 solltest du langsam angehen.</figcaption>
</figure>

> **Tipp.**
>
> Plane lieber jeden Tag eine kurze Einheit ein als einmal pro Woche eine lange. Das Abrufen aus dem
> Gedächtnis wirkt am besten, wenn zwischen den Versuchen etwas Zeit vergeht. Zwanzig bis vierzig
> Minuten am Tag reichen.

Wenn du so weit bist, blättere um und installiere Rust.
