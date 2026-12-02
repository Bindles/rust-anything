# A field guide to compiler errors

<div class="lede">

You will see compiler errors every day, and they are the fastest teacher Rust has. This page shows
how to read one, and lists the errors beginners meet most, in plain English, with the usual fix.

</div>

## Five steps for any error

1.  **Read the headline.** It is the first line, starting `error[E....]`. The code in brackets, such
    as `E0382`, is the error’s name. You can search for it, or run `rustc --explain E0382` for a
    long explanation with examples.
2.  **Find the place.** The line that begins `-->` gives the file, line and column.
3.  **Read the labels under the code.** Rust draws marks (`^^^` and `---`) with short notes.
    Together they tell a story: where something began, where it changed, where it was used.
4.  **Look for `help:` and `note:`.** Often the fix is written for you. Read it before you copy it.
    It is a suggestion, and sometimes it is not the right design.
5.  **Fix the first error, then run again.** Later errors are often caused by the first. Fixing it
    may remove five others.

Run `cargo check` after every small change. It is the fastest way to ask the compiler what it
thinks.

## The errors you will meet most

| Code    | Headline, in plain English                                                                      | The usual fix                                                                                                      | Chapter                                                                |
|---------|-------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | You used a value after it was moved.                                                            | Borrow it (`&x`) instead of moving it, or `.clone()` if you really need a second copy.                             | [4](04-ownership.md)                                                   |
| `E0502` | You tried to change something while it is being read.                                           | Finish using the reader first, or reorder the lines.                                                               | [5](05-borrowing.md)                                                   |
| `E0499` | Two `&mut` to the same thing at once.                                                           | Use one at a time. End the first before starting the second.                                                       | [5](05-borrowing.md)                                                   |
| `E0596` | You tried to change something through a `&` reference, or through a variable that is not `mut`. | Write `let mut x`, or take `&mut` in the signature and pass `&mut x`.                                              | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | You assigned to a variable that is not `mut`.                                                   | Write `let mut x`.                                                                                                 | [2](02-values-and-variables.md)                                        |
| `E0308` | Mismatched types: it expected one type and found another.                                       | Convert (`as`, `.to_string()`, `.parse()`), or fix the type. Check for a stray semicolon at the end of a function. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | A reference outlives what it points at.                                                         | Keep the owner alive longer, or return an owned value.                                                             | [5](05-borrowing.md)                                                   |
| `E0004` | A `match` does not cover every case.                                                            | Add the missing arm, or `_ =>`.                                                                                    | [7](07-enums-and-match.md)                                             |
| `E0277` | A type does not have the ability the code needs (trait missing).                                | Add the bound, `derive` the trait, or use another type. For `?`: return a `Result`.                                | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Missing lifetime specifier.                                                                     | Add the `'a` the compiler suggests.                                                                                | [10](10-traits-and-generics.md)                                        |
| `E0603` | You used something private.                                                                     | Add `pub` to it.                                                                                                   | [12](12-modules-crates-tests.md)                                       |

Four more come up often, and they have simple causes. Here they are, with the code that causes each
one.

### E0425: cannot find value

A misspelt name. The compiler even guesses what you meant.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**What the compiler says**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

You called a method that the type does not have. Check the spelling, and look in the documentation
for what the type offers. Integers have `abs` and `pow`, for example, but not `length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**What the compiler says**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

You used a name that has not been imported. Add the `use` line that the compiler suggests.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**What the compiler says**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

Rust could not work out a type from the code. Tell it, with a type annotation or the turbofish.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**What the compiler says**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

The list never gets an item in this program, so Rust has no way to know its type. Write
`let items: Vec<i32> = Vec::new();`, or add an item.

## A few habits that save time

- **Do not fight the compiler by guessing.** Ask which idea the error is about. Nearly all of them
  are one of: *used after move* ([Chapter 4](04-ownership.md)), *borrowed twice* or *borrowed while
  changing* ([Chapter 5](05-borrowing.md)).
- **Draw it.** Write the variables as boxes and draw an arrow for each reference. The picture from
  [Chapter 4](04-ownership.md) explains most errors.
- **Make the example smaller.** Delete code until the error is the only thing left. The shape of the
  problem becomes clear, and it is the best way to ask for help.
- **Trust, but check, the `help:` line.** Adding `.clone()` or `mut` where the compiler says is
  often right and sometimes hides a design problem.
- **Read the error again tomorrow.** An error that made no sense on Monday often reads like plain
  English on Friday.
