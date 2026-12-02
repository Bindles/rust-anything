# Answers

<a id="answers-01-hello-cargo"></a>

## Chapter 1: Hello, Cargo

1.  `rustc` is the compiler for one file. `cargo` is the build tool: it creates projects, runs
    `rustc` for you, downloads libraries, and runs tests.
2.  `cargo check`.
3.  That it is a macro, not an ordinary function.
4.  Line 7, column 5 of `src/main.rs`.
5.  Rust checks a program before it runs, so that a mistake costs you seconds now instead of a crash
    later. If there is an error, there is no program to run.

<a id="answers-02-values-and-variables"></a>

## Chapter 2: Values and variables

1.  `mut`, as in `let mut x = 1;`.
2.  `mut` lets one variable change its value, and the type stays the same. Shadowing makes a new
    variable with the same name, so the type may change. Use shadowing to turn a value into another
    form, such as text into a number.
3.  `x` is `f64`. `y` is `i32`.
4.  No. `5` is an integer and `2.5` is a float, and Rust does not mix them. Write
    `let total: f64 = 5.0 + 2.5;` so that the numbers and the declared type are all floats.
5.  `cargo check`.
6.  It prints a value in debug format, which works for tuples, arrays and many other types.

**Put the lines in order.** `width` and `height` come before `area`, because `area` uses them.
Everything else sits between `fn main() {` and `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Output**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Chapter 3: Functions and control flow

1.  The compiler says `mismatched types`: it expected `i32` and found `()`. Remove the semicolon so
    `a * b` is the returned expression.
2.  `3`. The last line has no semicolon, so it is the block’s value.
3.  No. The range `1..5` stops before 5. Use `1..=5` to include it.
4.  The condition of an `if` must be a `bool`. Rust does not treat numbers as true or false, so a
    mistake like `if x = 5` cannot sneak through.
5.  It shadows `x`: the second `let` makes a new variable, and the old one is hidden. It works
    because shadowing creates a new variable, which is allowed to have a different type.
6.  Write `let mut x = ...;`.

**Put the lines in order.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Output**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Chapter 4: Ownership

1.  Each value has one owner. There is only one owner at a time. When the owner goes out of scope,
    the value is dropped.
2.  You can still use `a` if its type is `Copy`, such as an integer, a float, a `bool` or a `char`.
    You cannot if it owns heap data, such as a `String`, because it was moved to `b`.
3.  `.clone()` makes a full, independent copy, including the heap data. A move only changes the
    owner and copies none of the heap data.
4.  When its owner goes out of scope, which is at the closing brace of the block where the owner
    lives. If it was moved, the new owner’s scope decides.
5.  The `String` moves into the function. `name` can no longer be used in `main`, and the text is
    dropped when `takes` ends, unless it is returned.
6.  `()`, which means “nothing”. The semicolon turns the last line into a statement.

**Put the lines in order.** `a` must exist before it is cloned, and `b` must exist (and be `mut`)
before `push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Output**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Chapter 5: References and borrowing

1.  `&` is a read-only borrow, and there can be many. `&mut` lets you change the value, and there
    can be only one at a time, with no `&` alive at the same time.
2.  At any moment you may have many readers (`&`) or one writer (`&mut`), never both.
3.  `first` is a reader, `push` is a writer, and `first` is used after the writer starts. `push`
    might move the data, which would leave `first` pointing at freed memory.
4.  `&str`, a reference to text that lives inside the program.
5.  A `&str` parameter accepts string literals, slices of strings and whole `String`s (borrowed with
    `&`). A `&String` parameter only accepts a `String`.
6.  The `String` was moved from `a` to `b`. `b` is the owner now, and `a` is no longer valid.
7.  `()`, because the semicolon makes it a statement. That is a type error when the function
    promised something else.

**Put the lines in order.** The function comes first. Inside `main`, `text` must be declared with
`mut` before it is lent with `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Output**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Chapter 6: Structs and methods

1.  A method has `self` (in some form) as its first parameter and is called with a dot, like
    `r.area()`. An associated function has no `self` and is called with `::`, like
    `Rectangle::new(3, 4)`.
2.  `&self` borrows to read, `&mut self` borrows to change, and `self` takes ownership, so the
    caller cannot use the value afterwards.
3.  `#[derive(Debug)]`.
4.  No. The whole variable is `mut` or it is not.
5.  `grow` needs a mutable reference, which needs `let mut big`. A plain `let` makes the variable
    read-only.
6.  It moves into the function, and your variable cannot be used any more, unless the struct is
    `Copy` or the function gives it back.

