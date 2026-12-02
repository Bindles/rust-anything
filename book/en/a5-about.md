# About this book

<div class="lede">

How Rust for Everyone was made, what it is based on, how sure we are, and what we could not check.
We think a book that teaches should also show its own working.

</div>

## What it is based on

- **The official Rust documentation.** *The Rust Programming Language* (the copy that ships with
  Rust 1.97) was used to plan the order and coverage. We went through its table of contents and the
  headings of every chapter from 1 to 10, and read the chapters on ownership and borrowing closely,
  since that is where beginners struggle most. We did not read every page. The examples in this book
  are our own, and every one was run.
- **Anthropic’s article [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (November 2026). We used it in
  two ways. The results in *Read this first* come from it, and the numbers (about 70% less CPU per
  request, more than 80% less memory per request, about 20% lower median time to first token) were
  checked against the page twice. We also learned from how it is written: plain headings, one figure
  per idea, numbered figures that are mentioned in the text, captions that state the takeaway,
  honest notes about what a figure does not show, and a calm tone with real numbers.
- **Research on how beginners learn.** Described below.

Rust for Everyone is a book by [Rust Anything](https://rustanything.ai), the toolkit that moves an
app to Rust one piece at a time and checks that it still behaves the same. It is not affiliated with
Anthropic, the Rust Foundation, the Rust project or Brown University.

## The teaching method, and the evidence

We picked a method before writing, from the research below. Where the evidence is thin, we say so.

| Principle                                                             | What we did                                                                                                                        | Main source                                                                                                                | How strong                                                                                                                                                                                                                                                                |
|-----------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Practice testing and spacing beat re-reading.                         | *Check yourself* in every chapter, with questions from earlier chapters mixed in. Answers are at the back, not under the question. | Dunlosky, Rawson, Marsh, Nathan and Willingham (2013), *Psychological Science in the Public Interest*                      | Practice testing and spacing were rated “high utility” in that review. It mostly studied facts, not programming. Mixing old questions in is interleaving, which has weaker support.                                                                                       |
| Read and predict code before writing it.                              | The *Predict first* boxes, then *Try it*, then *Make it*.                                                                          | Sentance, Waite and Kallia (2019), the PRIMM approach, *Computer Science Education*                                        | A well-motivated framework. Classroom evaluations were positive, but as far as we saw they were not controlled trials.                                                                                                                                                    |
| Novices learn from worked examples, and the benefit fades with skill. | Full examples early, longer open exercises later.                                                                                  | Sweller’s cognitive load theory (we did not re-check which paper to cite); Kalyuga (2007), *Educational Psychology Review* | Well established for novices, and the benefit reverses as skill grows. We read only the abstracts.                                                                                                                                                                        |
| Labelling the steps of an example helps people solve new problems.    | Walkthroughs name each part of the code in order.                                                                                  | Margulieux, Catrambone and Guzdial (2016), *Computer Science Education*                                                    | Promising for beginners in programming.                                                                                                                                                                                                                                   |
| Teach the mental model, not just the syntax.                          | Stack and heap pictures, and the same ownership pictures reused in every chapter.                                                  | Sorva (2013), *ACM Transactions on Computing Education*, on “notional machines”                                            | A well-cited review that argues the case. It is not an experiment. We read the abstract.                                                                                                                                                                                  |
| Ownership needs a model, and a permissions view helps.                | [Chapter 5](05-borrowing.md) explains borrowing as permissions that a borrow takes away and gives back.                            | Crichton, Gray and Krishnamurthi (2023), OOPSLA                                                                            | One study by the model’s own authors, reporting better scores on an ownership test (an effect of moderate size) for readers of the rewritten chapter. As we understand it from summaries, it compared readers of two versions of the book and was not a randomised trial. |
| Many readers of the official Rust book stop at ownership.             | [Chapters 4](04-ownership.md) and [5](05-borrowing.md) get the most care, the most pictures and the most practice.                 | Crichton and Krishnamurthi (2024), OOPSLA, a study of more than 60,000 readers                                             | One large study. Zhu et al. (2022), ICSE, studied what Rust programmers find hard, but we could not read its findings, so we do not rely on it for this.                                                                                                                  |
| Reordering code is efficient practice.                                | *Put the lines in order*, with no extra lines.                                                                                     | Hou, Ericson and Wang (2023), ITiCSE; Harms, Chen and Kelleher (2016), ICER                                                | Parsons problems gave the same learning faster, not more learning, in undergraduates. Extra “distractor” lines cost efficiency for young novices, although later work disagrees. We left them out to keep things simple.                                                  |
| Compiler errors can teach, but the evidence is mixed.                 | Every error is real, then explained with the idea behind it, not just the message.                                                 | Becker (2016); Pettit and Homer (2017)                                                                                     | Mixed: one found fewer errors, the other no benefit, both with Java beginners. We found no study of it for Rust.                                                                                                                                                          |

### What we could not check

The sandbox used to write this book could read search results and some web pages, but not the full
text of most of the papers, and not the Brown edition of the Rust book. So:

- We read **abstracts and summaries** for the papers above, and not every full paper. Figures from
  them are second-hand, and this book does not quote any.
- We have **not read the Brown edition** of the book. What we say about it comes from the research
  papers that describe it.
- **No study tested this exact combination of methods.** The chapter pattern is our own design from
  the parts above. If it works for you, or does not, we would like to know.
- The claim that Rust is harder to learn than some languages comes from surveys of learners. It is a
  perception, and it may differ for you.

## How the code was checked

Every program in this book was compiled with a real compiler and, where it ends normally, run, and
the output was compared with the text. The same program that builds the book does this, and it fails
the build if anything differs. In numbers:

- Programs that must compile and give the printed output: checked by running them.
- Programs that must fail: checked to fail, and every line of the error shown in the book must
  appear in the real compiler’s message. We shortened long messages but never changed a line.
- Programs that must panic or fail a test: checked the same way.
- A handful of examples need something outside one file: a second file, a crate from the internet,
  or `cargo test` output. We built those as real Cargo projects and ran them. Their output in the
  book is what they printed.

The versions used: `rustc 1.97.0` and `cargo 1.97.0`, edition 2024, on 64-bit Linux. Two figures use
measured numbers and say so in their captions: the sizes of types (Figure 5) and the growth of a
`Vec` (Figure 13). The growth numbers are an implementation detail of the standard library and may
change in other versions.

## How it was built

The book is written in Markdown, one file for each chapter. A small build script turns it into four
forms: a PDF, a single web page that works offline, an e-book (EPUB), and plain Markdown pages in
the style of the rust-anything documentation. The figures are drawn by a script as SVG files, with a
dark version for readers who use dark mode. Fonts are IBM Plex Sans and IBM Plex Mono (SIL Open Font
License) with a serif for headings.

## Errors and corrections

If you find a mistake, a sentence that confused you, or an example that no longer compiles with a
newer Rust, that is a bug in the book. The build script makes it easy to fix: change the Markdown,
run the build, and every example is checked again.

## Author

Written by [erKam Yaman](https://github.com/erkamyaman), made in Türkiye. Find the author and the
project here:

| Where            | Link                                                                       |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
