# Cheat sheet

<div class="lede">

Everything in the book, on a few pages. Use it to look something up. It does not replace the
chapters.

</div>

## Variables and types

| You want                              | You write                                                |
|---------------------------------------|----------------------------------------------------------|
| A fixed variable                      | `let x = 5;`                                             |
| A changeable variable                 | `let mut x = 5;`                                         |
| A constant                            | `const MAX: u32 = 100;`                                  |
| A new variable, same name (shadowing) | `let x = x + 1;`                                         |
| An explicit type                      | `let x: i64 = 5;`                                        |
| Convert between numbers               | `x as f64`                                               |
| Integers                              | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Floats                                | `f32 f64`                                                |
| Others                                | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| A tuple, and its parts                | `let t = (1, "a");` `t.0` `t.1`                          |
| An array of three, five zeros         | `[1, 2, 3]`, `[0; 5]`                                    |

## Functions and control flow

| You want                   | You write                                              |
|----------------------------|--------------------------------------------------------|
| A function                 | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Return early               | `return x;`                                            |
| If / else                  | `if a > b { ... } else if a == b { ... } else { ... }` |
| If as a value              | `let v = if ok { 1 } else { 2 };`                      |
| Loop forever, with a value | `let r = loop { break 5; };`                           |
| While                      | `while n > 0 { n -= 1; }`                              |
| For over a range           | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For over a list            | `for x in &list { }`, `for x in &mut list { }`         |
| Backwards                  | `for i in (0..5).rev() { }`                            |
| A comment                  | `// text`                                              |

## Ownership and borrowing

| Rule           | In words                                                            |
|----------------|---------------------------------------------------------------------|
| Owner          | Each value has exactly one owner.                                   |
| Move           | Assigning or passing an owned value moves it. The old name is dead. |
| Drop           | When the owner leaves scope, the value is dropped.                  |
| Copy           | Numbers, `bool`, `char` and tuples of them are copied, not moved.   |
| Clone          | `x.clone()` makes a real copy on request.                           |
| Shared borrow  | `&x`. Many allowed. Read only.                                      |
| Mutable borrow | `&mut x`. Only one, and no `&` alongside it.                        |
| A borrow lasts | From where it is made to its last use.                              |
| No dangling    | A reference cannot outlive the value it points to.                  |

| Parameter        | Meaning                                               |
|------------------|-------------------------------------------------------|
| `s: String`      | Take ownership.                                       |
| `s: &str`        | Look at the text. Prefer this for text you only read. |
| `s: &mut String` | Borrow to change.                                     |
| `xs: &[i32]`     | Look at a list or array.                              |

## Structs, enums and match

| You want               | You write                                                          |
|------------------------|--------------------------------------------------------------------|
| A struct               | `struct P { x: i32, y: i32 }`                                      |
| Make one               | `let p = P { x: 1, y: 2 };`                                        |
| A method               | `impl P { fn len(&self) -> i32 { self.x } }`                       |
| An associated function | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, called `P::new()` |
| Print for debugging    | `#[derive(Debug)]`, then `{:?}` or `{:#?}`                         |
| An enum                | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`       |
| Match                  | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }` |
| Match patterns         | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                |
| One case only          | `if let Some(x) = opt { }`                                         |

## Option and Result

| You have                             | You write                                               |
|--------------------------------------|---------------------------------------------------------|
| A value that may be missing          | `Option<T>`: `Some(x)` or `None`                        |
| Default if missing                   | `opt.unwrap_or(0)`                                      |
| A fallible result                    | `Result<T, E>`: `Ok(x)` or `Err(e)`                     |
| Pass the error up                    | `let x = thing()?;` (the function must return `Result`) |
| Parse text                           | `"42".parse::<i32>()`                                   |
| Option to Result                     | `opt.ok_or("missing")`                                  |
| A crash (tests and experiments only) | `.unwrap()`, `.expect("why")`                           |
| `main` that can fail                 | `fn main() -> Result<(), Box<dyn std::error::Error>>`   |

## Collections

| You want           | You write                                                                    |
|--------------------|------------------------------------------------------------------------------|
| A list             | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Safe item access   | `v.get(i)` returns `Option<&T>`                                              |
| Length, last item  | `v.len()`, `v.pop()`                                                         |
| Text               | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Build text         | `format!("{a}-{b}")`                                                         |
| Characters of text | `s.chars()` (never `s[0]`)                                                   |
| A map              | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Look up            | `m.get(&k)` returns `Option<&V>`                                             |
| Count with a map   | `*m.entry(k).or_insert(0) += 1;`                                             |
| Sort               | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iterators and closures

| You want                                      | You write                                                         |
|-----------------------------------------------|-------------------------------------------------------------------|
| A closure                                     | `\|x\| x * 2`                                                       |
| Walk by borrow / by mutable borrow / by value | `.iter()` / `.iter_mut()` / `.into_iter()`                        |
| Transform                                     | `.map(\|x\| x * 2)`                                                 |
| Keep some                                     | `.filter(\|x\| **x > 3)` (on `.iter()`, a reference to a reference) |
| Gather                                        | `.collect::<Vec<_>>()`                                            |
| Add up, count                                 | `.sum::<i32>()`, `.count()`                                       |
| First match                                   | `.find(\|x\| ...)` returns `Option`                                 |
| Any / all                                     | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                  |
| Position and item                             | `.enumerate()`                                                    |
| Two lists together                            | `a.iter().zip(b.iter())`                                          |

## Traits and generics

| You want                | You write                                                  |
|-------------------------|------------------------------------------------------------|
| A generic function      | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| A trait                 | `trait Speak { fn speak(&self) -> String; }`               |
| Implement it            | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Accept any such type    | `fn f(x: &impl Speak)` or `fn f<T: Speak>(x: &T)`          |
| Common traits by derive | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| User-facing printing    | `impl std::fmt::Display for T { ... }`                     |
| A lifetime label        | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Printing

| Format                              | Prints                                     |
|-------------------------------------|--------------------------------------------|
| `{}`                                | Plain text (needs `Display`)               |
| `{:?}` / `{:#?}`                    | Debug form / spread over lines             |
| `{x}`                               | The variable `x`, written inline           |
| `{:.2}`                             | Two decimal places                         |
| `{:>6}` `{:<6}` `{:^6}`             | Right, left, centre in six columns         |
| `{:04}`                             | Zero-padded to four digits                 |
| `println!` / `print!` / `eprintln!` | With newline / without / to standard error |

## Modules and Cargo

| You want                       | You write or run                               |
|--------------------------------|------------------------------------------------|
| A module                       | `mod garden { pub fn plant() {} }`             |
| A module in a file             | `mod garden;` and the code in `src/garden.rs`  |
| Shorter names                  | `use garden::plant;`                           |
| A new project                  | `cargo new name`                               |
| Check fast / run / test        | `cargo check` / `cargo run` / `cargo test`     |
| Pass arguments to your program | `cargo run -- arg1 arg2`                       |
| Release build                  | `cargo build --release`                        |
| Add a library                  | `cargo add name`                               |
| Format / lint                  | `cargo fmt` / `cargo clippy`                   |
| Explain an error               | `rustc --explain E0382`                        |
| A test                         | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
