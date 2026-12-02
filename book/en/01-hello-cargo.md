# Hello, Cargo

<div class="lede">

In this chapter you install Rust, run your first program, and meet the tool you will use every day.
You will also break the program on purpose, so the first error message you see is a friendly one.

</div>

> **What you will learn.**
>
> - How to install Rust and check that it works.
> - What `fn main` and `println!` do.
> - How `cargo new`, `cargo run` and `cargo check` fit together.
> - How to read the first lines of a compiler error.

## Install Rust

Rust is installed with a small tool called `rustup`. It installs the compiler (`rustc`), the build
tool (`cargo`), and keeps them up to date.

On macOS, Linux, or Windows with WSL, run this in a terminal:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows without WSL, download and run `rustup-init.exe` from
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). It may ask you to install
the Visual Studio C++ build tools first. Follow its instructions.

Close the terminal and open a new one. Then check both tools:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Output**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

If you see two version lines, you are ready. If you see “command not found”, the new terminal has
not picked up the install. Close it and open another one.

You also need a text editor. [Visual Studio Code](https://code.visualstudio.com/) with the
*rust-analyzer* extension is a good free choice. It underlines errors as you type. Any editor works
for this book.

## Your first program

> **Predict first.**
>
> Read this program. Do not run it yet. What do you expect it to print? How many lines of output?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Save it in a file called `main.rs`. Then compile it and run it:

**Terminal**

``` bash
rustc main.rs
./main
```

On Windows, run `main.exe` instead of `./main`.

**Output**

``` text
Hello, Rust!
This is my first program.
```

Two lines, one for each `println!`. If you guessed that, you already read Rust correctly. Here is
what each part does.

**`fn main() { ... }`** defines a *function* named `main`. A function is a named block of code.
Every Rust program starts running at `main`. The curly braces `{ }` mark where the function’s body
begins and ends.

**`println!("...")`** prints text, then moves to a new line. The `!` is important. It means
`println!` is a *macro*, not a normal function. For now, think of a macro as a function that is
allowed to do special things. This one accepts a text with `{}` holes in it, which you will use
soon.

**`;`** ends a statement. Almost every line inside a function ends with a semicolon.

**Indentation** is four spaces. Rust does not need it, but everyone uses it, and the tool `rustfmt`
will do it for you.

## Cargo does the rest

Running `rustc` by hand works for one file. Real programs have many files and use other people’s
libraries. For those, you use `cargo`. It is Rust’s build tool, package manager and test runner in
one program (Figure 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Figure 4. From source file to running program. rustc checks your code before it produces anything. If the checks pass you get a program. If they fail you get messages, and no program." />
<figcaption aria-hidden="true"><strong>Figure 4.</strong> From source file to running program. rustc
checks your code before it produces anything. If the checks pass you get a program. If they fail you
get messages, and no program.</figcaption>
</figure>

Make a new project:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Output**

``` text
    Creating binary (application) `hello` package
```

Cargo made a folder with this shape:

``` text
hello/
├── Cargo.toml     the project's name, version and libraries
└── src/
    └── main.rs    your code; it already prints "Hello, world!"
```

Now run it:

**Terminal**

``` bash
cargo run
```

**Output**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo compiled the code, put the program in a folder called `target`, and ran it. The path after
`Compiling` will be your own folder. You will use three commands all the time:

| Command                 | What it does                                                         | When to use it                            |
|-------------------------|----------------------------------------------------------------------|-------------------------------------------|
| `cargo run`             | Builds, then runs.                                                   | To see your program work.                 |
| `cargo check`           | Checks the code but does not build a program.                        | While you write. It is much faster.       |
| `cargo build --release` | Builds a slower-to-build, faster-to-run program in `target/release`. | When you want to share or time a program. |

> **Tip.**
>
> Get into the habit of running `cargo check` after every few lines. The compiler gives you feedback
> in a moment, while the change is fresh in your mind.

> **Coming from another language?.**
>
> - **Python and JavaScript:** Rust is compiled *ahead of time*. You build first, then run the
>   result. There is no read-eval loop, but `cargo check` gives you a similar fast answer.
> - **Java and C#:** There is no virtual machine. Your program is native machine code.
> - **C and C++:** `cargo` replaces `make`, `cmake`, and a package manager at once. Rust has no
>   header files.

## Your first error

Rust’s compiler is strict. At first that feels annoying. After a week it feels like having a careful
friend read over your shoulder. Let us meet it.

> **Predict first.**
>
> Here is a program with one mistake. Where do you think the mistake is? What do you think the
> compiler will say?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Run `cargo run`, or `cargo check`. You get this:

**What the compiler says**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Read an error from the top down. Every Rust error has the same four parts:

1.  **A headline.** `error: expected ';', found 'println'`. This says what went wrong.
2.  **A place.** `--> src/main.rs:2:20` means file `src/main.rs`, line 2, column 20.
3.  **The code, with marks under it.** The `^` points at the exact spot. Here it is right after
    `println!("one")`, where a semicolon should be.
4.  **A suggestion.** `help: add ';' here`. The compiler often tells you the fix.

Fix it by adding the semicolon. Done. The skill is not to avoid errors. The skill is to read the
first line, find the place, and look at what the marks say. We will practise it in every chapter.

## Try it

> **Try it.**
>
> 1.  Change the text of the first `println!` and run again.
> 2.  Add a third line that prints your name.
> 3.  Delete one closing quote `"` on purpose and run `cargo check`. Read the error. Is it as clear
>     as the semicolon one?
> 4.  Delete the `!` after one `println`. What does the compiler suggest?

## Make it

> **Make it.**
>
> Write a program that prints a three-line card:
>
> ``` text
> Name: <your name>
> Learning: Rust
> Because: <one reason>
> ```
>
> Start with `cargo new card`. You only need `println!`. If it does not compile, read the first line
> of the error and look at the line number.

## Check yourself

> **Check yourself.**
>
> 1.  What is the difference between `rustc` and `cargo`?
> 2.  Which command checks your code quickly without making a program?
> 3.  What does the `!` in `println!` tell you?
> 4.  A compiler error ends with `--> src/main.rs:7:5`. What do `7` and `5` mean?
> 5.  Why does Rust refuse to build a program that has an error, even a small one?
>
> [Answers are at the back of the book.](answers.md#answers-01-hello-cargo)

> **Recap.**
>
> - `rustup` installs Rust. `cargo new` makes a project. `cargo run` runs it.
> - Every program starts at `fn main`. `println!` prints a line.
> - `cargo check` is the fast way to ask the compiler what it thinks.
> - A compiler error has a headline, a place, marked code, and often a fix. Read it top down.
