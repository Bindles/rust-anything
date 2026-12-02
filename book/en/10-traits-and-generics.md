# Traits and generics, gently

<div class="lede">

So far every function has worked with one specific type. Often you want the same code to work for
many types: find the largest of any list of things that can be compared, or print anything that can
say its name. Generics and traits are how Rust does that. We only take the first, gentle step here.

</div>

> **What you will learn.**
>
> - What a generic function is, and what `T` means.
> - What a trait is, and how to implement one for your own types.
> - How to say “any type that can do this” with a trait bound.
> - The traits you will use all the time: `Debug`, `Display`, `Clone`, `PartialEq`.
> - What the compiler means when it mentions a *lifetime*, and what to do about it for now.

## You have used generics already

Look back: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. The part in angle brackets is a *type
parameter*. `Vec<T>` is one definition that works for any `T`. That is a **generic** type.

You can write generic functions too. Start with a function that finds the largest number in a list,
for `i32` only:

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**Output**

``` text
9
```

To make it work for every type, replace `i32` with a type parameter `T`:

> **Predict first.**
>
> We changed `i32` to `T` and nothing else. Will it compile? What could be wrong with comparing two
> values of an unknown type?

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**What the compiler says**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T` could be *any* type, and not every type can be compared with `>`. A type that stands for
“anything” can do nothing, until you say what it must be able to do. The compiler’s help line shows
exactly how: **restrict `T` with a trait**.

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**Output**

``` text
9
1.5
zebra
```

One function now works for integers, floats and text. `T: PartialOrd` reads as “any type `T` that
can be compared in order”. That condition is a **trait bound**.

## Traits: shared behavior

A **trait** is a list of things a type can do. It is a promise: *any type that implements this trait
has these methods.* If you know interfaces from Java, C# or TypeScript, a trait is very close.

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**Output**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` lists the method signature. `impl Speak for Dog { ... }` says “`Dog` keeps
that promise” and gives the body. A type can implement many traits.

Now write a function that accepts **any** type that implements `Speak`:

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**Output**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` and `<T: Speak>` mean the same thing. The first is shorter, and the second is more
flexible. Rust turns each into specialised machine code for each type you actually use, so there is
no run-time lookup, and the speed matches a function you wrote by hand for each type. The price is
paid at build time: more code to compile and a bigger program. (Rust also has a way to decide at run
time. It is for later.)

A trait may include a *default* method, which types can use as it is or replace:

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**Output**

``` text
Hello, Ada!
```

## Traits you will use every day

The standard library defines many traits. A few appear in almost every program.

| Trait        | What it gives you                              | How you get it                     |
|--------------|------------------------------------------------|------------------------------------|
| `Debug`      | Printing with `{:?}`                           | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                     | `#[derive(Clone)]`                 |
| `Copy`       | Copy instead of move (small, stack-only types) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` and `!=`                                  | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>`, and so on                            | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Printing with `{}`                             | You write it by hand               |

`derive` asks the compiler to write the implementation for you. Here is a type with several derived
traits:

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**Output**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Because `Point` is `Copy`, `let b = a;` copies instead of moving (compare [Chapter
4](04-ownership.md)).

`Display` cannot be derived, because only you know how your type should look. Without it,
`println!("{}", p)` is an error:

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**What the compiler says**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

So write it:

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**Output**

``` text
(1, 2)
(1, 2)
```

The shape of `fmt` is always the same: you write into `f` with `write!`. As a bonus, anything that
implements `Display` gets `.to_string()` for free.

> **Coming from another language?.**
>
> - **Java, C#, TypeScript:** a trait is like an interface. Differences: a type gets a trait with a
>   separate `impl` block, and you can implement your own trait for a type from the standard
>   library.
> - **Python:** a trait is like a protocol or an abstract base class. `Display` is `__str__`,
>   `Debug` is `__repr__`, `PartialEq` is `__eq__`.
> - **C++:** generics are like templates, with one difference: the trait bound is checked when the
>   function is written, not at each use, so error messages are short. (C++20 concepts do something
>   similar.)
> - **Go:** like an interface, but a type says explicitly which traits it implements.

## A first look at lifetimes

You will soon meet an error about *lifetimes*. It is better to see it here, with a calm explanation,
than to meet it later in a hurry.

> **For later.**
>
> Lifetimes are a larger topic, and this book does not need more than this page. You will rarely
> write them as a beginner.

Here is a function that returns the longer of two strings:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**What the compiler says**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

The function returns a reference. A reference must point at something that lives long enough
([Chapter 5](05-borrowing.md)). The compiler needs to know: does the answer borrow from `a`, or from
`b`? You tell it with a **lifetime name**, written `'a`. It means: “the result lives no longer than
the inputs it came from.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Output**

``` text
hello
```

A lifetime is how long a reference stays valid, and `'a` is just its name. In a signature it is a
label that connects the references that go in with the reference that comes out. It does not change
how long anything lives. It only tells the compiler how they relate, so it can check your code. When
the compiler asks for one, add the label it suggests, as above. If a function has exactly one
reference among its inputs (or is a method that takes `&self`), the compiler fills the label in for
you. That is why `first_word(s: &str) -> &str` in [Chapter 5](05-borrowing.md) compiled without it.

## Put the lines in order

> **Put the lines in order.**
>
> This program defines a trait `Area`, implements it for `Square`, and prints an area. Put the lines
> in order.
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## Try it

> **Try it.**
>
> 1.  Add a third type that implements `Speak` and call `announce` on it.
> 2.  Add `#[derive(Debug)]` to `Robot` and print it with `{:?}`.
> 3.  Change `Point` so `a == b` is false, then derive `PartialOrd` and try `a < b`.
> 4.  In `longest`, remove the `<'a>` and read the error again. What does `help:` say now?

## Make it

> **Make it.**
>
> Write a trait `Shape` with a method `fn area(&self) -> f64` and a method
> `fn name(&self) -> String`. Implement it for `Circle { radius: f64 }` and
> `Rect { w: f64, h: f64 }`. Write a generic function `fn describe<T: Shape>(shape: &T) -> String`
> that returns text like `circle: 78.5`.

## Check yourself

> **Check yourself.**
>
> 1.  What does the `T` in `fn largest<T: PartialOrd>` stand for? What does `: PartialOrd` add?
> 2.  What is a trait, in one sentence?
> 3.  What is the difference between `Debug` and `Display`? Which one can you derive?
> 4.  What does `#[derive(Clone, Copy)]` change about a struct?
> 5.  What does a lifetime like `'a` tell the compiler?
> 6.  *From [Chapter 7](07-enums-and-match.md):* What is `Option<T>`?
> 7.  *From [Chapter 4](04-ownership.md):* What is the difference between moving and copying?
>
> [Answers are at the back of the book.](answers.md#answers-10-traits-and-generics)

> **Recap.**
>
> - A generic function or type uses a type parameter, such as `T`, to work with many types.
> - A trait is a set of methods a type promises to have. `impl Trait for Type` keeps the promise.
> - A trait bound (`T: Speak` or `&impl Speak`) says what a generic type must be able to do.
> - `derive` writes common traits for you. `Display` you write yourself.
> - A lifetime label such as `'a` connects the references that come in with the one that goes out.
