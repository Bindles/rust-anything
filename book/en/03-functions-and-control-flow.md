# Functions and control flow

<div class="lede">

Now you can store values. This chapter is about doing things with them: grouping steps into
functions, making choices with `if`, and repeating work with loops. It also teaches the one idea
that surprises most newcomers: in Rust, almost everything is an expression.

</div>

> **What you will learn.**
>
> - How to write a function with parameters and a return value.
> - The difference between a statement and an expression.
> - `if`, `loop`, `while` and `for`.
> - Why a stray semicolon can break a function.

## Functions

You have already written one function: `main`. Here is a second one.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Output**

``` text
2 + 3 = 5
```

Read the first line in parts:

- `fn add` says “a function named `add`”.
- `(a: i32, b: i32)` lists the *parameters*. Each one has a name and a type. Rust always makes you
  write the types here.
- `-> i32` says the function *returns* an `i32`.
- The body is `a + b`. There is no `return` and no semicolon. That is on purpose, and the next
  section explains why.

A function that returns nothing has no `->`. You have seen this with `main`.

## Statements and expressions

Rust has two kinds of lines.

- A **statement** does something and gives back no value. `let x = 5;` is a statement.
- An **expression** works out a value. `a + b` is an expression. So is `5`. So is a call like
  `add(2, 3)`.

A block `{ ... }` is an expression too. Its value is the value of its last line, **if that line has
no semicolon**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Output**

``` text
y is 4
```

The inner block makes `x`, and its last line `x + 1` has no semicolon, so the block’s value is `4`.
That value goes into `y`. A function body is a block, so the last expression without a semicolon is
the value the function returns. This is why `a + b` worked above.

### The semicolon trap

Adding a semicolon turns an expression into a statement, and a statement has no value.

> **Predict first.**
>
> This version of `add_one` has a semicolon after `x + 1`. Will it compile? What will the compiler
> say?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**What the compiler says**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

The function promised an `i32` and returned `()`, which is Rust’s name for “nothing”. The compiler
points at the semicolon and tells you to remove it. This is one of the most common beginner errors,
and now you know it by sight.

You can also leave a function early with `return`. Use it when you want to stop in the middle:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Output**

``` text
negative
zero
positive
```

Ignore `&'static str` for now: it is the type of text written between quotes in the code. You will
meet it properly in the next two chapters.

## Making choices with if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Output**

``` text
mild
```

Two rules are different from many languages:

1.  You do not need parentheses around the condition.
2.  The condition must be a `bool`. Rust will not treat a number as true or false.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**What the compiler says**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Because `if` is an expression, it can give a value. Each branch must have the same type:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Output**

``` text
7 is odd
```

The `%` sign gives the remainder after division. An `if` that gives a value does the job of the
ternary `? :` in other languages. It is just an ordinary `if`.

## Repeating work

Rust has three loops.

**`loop`** repeats forever, until you `break`. You can give `break` a value, and the loop is an
expression too.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Output**

``` text
result is 40
```

`count += 1` is short for `count = count + 1`.

**`while`** repeats as long as a condition is true.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Output**

``` text
3...
2...
1...
liftoff
```

**`for`** goes through the items of something. It is the loop you will use most.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Output**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` is a *range*: it starts at 1 and stops **before** 4. `1..=3` includes the last number.
`.rev()` goes backwards. When you loop over the items themselves, as in `for name in names`, there
is no index to get wrong.

`continue` skips the rest of this round and goes to the next one. `break` leaves the loop.

## Putting it together

This program prints a number, or a word for numbers that divide by 3 or 5. It uses a function, a
loop and an `if` chain.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Output**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

The function returns a `String`, an owned piece of text that can be made at run time.
(`String::from("fizz")` makes one from a quoted literal.) We will explain why there are two kinds of
text in [Chapter 4](04-ownership.md). For now, notice that every branch of the `if` returns a
`String`, and none of them ends with a semicolon.

## Comments

Anything after `//` is ignored by the compiler. Use comments to say **why**, not what.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Output**

``` text
90
```

## Put the lines in order

> **Put the lines in order.**
>
> These lines make a program that prints `3`, `2`, `1`, then `go!`. Put them in the right order.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Try it

> **Try it.**
>
> 1.  In the fizzbuzz program, change the loop to `1..=30`.
> 2.  Make `label` also return `"bang"` for numbers that divide by 7.
> 3.  Put a semicolon after the last expression of `label` and read the error.
> 4.  Write a `for` loop that prints the even numbers from 2 to 10. Use `.step_by(2)`:
>     `for i in (2..=10).step_by(2)`.

## Make it

> **Make it.**
>
> Write a function `fn is_leap(year: u32) -> bool`. A year is a leap year if it divides by 4, except
> years that divide by 100, unless they also divide by 400. Then print whether each year from 1896
> to 1912 is a leap year.
>
> Hint: you can combine conditions with `&&` (and), `||` (or) and `!` (not).

## Check yourself

> **Check yourself.**
>
> 1.  A function ends with `a * b;`, with a semicolon, and has `-> i32`. What does the compiler say,
>     and what is the fix?
> 2.  What is the value of this block? `{ let a = 2; a + 1 }`
> 3.  Does `for i in 1..5` include 5?
> 4.  Why does Rust refuse `if 1 { ... }`?
> 5.  *From [Chapter 2](02-values-and-variables.md):* What does `let x = 5;` followed by
>     `let x = "five";` do, and why does it work?
> 6.  *From [Chapter 2](02-values-and-variables.md):* How do you make a variable you can change?
>
> [Answers are at the back of the book.](answers.md#answers-03-functions-and-control-flow)

> **Recap.**
>
> - A function lists typed parameters and `->` a return type. The last expression, with no
>   semicolon, is its value.
> - A semicolon turns an expression into a statement that has no value.
> - `if` conditions must be `bool`, and `if` itself can give a value.
> - `loop`, `while` and `for` repeat work. `for` over a range is the usual choice.
