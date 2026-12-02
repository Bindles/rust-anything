# Modules, crates and tests

<div class="lede">

A program with one file and fifty functions is hard to read. This chapter shows how to split code
into modules and files, how to use other people’s libraries, and how to write tests so that you can
change code without fear.

</div>

> **What you will learn.**
>
> - How `mod`, `pub` and `use` organise code.
> - How to split a program into several files.
> - How to add a library (a *crate*) with `cargo add`.
> - How to write and run tests with `cargo test`.

## Words you will hear

- A **package** is what `cargo new` makes: a folder with a `Cargo.toml`.
- A **crate** is a unit of compilation: either a program (a *binary crate*, starting at
  `src/main.rs`) or a library (a *library crate*, starting at `src/lib.rs`). A package holds one or
  more crates.
- A **module** is a named group of code inside a crate.

## Modules

A module groups related items and decides which of them are visible from outside. You write one with
`mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Output**

``` text
planted beans
carrot
```

Modules form a tree (Figure 16). You walk it with `::`, like folders in a path.

<figure>
<img src="figures/module-tree.svg"
alt="Figure 16. A crate is a tree of modules. The crate itself is the root. A path such as crate::kitchen::cook names a function by walking down the tree." />
<figcaption aria-hidden="true"><strong>Figure 16.</strong> A crate is a tree of modules. The crate
itself is the root. A path such as crate::kitchen::cook names a function by walking down the
tree.</figcaption>
</figure>

### Items are private by default

> **Predict first.**
>
> `plant` is written without `pub`. `main` is outside the `garden` module and calls it. Will it
> compile?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**What the compiler says**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Items inside a module are private: code outside cannot reach them. Add `pub` to share one. This is a
good default. A module can keep its helpers hidden and show only a small, tidy set of functions to
the rest of the program.

### Shorter names with use

Writing long paths gets tiring. `use` brings a name into scope:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Output**

``` text
27
16
```

You have already used `use` for `std::collections::HashMap`. Inside a module, `super::` means “the
module above me”, and `crate::` means “the root of this crate”.

## Splitting into files

Once a module grows, give it its own file. Put the code in `src/garden.rs`, and in `src/main.rs`
write `mod garden;` with a semicolon instead of braces. Rust loads the file for you.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      has the line  mod garden;
    └── garden.rs    holds the code of the garden module
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

The code is exactly what it was inside `mod garden { ... }`, just moved. The braces become the file,
and `garden::plant` still works.

## Using a library

Rust libraries are called crates, and they are shared on [crates.io](https://crates.io). You add one
with `cargo add`. As an example, take `itertools`, a library of extra iterator methods.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo edits `Cargo.toml` for you:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

The version number may be newer when you read this, and that is fine. Now use it in `src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Output**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo downloaded the crate and the one it depends on, compiled them, and ran your program. The first
build takes longer, and later builds reuse the work. Cargo also wrote a file called `Cargo.lock`,
which records the exact versions it used so that your build is the same tomorrow.

> **Watch out.**
>
> A crate is somebody else’s code, running with the same rights as yours. Prefer crates that are
> widely used and maintained, read their documentation on [docs.rs](https://docs.rs), and keep your
> list of dependencies short.

## Tests

A test is a function that checks that other code works. Rust has testing built in, with no extra
library. You mark a function with `#[test]`, and use `assert_eq!(left, right)` to compare. A test
passes if it finishes and fails if it panics.

It is usual to put tests in a module at the bottom of the same file, marked `#[cfg(test)]` so that
it is only built when you test:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` brings everything from the module above into the tests. Run them with:

**Terminal**

``` bash
cargo test
```

**Output**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` prints a few more lines about compiling and where the tests are. These are the ones
that matter.) Now break one on purpose. Change the expected value of the second test to `-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**What the compiler says**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

A good failure message tells you the name of the test, which line, and both values. Notice that one
failing test does not stop the others. Fix the number, run again, and the line goes green.

> **Tip.**
>
> Write a test when you find a bug: first write a test that fails because of the bug, then fix the
> code until it passes. The bug can never silently return. Later in this book, the biggest example
> is [Chapter 13](13-project-wordfreq.md), where tests give us the confidence to change the code.

You can also test that something goes wrong, with `#[should_panic]`, and tests may return a `Result`
so you can use `?` inside them. For now, `assert_eq!` and `assert!` cover most needs.

> **Coming from another language?.**
>
> - **JavaScript:** `cargo test` is like Jest or Vitest, built in. **Python:** like `pytest`, with
>   the test next to the code.
> - **Java:** `mod tests` is like a JUnit class in the same file. **Go:** the same idea as
>   `go test`.
> - **npm, pip, Maven:** `Cargo.toml` is `package.json`, and `Cargo.lock` is `package-lock.json`.

## Put the lines in order

> **Put the lines in order.**
>
> This program has a module with a public function, which `main` calls through a `use`. Put the
> lines in order.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Try it

> **Try it.**
>
> 1.  Remove the `pub` from `garden::vegetables` and read the error.
> 2.  Add a `#[test]` for `cube` (inside the module example), and run `cargo test`.
> 3.  Run `cargo add fastrand` in a new project and look at what changed in `Cargo.toml`.
> 4.  Write a test that you expect to fail, and read the whole failure message.

## Make it

> **Make it.**
>
> Create a project with a module `temperature` that has two public functions, `c_to_f` and `f_to_c`,
> from [Chapter 2](02-values-and-variables.md). Move the module into its own file. Add a test module
> that checks `c_to_f(100.0) == 212.0` and that converting there and back gives the same value (for
> a value that is exact in floating point, such as `0.0`).

## Check yourself

> **Check yourself.**
>
> 1.  What is the difference between a package, a crate and a module?
> 2.  Are the items in a module public or private by default? How do you change it?
> 3.  What does `use` do?
> 4.  Which command adds a library to your project?
> 5.  What does `#[cfg(test)]` do?
> 6.  *From [Chapter 10](10-traits-and-generics.md):* What is a trait bound?
> 7.  *From [Chapter 11](11-closures-and-iterators.md):* What does `.collect()` do?
>
> [Answers are at the back of the book.](answers.md#answers-12-modules-crates-tests)

> **Recap.**
>
> - A package holds crates. A crate is a tree of modules. Paths use `::`.
> - Items are private until you write `pub`. `use` shortens paths.
> - `mod name;` loads a module from `name.rs`.
> - `cargo add` adds a library. `Cargo.lock` pins the exact versions.
> - `#[test]` and `assert_eq!` write a test. `cargo test` runs them all.
