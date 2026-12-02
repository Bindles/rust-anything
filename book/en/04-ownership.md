# Ownership

<div class="lede">

This is the idea that makes Rust different from every language you may know. It takes a little time
to see. Read this chapter slowly, run every example, and expect to read it twice. That is normal,
and it is not a sign that you are doing badly.

</div>

> **What you will learn.**
>
> - Where values live in memory: the stack and the heap.
> - The three ownership rules.
> - What a *move* is, and why the compiler stops you from using a moved value.
> - The difference between moving, copying and cloning.
> - What happens when you pass a value to a function.

## The problem ownership solves

Every program needs memory for its data. Some of that memory is taken while the program runs, for
example when you read a file or build a list from user input. Someone has to give the memory back
when it is no longer needed. There are three common ways to do that.

- **A garbage collector** (Java, Go, JavaScript, and in a related form Python). A part of the
  language runtime looks for unused data and frees it. It is easy for you, and it costs time and
  memory while the program runs.
- **By hand** (C, C++). You free memory yourself. This is fast, and it is easy to get wrong: free
  too early and you use dead data, free twice and you corrupt memory, forget and you leak.
- **Ownership** (Rust). A small set of rules, checked by the compiler, decides when each piece of
  memory is freed. There is no collector and no manual `free`. If your code breaks a rule, it does
  not compile.

The cost of the Rust way is that you must learn the rules. The rest of this chapter is those rules.

## Two places for data: the stack and the heap

The computer keeps your data in two places. You only need a rough picture of each.

The **stack** is fast and tidy. Think of a pile of plates. You can only add a plate on top and take
one from the top. Every variable with a size known in advance, like an `i32`, lives here. When a
function ends, its plates are removed.

The **heap** is a big open space. When you need room for something whose size is not known in
advance, such as text typed by a user, you ask for a piece of the heap and receive its address. That
address is small and has a fixed size, so it can sit on the stack. The data it points to stays on
the heap until someone frees it.

A `String` uses both (Figure 6). On the stack it keeps three small fields: a pointer to the
characters, how many it has now (the *length*), and how much room it has reserved (the *capacity*).
The characters themselves are on the heap.

<figure>
<img src="figures/stack-heap.svg"
alt="Figure 6. A String lives in two places. The small, fixed-size part is on the stack and points at the text on the heap." />
<figcaption aria-hidden="true"><strong>Figure 6.</strong> A String lives in two places. The small,
fixed-size part is on the stack and points at the text on the heap.</figcaption>
</figure>

This is the picture to keep in your head for the rest of the chapter. Ownership is mostly about the
heap part: *who is responsible for freeing it?*

## The three rules

> **The picture to keep.**
>
> 1.  Each value has an **owner**: for now, a variable.
> 2.  There can only be **one owner at a time**.
> 3.  When the owner goes **out of scope**, the value is **dropped**: its memory is freed.

*Scope* is the part of the code where a variable exists. It starts at the `let` and ends at the
closing brace `}` of the block it is in.

You can watch these rules work. This program defines a small type that prints a message when it is
dropped. Do not study how the type is written yet. Just read the output.

