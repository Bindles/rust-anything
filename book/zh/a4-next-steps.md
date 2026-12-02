<!-- i18n: source=8bdb175a status=draft -->

# 接下来去哪里

<div class="lede">

你已经掌握了Rust的核心。这一页列出我们有意略过的内容，按大多数人遇到它们的先后顺序排列，并说明每一部分去哪里学。

</div>

## 这本书略过了什么

| 主题                                | 它是什么                                                               | 什么时候会用到                                   |
|-------------------------------------|------------------------------------------------------------------------|--------------------------------------------------|
| **生命周期的深入内容（Lifetimes）** | 持有引用的结构体，以及不止一个`'a`。                                   | 结构体需要借用而不是拥有的时候。                 |
| **智能指针（Smart pointers）**      | `Box<T>`、`Rc<T>`、`RefCell<T>`：拥有值和共享值的更多方式。            | 用于树、图和共享状态。                           |
| **特征对象（Trait objects）**       | `Box<dyn Trait>`：在运行时选择类型。                                   | 一个列表里放着不同的类型，但它们共享同一个特征。 |
| **线程（Threads）**                 | `std::thread`、通道、`Arc`、`Mutex`。                                  | 在一台机器上同时做好几件事。                     |
| **异步（Async）**                   | `async` / `await`和Tokio这样的运行时。                                 | 网络服务器和大量处于等待中的任务。               |
| **自己写的宏（Macros）**            | `macro_rules!`和过程宏。                                               | 消除函数无法消除的重复代码。                     |
| **`unsafe`**                        | 由*你*来保证编译器无法检查的事情的代码。                               | 与C库打交道，以及少见的底层工作。                |
| **错误处理库（Error libraries）**   | `thiserror`、`anyhow`。                                                | 有许多种错误的较大程序。                         |
| **好用的crate**                     | `serde`（读写数据）、`clap`（命令行选项）、`reqwest`（HTTP）、`rand`。 | 大多数真实的项目。                               |

这些内容，要*开始*学，都不需要比你现在已经知道的更多。它们是常见的后续主题，你可以按自己的项目需要，用任何顺序去学。

## 把现有的应用迁移到Rust

如果你已经有一个用TypeScript、JavaScript、Python、C、Go、Ruby或Java写的应用，想把它迁移到Rust，这正是[Rust
Anything](https://rustanything.ai)的用处。它会规划先移植哪些部分，记录原来的程序做了什么，并在你切换过去之前，检查每个Rust部分给出的答案是否相同。这本书教语言本身。Rust
Anything帮你把它用到真实的代码库上。我们在*请先读这一篇*里提到的那篇文章，讲的是同一个想法，只是规模大得多：让旧的和新的并排存在，并证明它们一致。

## 书籍和课程

- **[The Rust Programming
  Language（Rust程序设计语言）](https://doc.rust-lang.org/book/)**，官方的书，常被称作「the
  book」。我们写这本书时读过官方的文本，它对生命周期、智能指针和线程有深入的讲解。
- **[The Rust Book, Brown University
  edition（布朗大学版Rust书）](https://rust-book.cs.brown.edu/)**。同一本书，加上了互动测验和更多关于所有权的图示。它背后的研究在[附录E](a5-about.md)里有介绍。（写这本书时我们没能打开这个网站，所以链接它时并没有读过它的内容。）
- **[Rust by
  Example（Rust示例）](https://doc.rust-lang.org/rust-by-example/)**。每个特性都有简短、可运行的例子。
- **[Rustlings](https://github.com/rust-lang/rustlings)**。一些有错误的小程序，由你来修好，这对练习阅读编译器错误非常好。
- **[The standard library
  documentation（标准库文档）](https://doc.rust-lang.org/std/)**。尽早学会读它。每个类型和方法都在里面，还带着示例。
- **[docs.rs](https://docs.rs)**。crates.io上每个crate的文档。
- **[The Cargo
  Book（Cargo手册）](https://doc.rust-lang.org/cargo/)**。关于`Cargo.toml`和各个命令的一切。
- **[The Rust
  Playground（Rust在线演练场）](https://play.rust-lang.org)**。在浏览器里运行一小段代码，什么也不用安装。

## 项目点子

每周做一个小东西。做项目是最好的老师，下面每一个都只用到你已经学过的知识：

1.  **一个待办事项列表**，把任务保存到文件里。（结构体、`Vec`、文件、`Result`。）
2.  **一个单位换算器**，支持多种单位。（枚举、`match`、函数。）
3.  **一个猜数字游戏**，由程序选一个数。（用于随机数的crate、循环、输入。）
4.  **一个日志汇总器**，按类型统计错误行。（`HashMap`、迭代器、文件。）
5.  **一个迷你银行**，有账户和转账。（结构体、`Result`、测试。）

## 持续学习的办法

- **读别人写的Rust。**在[docs.rs](https://docs.rs)上挑一个小的crate，点开*source*，读一读。
- **总是运行`cargo clippy`。**它的建议会教你惯用的写法。
- **一个月后重读[第4](04-ownership.md)章和第[5](05-borrowing.md)章。**你会惊讶它们竟然清楚了这么多。
- **先写测试**，再去修你发现的bug。
- **用一个小例子来求助。**把你的问题削减到只剩下编译器错误（[附录A](a1-reading-errors.md)），然后连同完整的消息一起发出去。

你不需要什么都懂，也能写出有用的Rust。你需要的是能读懂错误，而现在你已经可以了。
