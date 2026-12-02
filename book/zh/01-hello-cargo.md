<!-- i18n: source=d3597609 status=draft -->

# 你好，Cargo

<div class="lede">

这一章里，你会安装Rust，运行你的第一个程序，并认识你以后每天都要用的工具。你还会故意把程序弄坏，这样你看到的第一条错误信息就是友好的。

</div>

> **你将学到什么.**
>
> - 如何安装Rust，并确认它能正常工作。
> - `fn main`和`println!`做了什么。
> - `cargo new`、`cargo run`和`cargo check`如何配合。
> - 如何读编译器错误的前几行。

## 安装Rust

Rust用一个叫`rustup`的小工具安装。它会安装编译器（compiler，`rustc`）和构建工具（`cargo`），并让它们保持最新。

在macOS、Linux，或装有WSL的Windows上，在终端里运行：

**终端**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

在没有WSL的Windows上，从[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install)下载并运行`rustup-init.exe`。它可能会要求你先安装Visual
Studio C++构建工具，照着它的说明做就行。

关闭终端，再打开一个新的。然后检查这两个工具：

**终端**

``` bash
rustc --version
cargo --version
```

**输出**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

如果你看到两行版本信息，就准备好了。如果你看到「command not
found」（找不到命令），说明新终端还没有识别刚才的安装。把它关掉，再打开一个。

