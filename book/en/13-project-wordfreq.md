# Project: a word counter

<div class="lede">

You now know enough Rust to build a real tool. In this chapter we write `wordfreq`: a command-line
program that reads a text file and prints its most common words. We build it in small steps, test
it, and use almost every idea from the book.

</div>

> **What you will learn.**
>
> - How to plan a program in small, testable pieces.
> - How to combine `HashMap`, `Vec`, closures, `Result` and `?` in one program.
> - How to read command-line arguments, files and standard input.
> - How to test the logic separately from the input and output.

## What we are building

**Terminal**

``` bash
wordfreq story.txt 3
```

**Output**

``` text
   8  the
   4  fox
   3  was
```

The first argument is a file, and the second is how many words to show. If you give no file, the
program reads from standard input, so it also works in a pipeline. If you give no count, it shows
five.

Before you write any code, split the job into pieces. This is the most important habit in
programming:

1.  **Count the words** in a text. That needs no files, so it is easy to test.
2.  **Pick the top few** from the counts.
3.  **Get the text** from a file or from standard input.
4.  **Print** the result, and report errors.

The first two pieces are pure logic: text in, data out. The others touch the outside world. We keep
them separate, so the logic can be tested without any files.

## Step 1: count the words

Start a project:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Open `src/main.rs`. We need a function that takes text and returns a map from each word to its
count. What should count as a word? Keep it simple: split on whitespace, remove punctuation at both
ends, and ignore case. So `The`, `the,` and `THE!` are all `the`.

> **Predict first.**
>
> Before you read the code, think: which collection from [Chapter 8](08-collections.md) is right for
> “count how many times each thing appears”? Which method on it did we use for the same job?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Output**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Read the loop body as a story:

- `raw` is a piece of text like `"HAT."`. It is a `&str` borrowed from `text`, so nothing is copied
  yet.
- `trim_matches(...)` removes characters from both ends. The closure
  `|c: char| !c.is_alphanumeric()` is true for any character that is not a letter or a digit, such
  as punctuation ([Chapter 11](11-closures-and-iterators.md)).
- `.to_lowercase()` creates a new, owned `String`. We need to own it, because the map will store it.
- `if word.is_empty() { continue; }` skips a “word” that was only punctuation, such as `...`.
- `*counts.entry(word).or_insert(0) += 1;` is the counting line from [Chapter 8](08-collections.md).
  Here `word` is **moved** into the map. After this line it is not ours any more ([Chapter
  4](04-ownership.md)).

Notice the function takes `&str`, not `String`. It only reads the text, so it borrows ([Chapter
5](05-borrowing.md)). Callers can pass a literal, a `String` borrowed with `&`, or part of one.

## Step 2: pick the top few

A `HashMap` has no order, so we turn it into a `Vec` of pairs and sort that. We want the biggest
count first, and for equal counts, the words in A to Z order, so that the output is always the same.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Output**

``` text
   3  b
   2  a
```

The new function is `top_n`. Let us look at its parts.

- `counts: HashMap<...>` takes the map **by value**. This function is the last user of the map, so
  it takes ownership, and `into_iter()` moves the pairs out without copying them.
- `.sort_by(|a, b| ...)` sorts with a closure. `b.1.cmp(&a.1)` compares the counts with `b` first,
  which reverses the order, so the largest count comes first. `.then(...)` is used only when the
  counts are equal, and then it compares the words, `a` before `b`.
- `truncate(n)` cuts the list down to at most `n` items. If there are fewer, it does nothing.

The pairs are tuples `(String, usize)`. The `.0` is the word and `.1` is the count ([Chapter
2](02-values-and-variables.md)).

## Step 3: test the logic

Both functions are pure, which makes tests easy. We add a test module at the bottom ([Chapter
12](12-modules-crates-tests.md)). Each test calls a function with a small input and checks the
answer.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Output**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

All green. The middle test is the interesting one: it checks a case that is easy to forget, an input
made only of punctuation. When you find a bug later, add a test like this first.

## Step 4: files, arguments and errors

Now the outside world. We need to read the command-line arguments, get the text from a file or from
standard input, and report problems politely. Each of these can fail, so we return a `Result` from
`main` and use `?` ([Chapter 9](09-errors.md)).

Replace `main` with this one:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Read it slowly. It uses many things you know.

