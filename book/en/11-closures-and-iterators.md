# Closures and iterators

<div class="lede">

Loops with counters and `if`s work, and many Rust programmers prefer a shorter style: describe what
should happen to a list, step by step, and let Rust do the looping. That style uses two ideas: small
unnamed functions called closures, and iterators.

</div>

> **What you will learn.**
>
> - What a closure is, and how it can use variables from around it.
> - What an iterator is, and how `map`, `filter`, `sum` and `collect` fit together.
> - Why iterator code is lazy.
> - The difference between `iter()`, `iter_mut()` and `into_iter()`.

## Closures

A **closure** is a small function written in the middle of other code, with no name. Its parameters
go between vertical bars `| |`, and its body follows.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Output**

``` text
5
42
```

You can skip the types, because Rust works them out from how the closure is used. For more than one
line, use braces, just as with a function.

A closure can also **use the variables around it**. A normal function cannot.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Output**

``` text
15
30
```

The closure *captures* `factor` by borrowing it, so the usual rules apply: while the closure exists,
`factor` cannot be changed. If you need the closure to take ownership, put the word `move` before
the bars. You will mostly need that when you start threads, so we leave it for later.

Closures are usually passed to other functions that need a little behavior from you. The best-known
are the iterator methods in the next section.

## Iterators

An **iterator** is something that gives you items one at a time. You already use one in
`for x in &v`. The `for` loop asks the iterator for the next item until there are none.

Iterators have many useful methods. Here is the most common pattern in Rust, a *pipeline*: start
with some items, change them step by step, and gather the result (Figure 15).

<figure>
<img src="figures/iterator.svg"
alt="Figure 15. An iterator pipeline. Each step does one small thing. Nothing runs until collect asks for the results." />
<figcaption aria-hidden="true"><strong>Figure 15.</strong> An iterator pipeline. Each step does one
small thing. Nothing runs until collect asks for the results.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Output**

``` text
[20, 40, 60]
```

Read it from the top as a sentence: *take the numbers, keep the even ones, multiply each by ten,
collect into a list.*

- `.iter()` starts an iterator that **borrows** each item (so each `n` is a `&i32`).
- `.filter(|n| ...)` keeps the items for which the closure returns `true`. Here `n` is a `&&i32`.
  The `*n` removes one `&`, and Rust can still use a `&i32` with `%`. To get the plain number, write
  `**n`, as the next example does.
- `.map(|n| n * 10)` turns each item into something else.
- `.collect()` gathers the results into a new collection. The type annotation `Vec<i32>` tells it
  which kind.

Other methods you will use all the time:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Output**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` adds everything. `count` counts. `find` gives the first match, as an `Option` because there
might be none. `any` and `all` answer yes-or-no questions. `enumerate` pairs each item with its
position, and `zip` walks two lists side by side. `take(2)` stops after two items.

### Iterators are lazy

Methods like `map` and `filter` do not do any work when you call them. They build a *plan*. The work
happens only when something asks for results, such as `collect`, `sum` or a `for` loop.

> **Predict first.**
>
> This program makes an iterator with a `println!` inside it, then prints “before collect”, then
> collects. In what order do the lines appear?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Output**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Nothing was visited until `collect`. Laziness is good: a pipeline does one pass over the data and
makes no temporary lists between the steps, so in a release build it usually runs about as fast as
the loop you would have written by hand.

## Three ways to start an iterator

How an iterator treats the items matters for ownership. There are three common starts:

| Method                           | Gives you                               | The list afterwards |
|----------------------------------|-----------------------------------------|---------------------|
| `.iter()`                        | `&T`: a borrow of each item             | Still yours         |
| `.iter_mut()`                    | `&mut T`: a mutable borrow of each item | Still yours         |
| `.into_iter()` on an owned `Vec` | `T`: each item itself                   | **Used up**         |

(`.into_iter()` on a *borrowed* list, as in `for x in &v`, gives `&T` and leaves the list alone.)
Use `.iter()` unless you have a reason not to. `into_iter()` is for when you want to take the items
out, for example to move `String`s into a new list. After it, the old list is gone, and this is the
same move you learned in [Chapter 4](04-ownership.md):

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**What the compiler says**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

The compiler even names the culprit with the note *moved due to this method call*. The fix is to use
`.iter()` and `.map(|n| n.to_uppercase())`, which only borrows each name.

## Sorting with a closure

Sorting is a good place to use a closure:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Output**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` sorts by a value that the closure computes. Equal keys keep their earlier order (so
`kiwi` stays before `pear`). `sort_by` gives you two items to compare, and `b.cmp(a)` reverses the
order.

> **Coming from another language?.**
>
> - **Python:** `filter(...).map(...)` is like a generator pipeline or a list comprehension:
>   `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` is `array.filter().map()`. The difference: in
>   Rust it is lazy and makes no temporary arrays.
> - **Java:** it is the `Stream` API. **C#:** it is LINQ. **C++:** it is ranges.

## Put the lines in order

> **Put the lines in order.**
>
> This program squares each number and prints the total. Put the lines in order.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Try it

> **Try it.**
>
> 1.  Change the filter in the first pipeline to keep numbers greater than 3.
> 2.  Turn a list of words into a list of their lengths, with `.map(|w| w.len())`.
> 3.  Use `.iter().max()` and `.iter().min()` on a list. What type do they return? Why?
> 4.  Rewrite a `for` loop from an earlier chapter as an iterator pipeline.

## Make it

> **Make it.**
>
> Given `let text = "the quick brown fox jumps over the lazy dog";`, write a program that prints:
>
> 1.  how many words have more than 3 letters,
> 2.  the longest word, using `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  a `Vec<String>` of the words in upper case.

## Check yourself

> **Check yourself.**
>
> 1.  What does `|a, b| a + b` mean?
> 2.  Why can a closure use a variable defined outside it, when a function cannot?
> 3.  What does *lazy* mean for iterators? When does the work happen?
> 4.  What is the difference between `.iter()` and `.into_iter()` for a `Vec<String>`?
> 5.  What does `.collect()` need to know, and how do you tell it?
> 6.  *From [Chapter 9](09-errors.md):* What does `?` do on an `Err`?
> 7.  *From [Chapter 8](08-collections.md):* What does `get` return?
>
> [Answers are at the back of the book.](answers.md#answers-11-closures-and-iterators)

> **Recap.**
>
> - A closure is a small unnamed function: `|x| x * 2`. It can use the variables around it.
> - An iterator pipeline starts with `.iter()`, changes items with `map` and `filter`, and finishes
>   with `collect`, `sum` or similar.
> - Iterators are lazy: one pass, no temporary lists, and in a release build usually as fast as a
>   hand-written loop.
> - `.iter()` borrows, `.iter_mut()` borrows mutably, `.into_iter()` takes the items and uses up the
>   list.