你还需要一个文本编辑器。装上*rust-analyzer*扩展的[Visual Studio
Code](https://code.visualstudio.com/)是个不错的免费选择，它会在你输入时给错误画上下划线。对这本书来说，任何编辑器都可以。

## 你的第一个程序

> **先预测.**
>
> 读一读这个程序，先不要运行。你认为它会打印什么？输出有几行？

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

把它保存到一个叫`main.rs`的文件里。然后编译并运行：

**终端**

``` bash
rustc main.rs
./main
```

在Windows上，运行`main.exe`，而不是`./main`。

**输出**

``` text
Hello, Rust!
This is my first program.
```

两行，每个`println!`一行。如果你猜对了，说明你已经能正确地读懂Rust了。下面是每一部分的作用。

**`fn main() { ... }`**定义了一个名为`main`的*函数*（function）。函数是一段有名字的代码块。每个Rust程序都从`main`开始运行。花括号`{ }`标出函数体从哪里开始、到哪里结束。

**`println!("...")`**打印文本，然后换到新的一行。这个`!`很重要，它表示`println!`是一个*宏*（macro），而不是普通的函数。现在，你可以先把宏看成一种允许做特殊事情的函数。这个宏接受带有`{}`空位的文本，你很快就会用到。

**`;`**结束一条语句（statement）。函数里几乎每一行都以分号结尾。

**缩进**是四个空格。Rust并不需要它，但大家都在用，而且`rustfmt`工具会替你完成。

## 其余的交给Cargo

手动运行`rustc`处理一个文件还行。真正的程序有很多文件，还会用到别人写的库（library）。这时你就用`cargo`。它是Rust的构建工具、包管理器和测试运行器，三合一（图
4）。

<figure>
<img src="figures/compile-flow.svg"
alt="图 4. 从源文件到运行的程序。rustc在生成任何东西之前先检查你的代码。检查通过，你就得到一个程序。检查失败，你得到的是错误信息，没有程序。" />
<figcaption aria-hidden="true"><strong>图 4.</strong>
从源文件到运行的程序。rustc在生成任何东西之前先检查你的代码。检查通过，你就得到一个程序。检查失败，你得到的是错误信息，没有程序。</figcaption>
</figure>

新建一个项目：

**终端**

``` bash
cargo new hello
cd hello
```

**输出**

``` text
    Creating binary (application) `hello` package
```

Cargo创建了一个这样的文件夹：

``` text
hello/
├── Cargo.toml     项目的名称、版本和库
└── src/
    └── main.rs    你的代码；它已经会打印「Hello, world!」
```

现在运行它：

**终端**

``` bash
cargo run
```

**输出**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo编译了代码，把程序放进一个叫`target`的文件夹，然后运行了它。`Compiling`后面的路径会是你自己的文件夹。你会一直用到这三个命令：

| 命令                    | 它做什么                                               | 什么时候用               |
|-------------------------|--------------------------------------------------------|--------------------------|
| `cargo run`             | 构建，然后运行。                                       | 想看你的程序跑起来时。   |
| `cargo check`           | 检查代码，但不生成程序。                               | 写代码的时候。它快得多。 |
| `cargo build --release` | 在`target/release`里构建一个构建更慢、运行更快的程序。 | 想分享程序或给它计时时。 |

> **提示.**
>
> 养成习惯，每写几行就运行一次`cargo check`。编译器会立刻给你反馈，这时你对这处改动还记忆犹新。

> **来自其他语言？.**
>
> - **Python和JavaScript：**Rust是*提前*编译的。你先构建，再运行结果。这里没有「读取—求值」循环，但`cargo check`能给你类似的快速答复。
> - **Java和C#：**这里没有虚拟机。你的程序就是原生机器码。
> - **C和C++：**`cargo`一下子取代了`make`、`cmake`和一个包管理器。Rust没有头文件（header file）。

## 你的第一个错误

Rust的编译器很严格。刚开始，这会让人觉得烦。一周之后，你会觉得像是有位细心的朋友在你背后帮你看着。让我们来认识一下它。

> **先预测.**
>
> 这个程序里有一处错误。你认为错误在哪里？你觉得编译器会说什么？

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

运行`cargo run`或`cargo check`。你会得到这样的输出：

**编译器说了什么**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

读错误信息要从上往下读。每条Rust错误都有相同的四个部分：

1.  **一个标题。**`error: expected ';', found 'println'`。它说明哪里出了问题。
2.  **一个位置。**`--> src/main.rs:2:20`表示文件`src/main.rs`，第2行，第20列。
3.  **代码，下面带着标记。**`^`指向确切的位置。这里它就在`println!("one")`的后面，也就是应该有分号的地方。
4.  **一条建议。**`help: add ';' here`。编译器常常会告诉你怎么修。

加上分号就修好了。完事。这里的本领不是避免错误，而是读第一行，找到位置，看看标记在说什么。我们会在每一章里练习这一点。

## 试一试

> **试一试.**
>
> 1.  改掉第一个`println!`里的文字，再运行一次。
> 2.  加上第三行，打印你的名字。
> 3.  故意删掉一个结束的引号`"`，然后运行`cargo check`。读一读这条错误。它像分号那条一样清楚吗？
> 4.  删掉某个`println`后面的`!`。编译器给出了什么建议？

## 动手做

> **动手做.**
>
> 写一个程序，打印一张三行的卡片：
>
> ``` text
> 姓名：<你的名字>
> 正在学习：Rust
> 原因：<一个理由>
> ```
>
> 从`cargo new card`开始。你只需要`println!`。如果它编译不过，读一读错误的第一行，再看看行号。

## 自我检查

> **自我检查.**
>
> 1.  `rustc`和`cargo`有什么区别？
> 2.  哪个命令可以在不生成程序的情况下快速检查你的代码？
> 3.  `println!`里的`!`告诉你什么？
> 4.  一条编译器错误以`--> src/main.rs:7:5`结尾。`7`和`5`是什么意思？
> 5.  为什么Rust拒绝构建带有错误的程序，哪怕错误很小？
>
> [答案在本书末尾。](answers.md#answers-01-hello-cargo)

> **小结.**
>
> - `rustup`安装Rust。`cargo new`新建项目。`cargo run`运行项目。
> - 每个程序都从`fn main`开始。`println!`打印一行。
> - `cargo check`是询问编译器它怎么想的快捷办法。
> - 编译器错误有标题、位置、带标记的代码，常常还有修复办法。从上往下读。
