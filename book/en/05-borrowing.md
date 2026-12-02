# References and borrowing

<div class="lede">

Last chapter ended with a problem: handing a value to a function means losing it. The fix is to let
the function *borrow* the value instead. Borrowing has one simple rule, and most of the borrowing
errors you will see come from breaking it.

</div>

> **What you will learn.**
>
> - How `&` lets code look at a value without owning it.
> - How `&mut` lets code change a borrowed value, and why only one may exist at a time.
> - The rule: many readers, or one writer, never both.
> - What a slice is, and why `&str` is the right type for text parameters.

## Borrowing: look, don’t take

A **reference** is an address you can follow to reach a value that someone else owns. You make one
with `&`. Making a reference is called **borrowing**: like a book from a library, you can use it,
and you must give it back. You do not own it.

Compare this program with the clumsy one at the end of [Chapter 4](04-ownership.md):

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Output**

``` text
'Ada Lovelace' has 12 bytes
```

Two small marks do all the work. `&name` in the call *lends* `name` to the function. `s: &String` in
the signature says the parameter is a reference to a `String`. When `length` ends, `s` goes out of
scope, but it does not own the text, so nothing is dropped. After the call, `main` still owns `name`
and can print it.

The word *borrow* is exact. The owner stays the owner the whole time.

## Changing a borrowed value

> **Predict first.**
>
> This function tries to add an exclamation mark to the borrowed string. Will it compile?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**What the compiler says**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

A plain `&` reference is read-only, the same way a variable is fixed unless you write `mut`. To
change a borrowed value you need a **mutable reference**, `&mut`. The variable, the call and the
parameter must all say so:

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Output**

``` text
hi!!
```

Three places say `mut`: the variable (`let mut s`), the call (`&mut s`) and the parameter
(`&mut String`). That is on purpose. A reader can see from the call alone that `s` may change.

## The rule: many readers, or one writer

Here is the rule that makes Rust’s references safe. At any moment, you may have either:

- **any number of `&` references** (readers), **or**
- **exactly one `&mut` reference** (a writer),

and never both at once.

It is the same idea as a notice board. Many people can read it together. While one person is
repainting it, nobody else should read it or paint it, because they would see a mess. Rust checks
this rule when the program is compiled, so it never costs anything at run time.

