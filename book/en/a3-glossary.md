# Glossary

<div class="lede">

Short definitions of the words in this book, in alphabetical order. The number tells you where to
read more.

</div>

| Term                    | Meaning                                                                                                                  | Ch.                                                             |
|-------------------------|--------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| **Arm**                 | One line of a `match`: a pattern, `=>`, and an expression.                                                               | [7](07-enums-and-match.md)                                      |
| **Array**               | A fixed-size list of values of one type: `[1, 2, 3]`.                                                                    | [2](02-values-and-variables.md)                                 |
| **Associated function** | A function in an `impl` block with no `self`, called with `::`, like `String::from`.                                     | [6](06-structs-and-methods.md)                                  |
| **Borrow**              | To use a value through a reference without owning it.                                                                    | [5](05-borrowing.md)                                            |
| **Cargo**               | Rust’s build tool, package manager and test runner.                                                                      | [1](01-hello-cargo.md)                                          |
| **Clone**               | To make a full, independent copy of a value, with `.clone()`.                                                            | [4](04-ownership.md)                                            |
| **Closure**             | A small unnamed function, written `\|x\| x + 1`, that can use variables around it.                                         | [11](11-closures-and-iterators.md)                              |
| **Compiler**            | The program (`rustc`) that checks your code and turns it into a program.                                                 | [1](01-hello-cargo.md)                                          |
| **Copy**                | A type that is copied instead of moved, such as an integer.                                                              | [4](04-ownership.md)                                            |
| **Crate**               | A unit of compilation: one program or one library.                                                                       | [12](12-modules-crates-tests.md)                                |
| **Derive**              | `#[derive(...)]`: ask the compiler to write a common trait for you.                                                      | [6](06-structs-and-methods.md), [10](10-traits-and-generics.md) |
| **Drop**                | To free a value when its owner goes out of scope.                                                                        | [4](04-ownership.md)                                            |
| **Enum**                | A type that is one of several variants.                                                                                  | [7](07-enums-and-match.md)                                      |
| **Expression**          | Code that works out a value, like `a + b`.                                                                               | [3](03-functions-and-control-flow.md)                           |
| **Generic**             | Code that works for many types, using a type parameter such as `T`.                                                      | [10](10-traits-and-generics.md)                                 |
| **Heap**                | The memory area for data whose size is not known in advance.                                                             | [4](04-ownership.md)                                            |
| **Immutable**           | Cannot be changed. Variables are immutable unless marked `mut`.                                                          | [2](02-values-and-variables.md)                                 |
| **Iterator**            | Something that gives items one at a time.                                                                                | [11](11-closures-and-iterators.md)                              |
| **Lifetime**            | How long a reference stays valid. A label such as `'a` links the references going into a function to the one coming out. | [10](10-traits-and-generics.md)                                 |
| **Macro**               | Code that writes code. Function-like macros end in `!`, as in `println!`.                                                | [1](01-hello-cargo.md)                                          |
| **Method**              | A function that belongs to a type and is called with a dot.                                                              | [6](06-structs-and-methods.md)                                  |
| **Module**              | A named group of code inside a crate.                                                                                    | [12](12-modules-crates-tests.md)                                |
| **Move**                | Passing ownership from one variable to another. The old variable cannot be used.                                         | [4](04-ownership.md)                                            |
| **Mutable**             | Can be changed. Marked with `mut`.                                                                                       | [2](02-values-and-variables.md)                                 |
| **Option**              | An enum that is `Some(value)` or `None`. Rust’s replacement for `null`.                                                  | [7](07-enums-and-match.md)                                      |
| **Owner**               | The one variable responsible for a value and for dropping it.                                                            | [4](04-ownership.md)                                            |
| **Package**             | What `cargo new` makes: a folder with a `Cargo.toml`.                                                                    | [12](12-modules-crates-tests.md)                                |
| **Panic**               | A crash that stops the program, used for bugs.                                                                           | [8](08-collections.md), [9](09-errors.md)                       |
| **Pattern**             | A shape that a value is compared with, in `match`, `if let` and `let`.                                                   | [7](07-enums-and-match.md)                                      |
| **Reference**           | An address that lets you reach a value without owning it. Written `&x`.                                                  | [5](05-borrowing.md)                                            |
| **Result**              | An enum that is `Ok(value)` or `Err(error)`.                                                                             | [9](09-errors.md)                                               |
| **Scope**               | The part of the code where a variable exists, up to the closing `}`.                                                     | [4](04-ownership.md)                                            |
| **Shadowing**           | Making a new variable with the name of an old one.                                                                       | [2](02-values-and-variables.md)                                 |
| **Slice**               | A reference to part of a list or text: `&s[0..3]`.                                                                       | [5](05-borrowing.md)                                            |
| **Stack**               | The fast memory area for fixed-size data and function calls.                                                             | [4](04-ownership.md)                                            |
| **Statement**           | Code that does something and gives no value, like `let x = 5;`.                                                          | [3](03-functions-and-control-flow.md)                           |
| **String**              | Text you own, that can grow.                                                                                             | [8](08-collections.md)                                          |
| **`&str`**              | A borrowed piece of text. String literals have this type.                                                                | [5](05-borrowing.md)                                            |
| **Struct**              | A type that groups named fields.                                                                                         | [6](06-structs-and-methods.md)                                  |
| **Trait**               | A set of methods that a type promises to have.                                                                           | [10](10-traits-and-generics.md)                                 |
| **Trait bound**         | A condition on a generic type, like `T: PartialOrd`.                                                                     | [10](10-traits-and-generics.md)                                 |
| **Tuple**               | A fixed-size group of values that may have different types.                                                              | [2](02-values-and-variables.md)                                 |
| **Type inference**      | The compiler working out a type for you.                                                                                 | [2](02-values-and-variables.md)                                 |
| **Variant**             | One of the options of an enum.                                                                                           | [7](07-enums-and-match.md)                                      |
| **Vec**                 | A growable list on the heap.                                                                                             | [8](08-collections.md)                                          |
