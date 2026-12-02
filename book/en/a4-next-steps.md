# Where to go next

<div class="lede">

You have the core of Rust. This page lists what we left out on purpose, in the order most people
meet it, and where to learn each part.

</div>

## What this book left out

| Topic                   | What it is                                                                              | When you will need it                            |
|-------------------------|-----------------------------------------------------------------------------------------|--------------------------------------------------|
| **Lifetimes, in depth** | Structs that hold references, and more than one `'a`.                                   | When a struct needs to borrow instead of own.    |
| **Smart pointers**      | `Box<T>`, `Rc<T>`, `RefCell<T>`: extra ways to own values and share them.               | For trees, graphs and shared state.              |
| **Trait objects**       | `Box<dyn Trait>`: choose the type at run time.                                          | A list of different types that share a trait.    |
| **Threads**             | `std::thread`, channels, `Arc`, `Mutex`.                                                | Doing several things at once on one machine.     |
| **Async**               | `async` / `await` and a runtime such as Tokio.                                          | Network servers and many waiting tasks.          |
| **Macros you write**    | `macro_rules!` and procedural macros.                                                   | Removing repeated code that functions cannot.    |
| **`unsafe`**            | Code where *you* promise what the compiler cannot check.                                | Talking to C libraries, and rare low-level work. |
| **Error libraries**     | `thiserror`, `anyhow`.                                                                  | Larger programs with many kinds of error.        |
| **Useful crates**       | `serde` (read and write data), `clap` (command-line options), `reqwest` (HTTP), `rand`. | Most real projects.                              |

None of these needs more than what you know now to *start*. They are the usual next topics, and you
can take them in whichever order your projects ask for.

## Moving an existing app to Rust

If you already have an app in TypeScript, JavaScript, Python, C, Go, Ruby or Java and want to move
it to Rust, that is what [Rust Anything](https://rustanything.ai) is for. It plans which parts to
port first, records what the original does, and checks that each Rust part gives the same answers
before you switch to it. This book teaches the language. Rust Anything helps you apply it to a real
codebase. The article we mention in *Read this first* describes the same idea at a much larger
scale: keep the old and new side by side, and prove they match.

## Books and courses

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, the official book, often
  called “the book”. We read the official text while writing this one, and it covers lifetimes,
  smart pointers and threads in depth.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. The same book with
  interactive quizzes and extra diagrams of ownership. The research behind it is described in
  [Appendix E](a5-about.md). (We could not open this site while writing, so we link to it without
  having read it.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Short runnable examples for
  every feature.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Small broken programs that you fix, which
  is excellent practice for reading compiler errors.
- **[The standard library documentation](https://doc.rust-lang.org/std/)**. Learn to read it early.
  Every type and method is there, with examples.
- **[docs.rs](https://docs.rs)**. The documentation for every crate on crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Everything about `Cargo.toml` and the
  commands.
- **[The Rust Playground](https://play.rust-lang.org)**. Run a snippet in the browser, with nothing
  to install.

## Project ideas

Build something small each week. A project is the best teacher, and each of these uses only what you
know:

1.  **A to-do list** that saves tasks to a file. (Structs, `Vec`, files, `Result`.)
2.  **A unit converter** with several units. (Enums, `match`, functions.)
3.  **A guessing game** that picks a number. (A crate for random numbers, loops, input.)
4.  **A log summariser** that counts error lines by type. (`HashMap`, iterators, files.)
5.  **A tiny bank** with accounts and transfers. (Structs, `Result`, tests.)

## Ways to keep learning

- **Read other people’s Rust.** Pick a small crate on [docs.rs](https://docs.rs), click *source*,
  and read.
- **Run `cargo clippy` always.** Its suggestions teach you the idioms.
- **Revisit [Chapters 4](04-ownership.md) and [5](05-borrowing.md) in a month.** You will be
  surprised how much clearer they are.
- **Write tests first** for bugs you find.
- **Ask for help with a small example.** Cut your problem down until the compiler error is all that
  is left ([Appendix A](a1-reading-errors.md)), then post it with the full message.

You do not need to know everything to write useful Rust. You need to be able to read the error, and
now you can.