**Put the lines in order.** The struct comes first, then its `impl`, then `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Output**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Chapter 7: Enums, Option and match

1.  Every possible value must have an arm, or the code does not build. It is useful because when you
    add a variant later, the compiler shows every `match` that needs updating.
2.  `Some(5)` is a box that holds the number 5. `None` is an empty box. Both have the type
    `Option<i32>`.
3.  They are different types. The `Option` might be empty, and Rust makes you decide what to do in
    that case before you can use the number inside.
4.  When you only care about one pattern and want to ignore the rest.
5.  “Anything else”. It matches every value and does not bind it to a name.
6.  `&self` borrows the value to read it. `&mut self` borrows it to change it.
7.  One, and no `&` references may be alive at the same time.

**Put the lines in order.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Output**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Chapter 8: Collections: Vec, String and HashMap

1.  `v.get(i)` returns an `Option`: `Some(&item)` or `None`. `v[i]` returns the item, or panics if
    `i` is out of range.
2.  A `for` loop over a `Vec` by value takes it (a move). Write `for x in &v` to borrow it instead.
3.  Text is UTF-8, and one character can use several bytes, so a single index would not mean a
    character. Use `.chars()` instead, or a byte range if you are sure.
4.  It adds one to the count for `word`, starting from zero if the word is new.
5.  A `HashMap` has no fixed order, so the output could change between runs.
6.  `Some(value)` and `None`.
7.  `push` may move the items to a bigger block of memory, so the reference could point at freed
    memory. Rust enforces the reader/writer rule at compile time.

**Put the lines in order.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Output**

``` text
2
```

<a id="answers-09-errors"></a>

## Chapter 9: Handling errors

1.  A panic is for bugs, and ends the program: an index past the end of a `Vec`. A `Result` is for
    expected failures that the caller should handle: parsing text that is not a number.
2.  `Ok(T)` for success and `Err(E)` for failure.
3.  On `Err`, it returns that error from the current function immediately. On `Ok`, it gives you the
    value inside and the function carries on.
4.  `?` needs somewhere to return the error to. `main` returns `()` by default, which cannot hold an
    error. Change it to return a `Result`.
5.  Fine: in a test, in a quick experiment, or on a literal you know is valid. Not fine: on user
    input, file contents or network data.
6.  `Option` says “a value or nothing” (`Some` / `None`). `Result` says “a value or an error that
    explains what went wrong” (`Ok` / `Err`).
7.  `None`. The `get` method returns an `Option`, and there is no item at index 99.

**Put the lines in order.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Output**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Chapter 10: Traits and generics, gently

1.  `T` stands for any type. `: PartialOrd` restricts it to types that can be compared with `<` and
    `>`, which is what lets the function compare two of them.
2.  A named list of methods that a type promises to provide, so code can be written for “any type
    that has these”.
3.  `Debug` prints a form meant for programmers (`{:?}`), and you can derive it. `Display` prints
    the form meant for users (`{}`), and you must write it yourself.
4.  The struct is copied on assignment and when passed to functions, instead of moved, so the old
    variable stays usable. All of its fields must be `Copy` too.
5.  Which inputs the returned reference borrows from, so it can check that the result does not
    outlive them. It does not change how long anything lives.
6.  A generic enum with two variants, `Some(T)` and `None`.
7.  A move changes the owner and leaves the old variable unusable. A copy duplicates a small,
    stack-only value, and both stay usable.

**Put the lines in order.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Output**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Chapter 11: Closures and iterators

1.  A closure with two parameters, `a` and `b`, that returns their sum.
2.  A closure captures variables from the place where it was made, usually by borrowing them. A
    function has no such surroundings.
3.  Methods like `map` and `filter` only build a plan. The work happens when something asks for
    results, such as `collect`, `sum` or a `for` loop.
4.  `.iter()` borrows each `String` (`&String`) and leaves the list alone. `.into_iter()` takes each
    `String` out of the list and uses the list up.
5.  It needs to know which collection to build. Tell it with a type annotation
    (`let v: Vec<i32> = ...`) or the turbofish (`.collect::<Vec<i32>>()`).
6.  It returns that error from the current function immediately.
7.  An `Option`: `Some(&item)` if the index or key exists, `None` if not.

**Put the lines in order.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Output**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Chapter 12: Modules, crates and tests

1.  A package is what Cargo builds: a folder with `Cargo.toml`. A crate is one program or library
    inside it. A module is a named group of code inside a crate.
2.  Private. Add `pub` in front of an item to make it visible outside the module.
3.  It brings a name into scope so that you can use a short name instead of the full path.
4.  `cargo add <name>`.
5.  It marks code that is only compiled when you run the tests, so test helpers do not end up in
    your normal program.
6.  A condition on a generic type, such as `T: PartialOrd`, that says what the type must be able to
    do.
7.  It runs the iterator pipeline and gathers the items into a new collection, such as a `Vec`.

**Put the lines in order.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Output**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Chapter 13: Project: a word counter

1.  It takes text and returns a value, with no files or input, so a test can call it with a small
    string and compare the result. `main` reads files and prints, which is harder to check.
2.  It only reads the text. A `&str` borrows, so the caller keeps ownership and can pass a literal,
    a `String` or a slice.
3.  It breaks ties. If two items compare equal by count, `then` compares them by word instead.
4.  Everything worked, and there is no value to return. `Ok` is the success variant, and `()` is
    “nothing”.
5.  `fs::read_to_string(path)?` returns an `Err`, and `?` returns that error from `main`, so the
    program prints it and exits with a failure code.
6.  It can use the value without owning it. The owner keeps it, and the borrow ends when the
    function returns.
7.  No. `word` was moved into the map, so the map owns it now. `String` is not `Copy`.
