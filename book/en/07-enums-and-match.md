# Enums, Option and match

<div class="lede">

A struct says “a value has *this and this and this*”. An enum says “a value is *this or that or
that*”. Together with `match`, enums are how Rust says what other languages leave to `null`, flags
and comments.

</div>

> **What you will learn.**
>
> - How to define an enum, with and without data inside.
> - How `match` picks an action, and why it must cover every case.
> - What `Option` is, and how Rust avoids `null`.
> - How `if let` handles a single case.

## Choosing between kinds

Some values come in a few distinct kinds. A traffic light is red, yellow or green. A coin is a
penny, a nickel, a dime or a quarter. An **enum** (short for *enumeration*) lists the kinds. Each
kind is called a **variant**.

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Output**

``` text
stop
slow down
go
```

You write a variant with the enum name and `::`, for example `Light::Red`. A value of type `Light`
is exactly one of the three, never two, and never something else.

## match

`match` compares a value with a list of **patterns**, from top to bottom. The first pattern that
fits runs its code (Figure 11). Each line is called an *arm*: a pattern, `=>`, and an expression. A
`match` is an expression too, so it gives a value.

<figure>
<img src="figures/match.svg"
alt="Figure 11. How match chooses. It tests the value against each pattern from top to bottom, and the first one that fits wins. If a case is missing, the code does not build." />
<figcaption aria-hidden="true"><strong>Figure 11.</strong> How match chooses. It tests the value
against each pattern from top to bottom, and the first one that fits wins. If a case is missing, the
code does not build.</figcaption>
</figure>

### match must cover every case

> **Predict first.**
>
> This `match` has no arm for `Dime`. What do you think the compiler does?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**What the compiler says**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

The program is refused. A `match` must be **exhaustive**: every possible value needs an arm. This is
a gift. When you add a new variant to an enum later, the compiler shows you every `match` in the
program that now has a hole (unless it ends with a `_` arm, which hides the problem). You cannot
forget one.

To say “anything else”, use the pattern `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Output**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

There are several new patterns here: `1 | 2 | 3` means “1 or 2 or 3”, `4..=10` is a range, and
`x if x % 2 == 0` binds the value to `x` and adds a condition (a *guard*). `_` matches anything.

## Variants that carry data

The real power is that a variant can hold values. Each variant may hold different things.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Output**

``` text
saying: hello
moving by 3,-1
bye
```

In the arm `Command::Say(text)`, the pattern *unpacks* the data and gives it a name. You can only
reach the text when the value really is a `Say`. In many languages you would use a class hierarchy,
or a struct with a “kind” field plus fields that only make sense for some kinds. Here the compiler
ensures you never read the wrong one.

Enums can have methods too, in an `impl` block, just like structs.

## Option: the end of null

Many languages have a special value, `null` or `None` or `nil`, which any variable might secretly
hold. Using it by mistake is a famous source of crashes. Rust has no `null`. Instead, the standard
library defines an enum for the idea “there might be a value, or there might not”:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` stands for any type. An `Option<i32>` is either `Some(5)`, a box holding a number, or `None`, an
empty box (Figure 12). You do not need to write `Option::` in front: `Some` and `None` are available
everywhere.

<figure>
<img src="figures/option.svg"
alt="Figure 12. Option is a box that might be empty. Rust makes you handle both cases before you look inside." />
<figcaption aria-hidden="true"><strong>Figure 12.</strong> Option is a box that might be empty. Rust
makes you handle both cases before you look inside.</figcaption>
</figure>

A function that might not find an answer returns an `Option`:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Output**

``` text
found 4
no even number
```

The caller **must** handle `None`, because `match` is exhaustive. And you cannot use an
`Option<i32>` as if it were an `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**What the compiler says**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

That is the whole trick. The “might be missing” case is part of the type, so you must deal with it
before the value is usable. A `String` can never be null in Rust. If something may be absent, its
type says `Option<String>`, and the compiler holds you to it.

> **Coming from another language?.**
>
> - **JavaScript, Python, Java, C#:** any object variable there might be `null` or `None`, and you
>   find out when it crashes. In Rust only an `Option` can be empty, and the compiler checks every
>   use.
> - **C and C++:** think of `Option<&T>` as a pointer that is either valid or null, and the compiler
>   forces the null check.

## Shortcuts for Option

Writing a full `match` for every `Option` gets long. Three shortcuts cover most cases.

**`if let`** runs code for one pattern and ignores the rest:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Output**

``` text
hello, Ada
```

**`unwrap_or`** gives a default if the box is empty:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Output**

``` text
best = 90
best = 0
```

**`unwrap` and `expect`** take the value out, and **crash the program** if the box is empty. They
are fine for quick experiments, or when you are certain the value is there. Do not use them for
values that come from the outside world. [Chapter 9](09-errors.md) shows what to use instead.

## Put the lines in order

> **Put the lines in order.**
>
> This program prints `stop` for `Red` and `go` for anything else. Put the lines in order.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Try it

> **Try it.**
>
> 1.  Add the variant `Light::Flashing` to the first example, and read the error. Which line does it
>     point at?
> 2.  In the `Command` example, add a variant `Shout(String)` and see how many places the compiler
>     forces you to update.
> 3.  Use `if let Some(n) = first_even(&[2, 4])` to print `n`.
> 4.  Try `.unwrap()` on `first_even(&[1, 3])` and read the panic message.

## Make it

> **Make it.**
>
> Write an enum `Shape` with the variants `Circle(f64)` (a radius), `Rect { w: f64, h: f64 }` and
> `Square(f64)`. Add a method `area(&self) -> f64` that uses `match`. For the circle, use
> `std::f64::consts::PI * r * r`.
>
> Then write `fn largest_area(shapes: &[Shape]) -> Option<f64>` that returns the largest area, or
> `None` for an empty list.

## Check yourself

> **Check yourself.**
>
> 1.  What does it mean that `match` is *exhaustive*? Why is that useful?
> 2.  What is the difference between `Some(5)` and `None`?
> 3.  Why can you not add an `Option<i32>` to an `i32`?
> 4.  When would you choose `if let` over `match`?
> 5.  What does `_` mean in a pattern?
> 6.  *From [Chapter 6](06-structs-and-methods.md):* What is the difference between `&self` and
>     `&mut self`?
> 7.  *From [Chapter 5](05-borrowing.md):* How many `&mut` references to one value can be alive at
>     once?
>
> [Answers are at the back of the book.](answers.md#answers-07-enums-and-match)

> **Recap.**
>
> - An enum is a value that is one of several variants, and a variant may carry data.
> - `match` compares a value with patterns, and it must cover every case.
> - `Option<T>` is `Some(value)` or `None`. There is no `null` in Rust.
> - `if let` handles one case. `unwrap_or` gives a default. `unwrap` crashes on `None`.
