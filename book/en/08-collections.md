# Collections: Vec, String and HashMap

<div class="lede">

Arrays have a fixed size. Real programs need lists that grow, text that changes, and lookups by
name. The standard library gives you three collections for that, and they cover most of what
beginners need.

</div>

> **What you will learn.**
>
> - How to use `Vec<T>`, a growable list.
> - How `String` really works, and why you cannot index it with a number.
> - How to use `HashMap<K, V>` to look things up by key.
> - How ownership and borrowing apply to values inside collections.

## Vec: a list that grows

A `Vec<T>` (say “vector”) holds any number of values of one type `T`, one after another. The values
live on the heap, so the list can grow while the program runs.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Output**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` makes an empty list, and `push` adds to the end. The `vec![...]` macro makes a list
with starting values. You read an item with `scores[0]`, counting from zero.

### When the index is wrong

> **Predict first.**
>
> What happens if you ask for an item that is not there, like `v[99]` in a list of three?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**What the program says**

``` text
index out of bounds: the len is 3 but the index is 99
```

The program stops with a *panic*. That is a safe way to fail: it ends the program with a message,
instead of reading memory that is not yours, as it might in C. If a missing item is normal and not a
bug, use `get`, which returns an `Option`:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Output**

``` text
no item at 99
Some(2)
```

### Going through a Vec

Use `for`. Borrow the list with `&` to read, or with `&mut` to change each item. If you write
`for x in v` without a borrow, the loop **takes** the list, because `for` moves the thing it goes
through.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Output**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

In the second loop, `x` is a `&mut i32`: a reference to the item. The `*` in `*x *= 10` means “the
thing `x` points at”. You need it to change the number itself.

You have met the rule from [Chapter 5](05-borrowing.md) here too. You cannot `push` to `v` while a
loop is reading it. The loop holds a `&` reference, so the writer must wait.

### How a Vec grows

A `Vec` keeps spare room, so that most pushes do not need new memory. Its *length* is how many items
it holds. Its *capacity* is how many it has room for. When it is full, it asks for a bigger block,
usually twice as big, and moves the items there. We measured it (Figure 13). You do not need to
manage this. It is worth knowing, because it explains why the `push` in [Chapter 5](05-borrowing.md)
can invalidate a reference.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Output**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Figure 13. Capacity of a Vec&lt;i32&gt; as 100 values are pushed. The exact numbers are an implementation detail and may change in other versions of Rust." />
<figcaption aria-hidden="true"><strong>Figure 13.</strong> Capacity of a <code>Vec&lt;i32&gt;</code>
as 100 values are pushed. The exact numbers are an implementation detail and may change in other
versions of Rust.</figcaption>
</figure>

## String: text that grows

A `String` is a `Vec` of bytes that is known to be valid text. That is why they behave alike. You
make one, add to it, and join strings:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Output**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Look at `a + "-" + &b`. The `+` takes `a` by value, so `a` is moved and cannot be used again. The
right side is borrowed text. The `format!` macro is the easy way: it works like `println!` and gives
back a new `String`, and it does not move anything.

### Why you cannot index a String

You have probably tried `s[0]` in another language. Rust says no.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**What the compiler says**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

The reason is Unicode. Text is stored as UTF-8, in which one character can take one to four bytes.
Byte 0 might be half of a character. Count the bytes and the characters of `"héllo"`:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Output**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` counts **bytes**. `é` takes two. Use `.chars()` to go through characters (a letter with an
accent written as two parts counts as two), and slice with a range (`&s[0..2]`) only if you are sure
of the byte positions. A slice that cuts a character in half panics. Being strict here prevents a
whole family of text bugs.

## HashMap: look things up by key

A `HashMap<K, V>` stores pairs: a key of type `K` and a value of type `V`. You ask for a value by
its key, and it is found quickly. It is what other languages call a dictionary, map or object.

It is not in the prelude, so bring it in with `use`:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Output**

``` text
Some(36)
None
2
Some(37)
```

`get` returns an `Option`, because the key may not exist. Inserting an existing key replaces its
value. Because the keys here are owned `String`s, `insert` takes them: the map becomes the owner.

### Counting with entry

A very common job is “add one to the count for this key, starting at zero if it is new”. The `entry`
method does that in one line:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Output**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Read the key line in pieces. `counts.entry(word)` looks up the key. `.or_insert(0)` puts in a `0` if
it is new, and either way gives back a mutable reference to the value. The `*` and `+= 1` then add
one.

> **Watch out.**
>
> A `HashMap` has **no fixed order**. If you print it by looping, the order can differ between runs.
> Collect the items into a `Vec` and sort it first, as the example does, whenever the order matters.

> **Coming from another language?.**
>
> - **Python:** `Vec` is a `list`, `HashMap` is a `dict`. Python’s `dict` remembers insertion order,
>   and a Rust `HashMap` does not. The sorted `Vec` is like `sorted(d.items())`.
> - **JavaScript:** `Vec` is an `Array`, `HashMap` is a `Map`. Rust lists hold one type only.
> - **Java and C#:** `Vec<T>` is `ArrayList<T>`/`List<T>`, `HashMap<K, V>` is
>   `HashMap`/`Dictionary`.

## Put the lines in order

> **Put the lines in order.**
>
> This program keeps the scores above 50 from a list and prints how many there are. Put the lines in
> order.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Try it

> **Try it.**
>
> 1.  Add a line that pops the last item of `scores`: `let last = scores.pop();`. What type is
>     `last`?
> 2.  In the counting example, count the **letters** of a word instead of its words. Use `.chars()`.
> 3.  Try `let c = s.chars().nth(0);` on a `String`. What does it return?
> 4.  Put `v.push(4)` inside the `for x in &v` loop and read the error.

## Make it

> **Make it.**
>
> Write a program that stores a name-to-phone-number map, adds three entries, and then looks up two
> names, one present and one missing. Print `not found` for the missing one with `match`.
>
> Extension: write `fn longest(words: &[String]) -> Option<&String>` that returns the longest word,
> or `None` for an empty list.

## Check yourself

> **Check yourself.**
>
> 1.  What does `Vec::get(i)` return, and how is it different from `v[i]`?
> 2.  Why does `for x in v` stop you from using `v` after the loop, and what do you write to keep
>     `v`?
> 3.  Why does Rust not allow `my_string[0]`?
> 4.  What does `*counts.entry(word).or_insert(0) += 1;` do?
> 5.  Why should you sort before printing a `HashMap`?
> 6.  *From [Chapter 7](07-enums-and-match.md):* What are the two variants of `Option<T>`?
> 7.  *From [Chapter 5](05-borrowing.md):* Why can you not `push` to a `Vec` while you hold a
>     reference to one of its items?
>
> [Answers are at the back of the book.](answers.md#answers-08-collections)

> **Recap.**
>
> - `Vec<T>` is a growable list. Use `get` when a missing item is normal.
> - `String` is growable text stored as UTF-8. You cannot index it by number, but you can walk its
>   `chars()`.
> - `HashMap<K, V>` looks up values by key. `entry(...).or_insert(...)` is the way to count or
>   group.
> - Collections own their items. Borrow them (`&`, `&mut`) to read or change them without taking
>   them.