- `env::args()` gives an iterator over the command-line words. The first is the program’s own name,
  so `.skip(1)` drops it. `args.next()` takes the next one as an `Option<String>`: `Some` if the
  user typed it, `None` if not.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` reads the optional count. If the
  user typed something that is not a number, `?` returns the error from `main`. If they typed
  nothing, the default is 5.
- `match path { ... }` picks where the text comes from. `fs::read_to_string(path)?` reads a whole
  file into a `String`, and `?` handles a missing file. For no file,
  `io::read_to_string(io::stdin())?` reads everything that is piped in.
- The `for` loop prints each pair. `{count:>4}` right-aligns the count in four columns.
- `Ok(())` says: everything worked, and there is nothing to return.

Add the `use` lines at the top, and here is the whole program:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

The `///` comments are *doc comments*: they describe the item below them, and tools can turn them
into documentation.

## Step 5: try it

Make a small text file called `story.txt` in the project folder:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Now run it with a count, without one, and through a pipe:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Output**

``` text
   8  the
   4  fox
   3  was
```

(The `--` tells `cargo` that what follows belongs to *your* program and not to `cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Output**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Output**

``` text
   2  be
   2  to
   1  not
   1  or
```

Ties sort A to Z, so `be` is before `to`, and `not` is before `or`. That is the behavior we tested.

Now see what an error looks like, for a bad count and for a missing file:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Output**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Both fail cleanly, with a message and a non-zero exit code, and nothing panics. The messages are not
very friendly, which is a good first improvement to make yourself (see *Make it* below).

## Finishing touches

Two tools make your code look like everyone else’s. Run them before you share a project:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` formats your code the standard way. `cargo clippy` is a linter: it reads your code and
suggests improvements, often with an explanation. The program in this chapter passes both without a
message.

When you want a faster program to share with others, build it in release mode:

**Terminal**

``` bash
cargo build --release
```

The result is in `target/release/wordfreq`. You can copy that one file to another computer of the
same kind (same operating system and CPU), with no Rust installed.

## Look back at what you used

This small program used a large part of the book:

| Idea                               | Where it appeared                                | Chapter |
|------------------------------------|--------------------------------------------------|---------|
| Functions, `if`, `for`, `continue` | `count_words`                                    | 3       |
| Borrowing with `&str`              | the `text` parameter                             | 5       |
| Ownership and moves                | `word` moved into the map, `counts` into `top_n` | 4       |
| Tuples                             | `(String, usize)`                                | 2       |
| `HashMap`, `Vec`, `String`         | the data                                         | 8       |
| `Option` and `match`               | the arguments                                    | 7       |
| `Result`, `?`, `Box<dyn Error>`    | `main`                                           | 9       |
| Closures, sorting                  | `trim_matches`, `sort_by`                        | 11      |
| `mod tests`, `assert_eq!`          | the tests                                        | 12      |

## Make it

> **Make it.**
>
> Pick one or more, and do them one at a time, running the tests after each.
>
> 1.  **A friendlier error.** If the file cannot be opened, print `could not read 'missing.txt'`
>     instead of the raw error. (Hint: use `match` on `fs::read_to_string(&path)`, and
>     `std::process::exit(1)` after printing to standard error with `eprintln!`.)
> 2.  **A minimum length.** Add a third argument, the minimum word length, and ignore shorter words.
>     Write a test first.
> 3.  **Show a percentage.** For each word, also print what percent of all words it is. You need the
>     total.
> 4.  **Longest words.** Add a function `longest_words(counts, n)` and a test for it.
> 5.  **A struct.** Replace the tuples with `struct WordCount { word: String, count: usize }`, with
>     `#[derive(Debug, PartialEq)]`. Update the tests.

## Check yourself

> **Check yourself.**
>
> 1.  Why is `count_words` a good function to test, compared with `main`?
> 2.  Why does `count_words` take `&str` and not `String`?
> 3.  What does `.then(...)` do in the `sort_by` closure?
> 4.  What does `Ok(())` mean at the end of `main`?
> 5.  What would happen if the user passes a file that does not exist? Which line decides it?
> 6.  *From [Chapter 5](05-borrowing.md):* What does it mean for a function to borrow a value?
> 7.  *From [Chapter 4](04-ownership.md):* After `*counts.entry(word).or_insert(0) += 1;`, can you
>     still use `word`? Why or why not?
>
> [Answers are at the back of the book.](answers.md#answers-13-project-wordfreq)

> **Recap.**
>
> - Split a program into pure logic (easy to test) and input/output (kept thin).
> - Plan in small steps, and run the code after each one.
> - `main` can return `Result<(), Box<dyn Error>>` so that `?` works for files and numbers.
> - Tests protect the logic. `cargo fmt` and `cargo clippy` keep the code tidy.
> - You now know the core of Rust. The appendices give you a field guide, a cheat sheet, a glossary
>   and next steps.
