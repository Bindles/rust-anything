# Structs and methods

<div class="lede">

Numbers and text are not enough for most programs. A bank account has an owner and a balance. A book
has a title and a page count. A *struct* lets you group related values under one name and give it
behavior.

</div>

> **What you will learn.**
>
> - How to define a struct and create values of it.
> - How to print a struct for debugging.
> - How to add methods and associated functions with `impl`.
> - How `&self`, `&mut self` and `self` connect to ownership and borrowing.

## Grouping data in a struct

A **struct** is a type you design. You list its **fields**, each with a name and a type.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**Output**

``` text
The Rust Programming Language has 560 pages
finished? false
```

You make a value by writing the struct’s name and giving every field a value, in any order. You
reach a field with a dot.

To change a field, the whole variable must be `mut`. Rust does not let you mark single fields as
changeable.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**Output**

``` text
Dune (412 pages) finished: true
```

When a variable has the same name as a field, you may write the name once. This is *field init
shorthand*:

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**Output**

``` text
(3, 4)
```

### The struct owns its fields

A struct *owns* the values inside it. The `Book` above owns its `title` string. When the `Book` is
dropped, its `title` is dropped with it. All the rules from [Chapter 4](04-ownership.md) apply:
moving a struct moves everything inside it, and a struct is only `Copy` if you ask for that and
every field is `Copy`.

## Printing a struct

If you try `println!("{}", book)`, it will not compile, because Rust does not know how you want a
`Book` to look. For debugging, add one line above the struct: `#[derive(Debug)]`. It asks the
compiler to write the code for you. Then use `{:?}`, or `{:#?}` for a version spread over many
lines.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**Output**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Methods

A **method** is a function that belongs to a struct. You write methods inside an `impl` block (short
for *implementation*). The first parameter of a method is always `self`, which stands for the value
the method is called on.

> **Predict first.**
>
> This code has a method called `area`. Before you run it, work out what it prints. Look at the
> three ways `self` is written. What do you think each one means?

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**Output**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

You call a method with a dot: `big.area()`. Rust passes `big` as `self` for you. The three forms of
`self` are the ownership rules in a new shape:

| Written as  | Meaning                                  | Chapter |
|-------------|------------------------------------------|---------|
| `&self`     | Borrow the value to **read** it.         | 5       |
| `&mut self` | Borrow the value to **change** it.       | 5       |
| `self`      | **Take** the value. The caller loses it. | 4       |

Most methods use `&self`. Use `&mut self` when the method changes the value, and `self` rarely: for
example when a method turns a value into a different thing.

## Associated functions

A function in an `impl` block with **no** `self` is an *associated function*. You call it with `::`
and the type’s name. The usual example is a function that creates a value, often named `new`. You
have already used one: `String::from`.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**Output**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

You can have as many `impl` blocks as you like. They are useful for grouping related functions.

> **Coming from another language?.**
>
> - **Python:** `&self` is like `self`, but Rust marks whether a method reads, changes or consumes
>   it. There is no `__init__`: a struct is made with its fields, and `new` is just a convention.
> - **JavaScript and Java:** there are no classes and no inheritance in Rust. A struct holds data,
>   and `impl` adds methods. For sharing behavior between types, you will use *traits* in [Chapter
>   10](10-traits-and-generics.md).
> - **C and C++:** a struct is like a C struct, and `impl` is like member functions. There is no
>   hidden pointer: `&self` is explicit.

## Tuple structs

A struct can also have unnamed fields. This is handy when a name for the whole thing is useful but
names for the parts are not.

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**Output**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` and a plain `f64` are different types, so you cannot pass a bare number where a distance is
expected.

## Put the lines in order

> **Put the lines in order.**
>
> This program defines a `Counter` with a method `increment`, then uses it. Put the lines in order.
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## Try it

> **Try it.**
>
> 1.  Add `#[derive(Debug)]` to `Book` and print it with `{:#?}`.
> 2.  Add a method `fn is_long(&self) -> bool` to `Book` that returns `true` above 500 pages.
> 3.  Make `grow` take `&self` instead of `&mut self` and read the error.
> 4.  Add `fn finish(&mut self)` to `Book`, which sets `finished` to `true`.

## Make it

> **Make it.**
>
> Build a `BankAccount` struct with `owner: String` and `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` starts at `0`. (Use `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` adds to the balance.
> - `withdraw(&mut self, amount: i64) -> bool` subtracts and returns `true` only if there is enough
>   money. Otherwise it changes nothing and returns `false`.
> - `describe(&self) -> String` returns text like `Ada: 80`. (Use `format!("{}: {}", ...)`, which
>   works like `println!` but returns a `String`.)
>
> Create an account, make some deposits and one failing withdrawal, and print the results.

## Check yourself

> **Check yourself.**
>
> 1.  What is the difference between a method and an associated function?
> 2.  What are the three forms of the first parameter, and what does each mean for ownership?
> 3.  What do you add above a struct so that `{:?}` works?
> 4.  Can you make just one field of a struct changeable?
> 5.  *From [Chapter 5](05-borrowing.md):* Why can you not call `big.grow(5)` if `big` was made with
>     plain `let`?
> 6.  *From [Chapter 4](04-ownership.md):* If a function takes `book: Book` by value, what happens
>     to your variable?
>
> [Answers are at the back of the book.](answers.md#answers-06-structs-and-methods)

> **Recap.**
>
> - A struct groups named fields into one type. It owns what is inside it.
> - `#[derive(Debug)]` lets you print it with `{:?}` and `{:#?}`.
> - Methods live in `impl` blocks. `&self` reads, `&mut self` changes, `self` consumes.
> - Functions without `self`, such as `new`, are called with `::`.