Let us break it. (Figure 10 shows the idea first.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Figure 10. What you may do with v, line by line. While the reference first is alive (the second and third lines of the example), v can be read but not changed. After first’s last use, v is fully usable again." />
<figcaption aria-hidden="true"><strong>Figure 10.</strong> What you may do with v, line by line.
While the reference first is alive (the second and third lines of the example), v can be read but
not changed. After first’s last use, v is fully usable again.</figcaption>
</figure>

> **Predict first.**
>
> `first` is a reference to the first item of `v`. Then `v` changes, then `first` is printed. Will
> it compile? If you think not, which line does the compiler blame?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**What the compiler says**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Why is this dangerous? `push` may need more room, so it may move all the numbers to a new place in
memory and free the old place. Then `first` would point at freed memory. In C or C++ this compiles
and sometimes crashes. In Rust it cannot be built.

The error again tells a story with three lines: where the reader was made (line 3), where the writer
tries to start (line 4), and where the reader is **used again** (line 5). That last line is the
important one. A borrow lasts from where it is made to its **last use**, not to the end of the
block. Move the `println!` above the `push` and the program compiles:

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Output**

``` text
1
[1, 2, 3, 4]
```

Two writers at once break the same rule:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**What the compiler says**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **The picture to keep.**
>
> **Think of each variable as having permissions.** An owned, `mut` variable can *read*, *write* and
> *own*. While a `&` reference to it is alive, it loses the right to write, and the right to give
> the value away (to move it or drop it). While a `&mut` reference is alive, it loses everything
> until that reference is done. When the last use of a reference has passed, the permissions come
> back.
>
> This way of thinking comes from research at Brown University, where readers of a chapter that
> taught ownership as permissions scored higher on an ownership test than readers of the original
> chapter (Crichton, Gray and Krishnamurthi, 2023). We use it the same way in the figure above.

> **Coming from another language?.**
>
> - **C and C++:** a Rust reference is like a pointer or a C++ reference, except it is always valid
>   and the compiler checks the rule above. The bugs it prevents are iterator invalidation, use
>   after free and data races.
> - **Python, JavaScript, Java:** every object variable is already a reference there, and anyone may
>   change the object at any time. Rust makes you say who may change what, and checks it.

## A reference cannot outlive its owner

There is one more guarantee. A reference may never point at something that has been dropped.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**What the compiler says**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` lives only inside the inner braces. When the block ends, `x` is dropped. `r` would then point at
nothing. Rust rejects this program. In C, it compiles and prints garbage, or crashes.

## Slices: a window into data

A **slice** is a reference to part of a sequence. It holds a pointer to the start and a length, and
it owns nothing.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Output**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` means “bytes 0 up to, but not including, 5”. The type of `hello` is `&str`: *a
borrowed piece of text*. The type of `middle` is `&[i32]`: *a borrowed piece of an array of `i32`*.

Slices fix a real bug. Here is a function that finds the first word by returning the **position** of
the first space:

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Output**

``` text
end = 5, but s is now ""
```

The program compiles, and it is wrong. `end` is a number with no link to `s`, so it stays `5` after
`s` is cleared. Using it to slice `s` would panic, because `5` is past the end of an empty string.
The compiler cannot know that `5` belongs to `s`. Return a slice instead:

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**What the compiler says**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Now the same rule from earlier catches the bug. `word` is a reader of `s`, and `clear` is a writer,
while the reader is still going to be used. A mistake that was silent is now a compile error, with a
message that tells you why.

(In this function, `&s[..i]` means “from the start up to `i`”. The `&str` return type has a hidden
connection to the parameter: the result borrows from `s`. The compiler fills that in by itself in
simple cases like this. We say more in [Appendix D](a4-next-steps.md).)

### Use `&str` for text parameters

String literals, such as `"hello"`, have the type `&str`: they are slices into the program itself.
Their full type is `&'static str`, where `'static` means the text lasts as long as the program. A
function that takes `&str` accepts a literal, a part of a `String`, and a whole `String` borrowed
with `&`:

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Output**

``` text
LITERAL
RUST
RU
```

So prefer `&str` over `&String`, and `&[T]` over `&Vec<T>`, for parameters you only read. Your
function becomes usable in more places and it costs nothing.

## Put the lines in order

> **Put the lines in order.**
>
> This program lends a `String` to a function that adds a word to the end, then prints it. Put the
> lines in order.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Try it

> **Try it.**
>
> 1.  In the `first` and `push` example, move `v.push(4)` above `let first = &v[0];`. Does it
>     compile? Why?
> 2.  Make two `&` references to the same `String` at once and print both. This works. Why does it
>     not break the rule?
> 3.  Make one `&` and one `&mut` to the same value, then use both. Read the error.
> 4.  Pass a slice of an array to a function that has the parameter `numbers: &[i32]`.

## Make it

> **Make it.**
>
> Write `fn longest_word(text: &str) -> &str`, which returns the longest word in a text. Use
> `text.split_whitespace()` to go through the words. Then call it on a literal and on a `String`.
>
> Write `fn make_loud(s: &mut String)`, which turns the text into upper case in place. (Use
> `*s = s.to_uppercase();`. The `*` means “the value that `s` points to”.)

## Check yourself

> **Check yourself.**
>
> 1.  What is the difference between `&` and `&mut`?
> 2.  State the borrowing rule in one sentence.
> 3.  Why is `let first = &v[0]; v.push(4); println!("{first}");` an error?
> 4.  What is the type of `"hello"`?
> 5.  Why is `fn count(text: &str)` better than `fn count(text: &String)`?
> 6.  *From [Chapter 4](04-ownership.md):* After `let b = a;`, with `a` a `String`, why can you not
>     print `a`?
> 7.  *From [Chapter 3](03-functions-and-control-flow.md):* What does a function return if its last
>     line is `x + 1;`?
>
> [Answers are at the back of the book.](answers.md#answers-05-borrowing)

> **Recap.**
>
> - `&x` borrows without owning. `&mut x` borrows with permission to change.
> - Many readers, or one writer, never both. A borrow lasts until its last use.
> - A reference can never outlive the value it points to.
> - A slice (`&str`, `&[T]`) is a borrowed window into a sequence.
> - **The picture to keep:** every variable has permissions (read, write, own), and borrows take
>   some of them away until they are done.
