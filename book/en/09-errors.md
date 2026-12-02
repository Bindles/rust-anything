# Handling errors

<div class="lede">

Things go wrong: a file is missing, a user types “forty” where a number should be, a network call
fails. Rust treats these as part of the type of a function, so you cannot forget about them. This
chapter shows how.

</div>

> **What you will learn.**
>
> - The difference between a bug (a panic) and an expected failure (a `Result`).
> - How `Result<T, E>` works, and how to handle it with `match`.
> - How the `?` operator passes an error up to the caller.
> - When `unwrap` and `expect` are acceptable.

## Two kinds of failure

Rust splits failures into two groups.

- **Bugs.** The program is in a state that should be impossible: an index past the end, a value that
  was supposed to be there. The right response is to stop, loudly. Rust calls this a **panic**.
- **Expected failures.** A file may not exist. Input may not be a number. These are normal, and the
  program should decide what to do. Rust returns them as a **`Result`**.

You have met panics already: `v[99]` on a short list. You can also cause one by hand with
`panic!("message")`, or by calling `unwrap` on something that failed:

> **Predict first.**
>
> `"forty"` is not a number. What do you think `parse` does, and what does `unwrap` do with the
> result?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**What the program says**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

A panic prints the place and the reason, and the program ends with a non-zero exit code. That is
fine when it is a bug. It is not fine for something a user can cause by typing, which is why the
next section matters.

## Result: success or failure, as a value

`parse` does not guess. It returns a `Result`, an enum from the standard library:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` holds the successful value, of type `T`. `Err(error)` holds the error, of type `E`. This
is the same idea as `Option` in [Chapter 7](07-enums-and-match.md), with a reason attached to the
failure. Use `match` to handle both:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Output**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` tells `parse` which type to produce. The little `::<i32>` is called a *turbofish*.
You need it when Rust cannot work out the type itself.

## Returning Result from your own functions

When your own function may fail, return a `Result`. Here the error is a plain `String`, which is
enough for a first program:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Output**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

The signature `Result<u32, String>` is a promise to every caller: *you will get an age, or you will
get a message explaining why not.* A caller cannot use the age without first dealing with the `Err`
case.

## The ? operator

When one function calls several things that can fail, handling each one with `match` becomes noisy.
The `?` operator does the common thing for you: if the value is `Ok`, it takes out the value and
carries on. If it is `Err`, it **returns that error from the current function right away** (Figure
14).

<figure>
<img src="figures/result.svg"
alt="Figure 14. Three steps, each of which may fail. At each ? the program either stays on the Ok track or leaves for the Err track and skips the rest." />
<figcaption aria-hidden="true"><strong>Figure 14.</strong> Three steps, each of which may fail. At
each ? the program either stays on the Ok track or leaves for the Err track and skips the
rest.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Output**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

The line `part.trim().parse()?` is the whole point. On a bad number, `sum_numbers` stops at that
moment and gives the error to its caller. There is no `match`, and the error cannot be ignored. The
`?` is short for “or return the error”. It also converts the error into the function’s error type,
which is why `Box<dyn Error>` can take any standard error.

You can only use `?` inside a function that itself returns a `Result` (or an `Option`). `main`
returns nothing by default, so this fails:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**What the compiler says**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

The full compiler message also suggests the fix: change `main` to return a `Result`. The usual type
for beginners is `Result<(), Box<dyn Error>>`. Read it as: “nothing on success, or *any kind of
error* on failure”. The `Box<dyn Error>` is a box that can hold any error type, so `?` works with
all of them.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**What the program says**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

When `main` returns an `Err`, the program prints it and exits with a failure code. When everything
works, `main` ends with `Ok(())`: the `()` means “nothing to return”, and `Ok` wraps it. This
pattern is the basis of the project in [Chapter 13](13-project-wordfreq.md).

## Turning an Option into a Result

Sometimes you have an `Option` and want an error with a reason. `ok_or` does that:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Output**

``` text
Ok("hello")
Err("the text is empty")
```

## Reading input

A real program gets its text from the user. This one reads one line and tries to turn it into a
number. You cannot run it as part of this book, because it waits for you, but you can run it
yourself with `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line` returns a `Result` too, because reading can fail. Here we use `expect`, which crashes
with our message. For a tiny program that is acceptable. A tool that people depend on would use `?`.
The line `read_line(&mut input)` lends our `String` as a `&mut`, and `read_line` appends the typed
text to it ([Chapter 5](05-borrowing.md) again).

## When is unwrap fine?

`unwrap()` and `expect("why this cannot fail")` turn an error into a panic. Use them:

- **in examples and quick experiments**, where a crash is fine,
- **in tests**, where a panic is how a test fails,
- **when you know the failure is impossible**, such as parsing a literal you just wrote:
  `"42".parse::<i32>().unwrap()`.

If you use `expect`, write the *reason* the call should work. When it fails, you learn what the
author believed:

``` text
the list should not be empty
```

Do not use them for anything that a user, a file or a network can get wrong. For those, return a
`Result` and use `?`.

> **Coming from another language?.**
>
> - **JavaScript, Python, Java, C#:** exceptions fly up through the call stack, and in Python,
>   JavaScript and C# the function signature does not warn you. (Java’s checked exceptions do, but
>   only some of them.) In Rust the possibility of failure is in the return type, and `?` is a
>   visible, one-character way to pass it up.
> - **Go:** `Result` and `?` are the same idea as `val, err := ...; if err != nil { return err }`,
>   with the check built into the type.
> - **C:** no more `-1` return codes that nobody checks. A `Result` that is ignored gives a compiler
>   warning.

## Put the lines in order

> **Put the lines in order.**
>
> This function reads a number from text and doubles it, or returns the parse error. Put the lines
> in order.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Try it

> **Try it.**
>
> 1.  In `parse_age`, add a second rule: an age under 1 is an error too.
> 2.  In `sum_numbers`, add a number that is too large for an `i32`, like `99999999999`, and read
>     the error. Is it the same kind as `InvalidDigit`?
> 3.  Replace `?` with `.unwrap()` in `sum_numbers` and call it with `"1, x"`. What changes?
> 4.  Make `main` return `Result<(), Box<dyn Error>>` and use `?` on one of the calls.

## Make it

> **Make it.**
>
> Write `fn divide(a: f64, b: f64) -> Result<f64, String>` that returns an error when `b` is zero.
> Call it with a few pairs and print each answer or message.
>
> Then write `fn average(numbers: &[f64]) -> Result<f64, String>` that returns an error for an empty
> slice and otherwise the average. Hint: `numbers.iter().sum::<f64>()`.

## Check yourself

> **Check yourself.**
>
> 1.  What is the difference between a panic and a `Result`? Give one example of each.
> 2.  What are the two variants of `Result<T, E>`?
> 3.  What does `?` do on an `Err`? On an `Ok`?
> 4.  Why does `?` not compile inside a `main` that returns nothing?
> 5.  Name one place where `unwrap` is fine and one where it is not.
> 6.  *From [Chapter 7](07-enums-and-match.md):* What is the difference between `Option` and
>     `Result`?
> 7.  *From [Chapter 8](08-collections.md):* What does `v.get(99)` return for a short list?
>
> [Answers are at the back of the book.](answers.md#answers-09-errors)

> **Recap.**
>
> - A panic is for bugs. A `Result<T, E>` is for failures you expect.
> - `match` handles `Ok` and `Err`. `?` passes an `Err` up to the caller and unwraps an `Ok`.
> - A function that uses `?` must itself return a `Result`. For `main`, use
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` and `expect` panic. Keep them for tests, experiments and impossible cases.
