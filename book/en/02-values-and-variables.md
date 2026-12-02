# Values and variables

<div class="lede">

A program is mostly values moving around: numbers, text, yes-or-no answers. This chapter shows how
Rust stores them, why variables cannot change unless you say so, and what the basic types are.

</div>

> **What you will learn.**
>
> - How `let` creates a variable, and why it is fixed by default.
> - What `mut`, shadowing and `const` are for.
> - The basic types: integers, floats, `bool`, `char`, tuples and arrays.
> - How to print values with `{}` and `{:?}`.

## Variables are fixed by default

You create a variable with `let`. Once it has a value, it keeps that value.

> **Predict first.**
>
> Will this program compile? If not, what do you think the compiler will complain about?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

It does not compile. Here is what the compiler says, shortened to the important lines:

**What the compiler says**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Immutable* means “cannot change”. In Rust, a variable is immutable unless you add the keyword
`mut`. The compiler even shows you the fix: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Output**

``` text
x is 5
x is 6
```

Why would a language make you ask for change? Because most variables never need to change, and when
you read code, a fixed variable is one less thing to track. A `mut` in the code tells you: *watch
this one.*

## Printing values

You have seen `{x}` inside `println!`. A variable name in curly braces is replaced by the value of
that variable. You can also leave the braces empty and list the values after the text.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Output**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` means “two digits after the decimal point”. `{:>6}` right-aligns in a field six characters
wide, `{:<6}` left-aligns, and `{:^6}` centres. You do not need to memorise these. Look them up when
you need them.

For values that have no plain text form, such as tuples and lists, use `{:?}`. The `?` means “debug
format”: a form meant for programmers.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Output**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Shadowing: a new variable with the same name

You can create a new variable with `let` using a name that already exists. The new one *shadows* the
old one: from that line on, the name means the new variable.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Output**

``` text
3
```

The first `spaces` is text. The second `spaces` is a number. Shadowing lets you change the type
while keeping a good name. `mut` cannot do that, because a `mut` variable keeps its type for life.

> **Watch out.**
>
> `let x = 6;` is not the same as `x = 6;`. The first makes a **new** variable. The second
> **changes** an old one, and only works with `mut`.

## Constants

A `const` is a value fixed for the whole program. By convention its name is in capitals, and it must
have a type.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Output**

``` text
3600
```

Use a constant for a number that has a meaning, so that nobody has to wonder where `3600` came from.

## Types

Every value has a *type*: it says what kind of thing the value is. Rust usually works out the type
for you (*type inference*), and you can also write it with a colon: `let x: i32 = 5;`.

**Integers** are whole numbers. The name says the size: `i8`, `i16`, `i32`, `i64`, `i128` are signed
(they can be negative). `u8`, `u16`, `u32`, `u64`, `u128` are unsigned (zero and up). If nothing
else decides the type, an integer is `i32`.

**Floats** are numbers with a decimal point: `f32` and `f64`. The default is `f64`.

**`bool`** is `true` or `false`.

**`char`** is one character, in single quotes: `'a'`, `'7'`, `'é'`, `'🦀'`. A `char` is four bytes,
so it can hold any Unicode character.

The sizes are real, and we measured them (Figure 5). A `char` is four bytes and a `bool` is one.
Notice `String` and `&str`: they take more room than most single numbers, because they also remember
where their characters are and how many there are (a `String` also keeps its capacity). We look at
that in [Chapter 4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Figure 5. Size of common types in bytes, measured with std::mem::size_of. The text types, in orange, are bigger than most numbers because they carry a pointer and a length." />
<figcaption aria-hidden="true"><strong>Figure 5.</strong> Size of common types in bytes, measured
with std::mem::size_of. The text types, in orange, are bigger than most numbers because they carry a
pointer and a length.</figcaption>
</figure>

### Types do not mix

Rust never quietly turns one number type into another. Adding an `i32` and an `i64` is an error.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**What the compiler says**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(The compiler prints a second, similar message about `i32 + i64`. Read the first one.) To convert,
you say so with `as`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Output**

``` text
15
44
3
```

Look at the last two lines. `as` can lose information. `300` does not fit in a `u8`, so the result
wraps around to `44`. `3.99` becomes `3`: the decimals are cut off. Convert on purpose, and know
what you give up.

> **Coming from another language?.**
>
> - **JavaScript:** there is one `number` type there. Rust has many, and you pick. JavaScript’s
>   `x | 0` squeezes a number into 32 bits, but the value is still an ordinary `number`, and you
>   must repeat the trick after every calculation. A Rust `i32` is always 32 bits.
> - **Python:** integers there never overflow. In Rust an `i32` has a fixed range. In a debug build,
>   going past it stops the program with a panic. In a `--release` build it wraps around silently,
>   so check the range yourself when it matters.
> - **C and C++:** Rust has no automatic conversions between number types. It also will not let you
>   read a variable before it has a value.

## Tuples and arrays

A **tuple** groups a few values that may have different types. Its size is fixed. You reach a part
with a dot and a position, counting from zero.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Output**

``` text
Ada is 36
Ada / 36
```

The line `let (name, age, _) = person;` *unpacks* the tuple into three parts. The `_` means “I do
not need this one”.

An **array** holds several values of the **same** type, also with a fixed size. You reach an item
with square brackets, again from zero.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Output**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` means “five copies of 0”. Arrays cannot grow. When you need a list that grows, you will use
a `Vec`, in [Chapter 8](08-collections.md).

## Put the lines in order

> **Put the lines in order.**
>
> These lines make a program that prints `area = 12`. Put them in the right order.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Try it

> **Try it.**
>
> 1.  Make `x` in the first example `mut`, then change `x` three times.
> 2.  Shadow `x` so the first one is a number and the second one is the text `"five"`. Print both.
> 3.  Try `let n: u8 = 256;` and read the error.
> 4.  Change `{:.2}` to `{:.0}` and `{:.5}`. What happens to `3.14159`?

## Make it

> **Make it.**
>
> Write a program that turns a temperature in Celsius into Fahrenheit. Use
> `f = c * 9.0 / 5.0 + 32.0`. Print `100 C = 212 F`, using variables for both numbers.
>
> Hint: use `f64` and write the numbers with a decimal point (`9.0`, not `9`), because Rust does not
> mix integers and floats.

## Check yourself

> **Check yourself.**
>
> 1.  Which keyword lets you change a variable?
> 2.  What is the difference between `mut` and shadowing? When would you use shadowing?
> 3.  What is the type of `let x = 2.5;`? What is the type of `let y = 7;`?
> 4.  Will `let total: i32 = 5 + 2.5;` compile? Why or why not?
> 5.  *From [Chapter 1](01-hello-cargo.md):* Which command checks your code without making a
>     program?
> 6.  What does `{:?}` do in `println!`?
>
> [Answers are at the back of the book.](answers.md#answers-02-values-and-variables)

> **Recap.**
>
> - `let` makes a variable. It is fixed unless you add `mut`.
> - Shadowing makes a new variable with an old name, and it can change the type.
> - Integers (`i32`, `u8`…), floats (`f64`), `bool`, `char`, tuples and arrays are the basic types.
> - Rust never mixes number types by itself. Use `as` and know what you lose.
> - `{}` prints plain text. `{:?}` prints a debug form.