> **Predict first.**
>
> Three values are created: `a`, `b` and `c`. Which order do you think the “drop” lines appear in?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Output**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` is dropped as soon as its block ends. At the end of `main`, the values are dropped in the
**reverse** order they were made: `c` first, then `a`. You never wrote a line to free anything. Rust
inserted the call for you, at the closing brace.

## Moving a value

Now the part that surprises people. Here is a program with numbers:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Output**

``` text
x = 5, y = 5
```

Both are usable. Now the same shape, with a `String`.

> **Predict first.**
>
> Will this compile? There are only two possible answers, and you already know the three rules.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**What the compiler says**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

It does not compile. Read the error as a story (Figure 7): `s1` was born on line 2, *moved* on line
3, and used on line 5, after it was gone.

<figure>
<img src="figures/error-anatomy.svg"
alt="Figure 7. The parts of a compiler error, using the error above. Long lines are shortened. Read the numbers in order: what, where, how it started, where it moved, which line broke the rule, and a suggested fix." />
<figcaption aria-hidden="true"><strong>Figure 7.</strong> The parts of a compiler error, using the
error above. Long lines are shortened. Read the numbers in order: what, where, how it started, where
it moved, which line broke the rule, and a suggested fix.</figcaption>
</figure>

Why is `s1` gone? Look at what `let s2 = s1;` does to memory (Figure 8). Rust copies the three small
fields on the stack: pointer, length, capacity. It does **not** copy the text on the heap, because
that could be slow if the text is large. Now `s1` and `s2` both point at the same heap data. If both
were allowed to live, both would try to free it at the end, and the memory would be freed twice,
which is a serious bug.

Rules 1 and 2 prevent it. There can be only one owner, so after the line `let s2 = s1;` the owner is
`s2`, and `s1` is no longer valid. We say the value was **moved** from `s1` to `s2`.

<figure>
<img src="figures/move.svg"
alt="Figure 8. What let s2 = s1 does. Only the small stack part is copied. The old variable is crossed out, so only one owner will free the heap text." />
<figcaption aria-hidden="true"><strong>Figure 8.</strong> What let s2 = s1 does. Only the small
stack part is copied. The old variable is crossed out, so only one owner will free the heap
text.</figcaption>
</figure>

A move changes who is responsible for cleaning up. The heap text is not copied and nothing is freed.
Only the small stack part is copied (Figure 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Figure 9. Who owns the text, line by line. Ownership passes from s1 to s2 on the second line of the example, and s2’s closing brace frees the memory." />
<figcaption aria-hidden="true"><strong>Figure 9.</strong> Who owns the text, line by line. Ownership
passes from s1 to s2 on the second line of the example, and s2’s closing brace frees the
memory.</figcaption>
</figure>

> **Coming from another language?.**
>
> - **Python and JavaScript:** `s2 = s1` makes two names for the same object, and both names stay
>   valid. Rust does not allow that for owned data, because it would not know who frees the memory.
> - **C++:** in C++, `s2 = s1` makes a copy. Rust’s `let s2 = s1;` behaves like
>   `s2 = std::move(s1)`, except that no move constructor runs and the compiler **forbids** using
>   `s1` afterwards.
> - **Java and Go:** you never think about this, because a garbage collector handles it. Rust asks
>   for a little thinking up front, and in return there is no collector at run time.

## Copy: when a move is not a move

Why did the `i32` example work? Because an integer is entirely on the stack. It has no heap data, so
there is no one to free and nothing to confuse. A type like that is marked `Copy`: assigning it
makes a true, independent copy, and both variables stay valid.

Among the types you have met, these are `Copy`: all the integers, the floats, `bool`, `char`, `&`
references, and tuples and arrays made only of `Copy` types. A `String` is not, because it owns heap
data.

## Clone: a copy you ask for

If you really want two separate `String`s, say so with `.clone()`. It copies the heap data too.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Output**

``` text
s1 = hello, s2 = hello
```

Now there are two owners of two separate pieces of heap data. The word `.clone()` in the code is a
small signal: *this may be expensive.* Rust never copies heap data behind your back, and the word
`.clone()` is your signal that it happens.

> **Watch out.**
>
> Do not fix every ownership error by adding `.clone()`. It works, but it hides the real question:
> *should this part of the code own the data, or only look at it?* The next chapter gives you a
> better answer.

## Ownership and functions

Passing a value to a function works just like `let`. It moves.

> **Predict first.**
>
> `takes` receives a `String`. After the call, `main` prints `name`. Will it work?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**What the compiler says**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` gave the `String` to the function. The function’s parameter `s` became the owner, and
when `takes` ended, `s` went out of scope and the text was dropped. By line 8, there is nothing left
to print.

Look at the compiler’s `note`: *consider changing this parameter type to borrow instead*. That is
the idea of the next chapter.

One way out is to give the value back, by returning it:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Output**

``` text
Ada!
```

It works: `name` moves in, and a new owner moves out. It also feels clumsy. If you want to ask “how
long is this text?” you do not want to hand it over and get it back. For that, Rust has
*references*.

## Put the lines in order

> **Put the lines in order.**
>
> This program makes a `String`, makes an independent copy, adds `!` to the copy and prints both.
> Put the lines in order.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Try it

> **Try it.**
>
> 1.  Remove `.clone()` from the clone example and read the error.
> 2.  Make `x` and `y` in the number example `String`s, and see which line complains.
> 3.  In the `Noisy` example, add a fourth value `_d` inside a new inner block, and predict the
>     output before you run.
> 4.  Change `takes(name)` to `takes(name.clone())`. It compiles. Is that the right fix, or is there
>     a better one? (Keep your answer; [Chapter 5](05-borrowing.md) revisits it.)

## Check yourself

> **Check yourself.**
>
> 1.  State the three ownership rules.
> 2.  After `let b = a;`, when can you still use `a`, and when can you not?
> 3.  What does `.clone()` do that a move does not?
> 4.  When is a value dropped?
> 5.  What happens to `name` when you call `takes(name)` if `takes` has a `String` parameter?
> 6.  *From [Chapter 3](03-functions-and-control-flow.md):* What is the value of a block whose last
>     line ends with a semicolon?
>
> [Answers are at the back of the book.](answers.md#answers-04-ownership)

> **Recap.**
>
> - Each value has one owner. When the owner leaves scope, the value is dropped.
> - Assigning or passing an owned value **moves** it. The old variable cannot be used.
> - Simple, stack-only types such as numbers are `Copy`, so they are copied instead.
> - `.clone()` makes a real copy on request.
> - **The picture to keep:** a `String` is a small thing on the stack that points at text on the
>   heap, and exactly one variable owns it.
