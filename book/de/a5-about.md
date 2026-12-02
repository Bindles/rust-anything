<!-- i18n: source=3a447e01 status=draft -->

# Über dieses Buch

<div class="lede">

Wie „Rust für alle“ entstanden ist, worauf es beruht, wie sicher wir uns sind und was wir nicht
prüfen konnten. Wir finden, dass ein Buch, das etwas beibringt, auch seinen eigenen Arbeitsweg
zeigen sollte.

</div>

## Worauf es beruht

- **Die offizielle Rust-Dokumentation.** *The Rust Programming Language* (die Fassung, die mit Rust
  1.97 ausgeliefert wird) diente dazu, Reihenfolge und Umfang zu planen. Wir sind das
  Inhaltsverzeichnis und die Überschriften jedes Kapitels von 1 bis 10 durchgegangen und haben die
  Kapitel über Besitz und Ausleihe genau gelesen, denn dort tun sich Einsteiger am schwersten. Wir
  haben nicht jede Seite gelesen. Die Beispiele in diesem Buch sind unsere eigenen, und jedes wurde
  ausgeführt.
- **Der Artikel von Anthropic [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (November 2026). Wir haben ihn
  auf zwei Arten benutzt. Die Ergebnisse in *Zuerst lesen* stammen daraus, und die Zahlen (etwa 70 %
  weniger CPU pro Anfrage, mehr als 80 % weniger Speicher pro Anfrage, etwa 20 % niedrigere mittlere
  Zeit bis zum ersten Token) wurden zweimal mit der Seite abgeglichen. Außerdem haben wir daraus
  gelernt, wie er geschrieben ist: schlichte Überschriften, eine Abbildung pro Idee, nummerierte
  Abbildungen, die im Text erwähnt werden, Bildunterschriften, die die Kernaussage nennen, ehrliche
  Hinweise darauf, was eine Abbildung nicht zeigt, und ein ruhiger Ton mit echten Zahlen.
- **Forschung dazu, wie Einsteiger lernen.** Siehe unten.

„Rust für alle“ ist ein Buch von [Rust Anything](https://rustanything.ai), dem Werkzeug, das eine
App Stück für Stück nach Rust bringt und prüft, dass sie sich weiterhin gleich verhält. Es steht in
keiner Verbindung zu Anthropic, zur Rust Foundation, zum Rust-Projekt oder zur Brown University.

## Die Lehrmethode und die Belege

Wir haben uns vor dem Schreiben anhand der unten genannten Forschung für eine Methode entschieden.
Wo die Belege dünn sind, sagen wir es.

| Prinzip                                                                                           | Was wir getan haben                                                                                                                | Hauptquelle                                                                                                                                                     | Wie belastbar                                                                                                                                                                                                                                                                                                               |
|---------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Übungstests und zeitlich verteiltes Lernen schlagen erneutes Lesen.                               | *Teste dich* in jedem Kapitel, mit eingemischten Fragen aus früheren Kapiteln. Die Antworten stehen hinten, nicht unter der Frage. | Dunlosky, Rawson, Marsh, Nathan und Willingham (2013), *Psychological Science in the Public Interest*                                                           | Übungstests und verteiltes Lernen wurden in dieser Übersicht als „von hohem Nutzen“ eingestuft. Sie untersuchte meist Faktenwissen, nicht das Programmieren. Das Einmischen alter Fragen ist Interleaving, das weniger gut belegt ist.                                                                                      |
| Code lesen und vorhersagen, bevor man ihn schreibt.                                               | Die Kästen *Erst raten*, dann *Probier es aus*, dann *Bau es selbst*.                                                              | Sentance, Waite und Kallia (2019), der PRIMM-Ansatz, *Computer Science Education*                                                                               | Ein gut begründetes Rahmenwerk. Auswertungen im Unterricht fielen positiv aus, waren aber nach allem, was wir gesehen haben, keine kontrollierten Studien.                                                                                                                                                                  |
| Einsteiger lernen aus ausgearbeiteten Beispielen, und der Nutzen schwindet mit wachsendem Können. | Früh vollständige Beispiele, später längere offene Aufgaben.                                                                       | Swellers Theorie der kognitiven Belastung (wir haben nicht noch einmal geprüft, welche Arbeit zu zitieren ist); Kalyuga (2007), *Educational Psychology Review* | Für Einsteiger gut belegt, und der Nutzen kehrt sich mit wachsendem Können um. Wir haben nur die Zusammenfassungen gelesen.                                                                                                                                                                                                 |
| Wer die Schritte eines Beispiels benennt, löst neue Aufgaben besser.                              | Die Durchgänge benennen jeden Teil des Codes der Reihe nach.                                                                       | Margulieux, Catrambone und Guzdial (2016), *Computer Science Education*                                                                                         | Vielversprechend für Programmiereinsteiger.                                                                                                                                                                                                                                                                                 |
| Das mentale Modell lehren, nicht nur die Syntax.                                                  | Bilder von Stack und Heap, und dieselben Besitz-Bilder in jedem Kapitel wiederverwendet.                                           | Sorva (2013), *ACM Transactions on Computing Education*, über „notional machines“                                                                               | Eine viel zitierte Übersichtsarbeit, die dafür argumentiert. Sie ist kein Experiment. Wir haben die Zusammenfassung gelesen.                                                                                                                                                                                                |
| Der Besitz braucht ein Modell, und eine Sicht in Form von Rechten hilft.                          | [Kapitel 5](05-borrowing.md) erklärt die Ausleihe als Rechte, die eine Ausleihe wegnimmt und zurückgibt.                           | Crichton, Gray und Krishnamurthi (2023), OOPSLA                                                                                                                 | Eine Studie der Autoren des Modells selbst, die bessere Ergebnisse in einem Besitz-Test berichtet (ein Effekt mittlerer Größe) für Leserinnen und Leser des neu geschriebenen Kapitels. Soweit wir es aus Zusammenfassungen verstehen, verglich sie Lesende zweier Fassungen des Buches und war keine randomisierte Studie. |
| Viele Leserinnen und Leser des offiziellen Rust-Buches hören beim Besitz auf.                     | [Kapitel 4](04-ownership.md) und [5](05-borrowing.md) bekommen die meiste Sorgfalt, die meisten Bilder und die meiste Übung.       | Crichton und Krishnamurthi (2024), OOPSLA, eine Studie mit mehr als 60 000 Lesenden                                                                             | Eine große Studie. Zhu et al. (2022), ICSE, untersuchte, was Menschen, die Rust programmieren, schwerfällt, aber wir konnten ihre Ergebnisse nicht lesen, deshalb stützen wir uns dafür nicht auf sie.                                                                                                                      |
| Code umzusortieren ist effiziente Übung.                                                          | *Bring die Zeilen in die richtige Reihenfolge*, ohne zusätzliche Zeilen.                                                           | Hou, Ericson und Wang (2023), ITiCSE; Harms, Chen und Kelleher (2016), ICER                                                                                     | Parsons-Aufgaben brachten bei Studierenden denselben Lernerfolg schneller, nicht mehr Lernerfolg. Zusätzliche „Distraktor“-Zeilen kosteten bei jungen Einsteigern Effizienz, obwohl spätere Arbeiten widersprechen. Wir haben sie weggelassen, um es einfach zu halten.                                                     |
| Compiler-Fehler können lehren, aber die Belege sind gemischt.                                     | Jeder Fehler ist echt und wird dann mit der Idee dahinter erklärt, nicht nur mit der Meldung.                                      | Becker (2016); Pettit und Homer (2017)                                                                                                                          | Gemischt: Eine Studie fand weniger Fehler, die andere keinen Nutzen, beide mit Java-Einsteigern. Zu Rust haben wir keine Studie gefunden.                                                                                                                                                                                   |

### Was wir nicht prüfen konnten

Die Sandbox, in der dieses Buch geschrieben wurde, konnte Suchergebnisse und einige Webseiten lesen,
aber nicht den Volltext der meisten Arbeiten und auch nicht die Brown-Ausgabe des Rust-Buches.
Deshalb gilt:

- Wir haben für die genannten Arbeiten **Zusammenfassungen und Übersichten** gelesen, nicht jede
  vollständige Arbeit. Zahlen daraus sind aus zweiter Hand, und dieses Buch zitiert keine.
- Wir haben die **Brown-Ausgabe** des Buches **nicht gelesen**. Was wir über sie sagen, stammt aus
  den Forschungsarbeiten, die sie beschreiben.
- **Keine Studie hat genau diese Kombination von Methoden getestet.** Das Kapitelmuster ist unser
  eigener Entwurf aus den oben genannten Teilen. Wenn es für dich funktioniert oder nicht, würden
  wir es gern wissen.
- Die Behauptung, Rust sei schwerer zu lernen als manche andere Sprachen, stammt aus Umfragen unter
  Lernenden. Sie ist eine Wahrnehmung und kann bei dir anders sein.

## Wie der Code geprüft wurde

Jedes Programm in diesem Buch wurde mit einem echten Compiler kompiliert und, wo es normal endet,
ausgeführt, und die Ausgabe wurde mit dem Text verglichen. Dasselbe Programm, das das Buch baut,
erledigt das, und es lässt den Bau scheitern, wenn etwas abweicht. In Zahlen:

- Programme, die kompilieren müssen und die abgedruckte Ausgabe liefern: durch Ausführen geprüft.
- Programme, die scheitern müssen: auf Scheitern geprüft, und jede Zeile des im Buch gezeigten
  Fehlers muss in der Meldung des echten Compilers vorkommen. Wir haben lange Meldungen gekürzt,
  aber nie eine Zeile verändert.
- Programme, die eine Panic auslösen oder einen Test scheitern lassen müssen: auf dieselbe Weise
  geprüft.
- Eine Handvoll Beispiele braucht etwas außerhalb einer einzelnen Datei: eine zweite Datei, ein
  Crate aus dem Internet oder die Ausgabe von `cargo test`. Wir haben sie als echte Cargo-Projekte
  gebaut und ausgeführt. Ihre Ausgabe im Buch ist das, was sie ausgegeben haben.

Die benutzten Versionen: `rustc 1.97.0` und `cargo 1.97.0`, Edition 2024, auf 64-Bit-Linux. Zwei
Abbildungen verwenden gemessene Zahlen und sagen das in ihren Bildunterschriften: die Größen von
Typen (Abbildung 5) und das Wachstum eines `Vec` (Abbildung 13). Die Wachstumszahlen sind ein
Implementierungsdetail der Standardbibliothek und können sich in anderen Versionen ändern.

## Wie es gebaut wurde

Das Buch ist in Markdown geschrieben, eine Datei pro Kapitel. Ein kleines Build-Skript macht daraus
vier Formen: ein PDF, eine einzelne Webseite, die offline funktioniert, ein E-Book (EPUB) und
schlichte Markdown-Seiten im Stil der Dokumentation von Rust Anything. Die Abbildungen zeichnet ein
Skript als SVG-Dateien, mit einer dunklen Fassung für alle, die den Dunkelmodus benutzen. Die
Schriften sind IBM Plex Sans und IBM Plex Mono (SIL Open Font License) mit einer Serifenschrift für
Überschriften.

## Fehler und Korrekturen

Wenn du einen Fehler findest, einen Satz, der dich verwirrt hat, oder ein Beispiel, das mit einem
neueren Rust nicht mehr kompiliert, dann ist das ein Fehler im Buch. Das Build-Skript macht die
Korrektur leicht: Ändere das Markdown, führe den Build aus, und jedes Beispiel wird erneut geprüft.

## Autor

Geschrieben von [erKam Yaman](https://github.com/erkamyaman), hergestellt in Türkiye. Hier findest
du den Autor und das Projekt:

| Wo               | Link                                                                       |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
