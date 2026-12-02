# Read this first

<div class="lede">

Rust is a language that catches whole kinds of bugs before your program ever runs. This book teaches
the part of Rust you need to write real programs, in plain English, one idea at a time.

</div>

## Who this book is for

This book is for two kinds of reader.

- **You are new to programming.** Nothing here assumes you have written code before. Every new word
  is explained the first time it appears, and there is a glossary at the back.
- **You can already program in another language.** You will move faster. Look for the boxes called
  *Coming from another language?* They compare Rust with Python, JavaScript, Java and C or C++.

We stop before the advanced material. You will not meet `unsafe` code, async programming, macros you
write yourself, threads, or the full rules of lifetimes. They are real and useful, but they are
easier once the basics feel natural. [Appendix D](a4-next-steps.md) lists them as your next steps.

When you finish, you will be able to read most beginner Rust code, write small command-line
programs, and understand the error messages the compiler gives you. That last skill matters most. In
Rust, the compiler is a strict teacher, and you will spend a lot of time talking to it.

## Why learn Rust at all?

Most programs are written in a language that checks very little before they run. You find mistakes
later, when a user finds them. Rust checks more up front. It refuses to build a program that could
read freed memory, or change a value while someone else is reading it. That makes the first weeks
harder and the later years calmer.

A recent example comes from Anthropic. Its engineering team moved the Messages API, the service
behind Claude, from Python to Rust. The team reports that the Rust version uses about 70% less CPU
per request and more than 80% less memory per request, and that median time to first token fell by
about 20% (Figure 1). The article is worth reading in full: [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Figure 1. Reported results of Anthropic’s move from Python to Rust. The rows were measured over different periods and in different places, so read them as three separate results, not one score." />
<figcaption aria-hidden="true"><strong>Figure 1.</strong> Reported results of Anthropic’s move from
Python to Rust. The rows were measured over different periods and in different places, so read them
as three separate results, not one score.</figcaption>
</figure>

Be careful with this story. It describes a very large service, written and checked by a large team,
and the team says the hard part was not writing the Rust. The hard part was proving that the new
code behaved exactly like the old. For most readers of this book, speed is not the main reason to
learn Rust. The main reasons are simpler:

- **Fewer surprises.** Whole families of bugs cannot happen in safe Rust.
- **Good error messages.** The compiler tells you what is wrong and often how to fix it.
- **One tool for everything.** `cargo` builds, runs, tests and manages libraries.
- **It runs everywhere.** Command-line tools, web servers, games, phones, and the browser.

It is also fair to say that Rust is harder to learn than Python or JavaScript. Research on Rust
learners, including a study of more than 60,000 readers of the official Rust book, finds that
ownership and borrowing, the subject of Part II, is where many people stop or struggle. So this book
spends the most care there.

## How this book teaches

We did not guess at a teaching method. We read what research says works for beginners and used it.
Here is the short version. The full list, with sources and how sure we are of each point, is in
[Appendix E](a5-about.md).

1.  **Guess before you look.** You predict what a program does, then run it. Even a wrong guess
    makes the right answer stick. Educators call this *Predict, Run, Investigate, Modify, Make*
    (PRIMM).
2.  **Study worked examples, then fade.** Beginners learn more from a finished example with each
    step labelled than from a blank page. As you improve, the examples get shorter and the exercises
    get longer.
3.  **Test yourself, and return to old ideas.** Recalling something from memory teaches you more
    than reading it again. Every set of questions mixes new ideas with old ones.
4.  **Draw the machine.** Many mistakes come from a wrong picture of what the computer is doing. We
    draw memory early, and we keep using the same pictures.
5.  **Treat errors as information.** You will see real compiler errors, copied from the compiler,
    with each part explained.

Every idea goes through the same six steps (Figure 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Figure 2. The loop used in every section. Steps 1 and 5 ask you to recall or guess before you see the answer. That is on purpose." />
<figcaption aria-hidden="true"><strong>Figure 2.</strong> The loop used in every section. Steps 1
and 5 ask you to recall or guess before you see the answer. That is on purpose.</figcaption>
</figure>

## How to read a chapter

Each chapter starts with a short list of what you will learn. After that, the boxes tell you what to
do.

| Box                               | What it asks of you                                           |
|-----------------------------------|---------------------------------------------------------------|
| **Predict first**                 | Stop. Say or write what you think happens. Then keep reading. |
| **Try it**                        | Change the example and run it again. Breaking it is allowed.  |
| **Make it**                       | Write a small program from a blank file. Hints are included.  |
| **Check yourself**                | Answer from memory. Answers are at the back of the book.      |
| **Watch out**                     | A mistake that many learners make.                            |
| **Coming from another language?** | A comparison for readers who can already program.             |
| **Recap**                         | A short list to remember, and often one picture.              |

Some chapters also have *Put the lines in order*: a short program with its lines shuffled. You work
out the order. There are no tricks and no extra lines.

Do not skip the boxes. Reading alone feels easy and teaches little. The boxes feel harder, and they
are where you learn.

## Running the examples

Every code example in this book was compiled and run with a real Rust compiler (version 1.97,
edition 2024) before it was printed. If an example shows output, that is the output the program
produced. If it shows an error, that is the error the compiler printed.

You can copy any example with your mouse, and you do not have to. In the web edition, every code
block has a Copy button. The `code/` folder next to this book holds every program as a file, so you
can open it in your editor.

Terminal commands are shown on their own, with no `$` in front, so you can paste them straight into
a terminal. Their output is in a separate box below.

**Terminal**

``` bash
rustc --version
```

**Output**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Your version number will be different, and that is fine. Any release from 1.85 on works with this
book.

## The path

There are thirteen chapters in four parts (Figure 3). You can already write useful programs after
[Chapter 7](07-enums-and-match.md). [Chapters 8](08-collections.md) to [13](13-project-wordfreq.md)
turn those ideas into real tools, and [Chapter 13](13-project-wordfreq.md) builds one from start to
finish.

<figure>
<img src="figures/book-map.svg"
alt="Figure 3. The path through this book. Chapters 4 and 5 are the ones to take slowly." />
<figcaption aria-hidden="true"><strong>Figure 3.</strong> The path through this book. Chapters 4 and
5 are the ones to take slowly.</figcaption>
</figure>

> **Tip.**
>
> Plan for a short session every day instead of one long session each week. Retrieval works best
> when you leave some time between tries. Twenty to forty minutes a day is enough.

When you are ready, turn the page and install Rust.
