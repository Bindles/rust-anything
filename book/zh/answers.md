# 答案

<a id="answers-01-hello-cargo"></a>

## 第 1 章: 你好，Cargo

1.  `rustc`是处理单个文件的编译器。`cargo`是构建工具：它创建项目，替你运行`rustc`，下载库，并运行测试。
2.  `cargo check`。
3.  它是一个宏，而不是普通的函数。
4.  `src/main.rs`的第7行，第5列。
5.  Rust在程序运行之前就检查它，这样一个错误现在只花你几秒钟，而不是以后变成一次崩溃。如果有错误，就没有可以运行的程序。

<a id="answers-02-values-and-variables"></a>

## 第 2 章: 值与变量

1.  `mut`，就像`let mut x = 1;`那样。
2.  `mut`让同一个变量改变它的值，类型保持不变。遮蔽创建一个同名的新变量，所以类型可以变。要把一个值变成另一种形式时，比如把文本变成数字，就用遮蔽。
3.  `x`是`f64`。`y`是`i32`。
4.  不能。`5`是整数，`2.5`是浮点数，而Rust不会混用它们。写成`let total: f64 = 5.0 + 2.5;`，这样数字和声明的类型就全都是浮点数了。
5.  `cargo check`。
6.  它以调试格式打印一个值，这对元组、数组和许多其他类型都适用。

**把这些行排好顺序。**`width`和`height`要放在`area`之前，因为`area`要用到它们。其余的都放在`fn main() {`和`}`之间。

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**输出**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## 第 3 章: 函数与控制流

1.  编译器会说`mismatched types`：它预期`i32`，却找到了`()`。把分号删掉，让`a * b`成为返回的表达式。
2.  `3`。最后一行没有分号，所以它就是这个代码块的值。
3.  不包含。范围`1..5`在5之前停止。用`1..=5`才包含它。
4.  `if`的条件必须是`bool`。Rust不把数字当作真或假，所以像`if x = 5`这样的错误就无法蒙混过关。
5.  它遮蔽了`x`：第二个`let`创建了一个新变量，旧的被藏了起来。它行得通，是因为遮蔽创建的是新变量，而新变量可以有不同的类型。
6.  写成`let mut x = ...;`。

**把这些行排好顺序。**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**输出**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## 第 4 章: 所有权

1.  每个值都有一个所有者。同一时刻只有一个所有者。所有者离开作用域时，值就被丢弃。
2.  如果它的类型是`Copy`，比如整数、浮点数、`bool`或`char`，你仍然可以使用`a`。如果它拥有堆数据，比如`String`，就不能用了，因为它已经被移动到了`b`。
3.  `.clone()`会做出一份完整、独立的副本，包括堆数据。移动只是改变所有者，不复制任何堆数据。
4.  当它的所有者离开作用域时，也就是所有者所在代码块的右花括号处。如果它被移动过，则由新所有者的作用域决定。
5.  `String`移进了函数。`name`在`main`里不能再使用，文本在`takes`结束时被丢弃，除非它被返回。
6.  `()`，意思是「什么都没有」。分号把最后一行变成了语句。

**把这些行排好顺序**。`a`必须先存在才能被克隆，而`b`必须先存在（并且是`mut`）才能`push`。

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**输出**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## 第 5 章: 引用与借用

1.  `&`是只读的借用，可以有很多个。`&mut`让你可以修改值，同一时刻只能有一个，并且同时不能有任何`&`存活。
2.  在任何时刻，你可以有多个读者（`&`）或者一个写者（`&mut`），但绝不会两者同时存在。
3.  `first`是读者，`push`是写者，而`first`在写者开始之后还被使用。`push`可能会移动数据，那样`first`就会指向已经释放的内存。
4.  `&str`，一个指向程序内部文本的引用。
5.  `&str`参数既接受字符串字面量，也接受字符串的切片，还接受整个`String`（用`&`借用）。`&String`参数只接受`String`。
6.  `String`从`a`被移动到了`b`。现在`b`是所有者，`a`不再有效。
7.  `()`，因为分号让它成了语句。当函数承诺返回别的类型时，这就是一个类型错误。

**把这些行排好顺序**。函数在最前面。在`main`里，`text`必须先用`mut`声明，然后才能用`&mut`借出。

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**输出**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## 第 6 章: 结构体与方法

1.  方法的第一个参数是`self`（某种形式），用点号调用，比如`r.area()`。关联函数没有`self`，用`::`调用，比如`Rectangle::new(3, 4)`。
2.  `&self`借用来读取，`&mut self`借用来修改，`self`拿走所有权，所以调用者之后不能再使用这个值。
3.  `#[derive(Debug)]`。
4.  不能。整个变量要么是`mut`，要么不是。
5.  `grow`需要一个可变引用，而这需要`let mut big`。普通的`let`会让变量只读。
6.  它移进了函数，你的变量不能再使用，除非这个结构体是`Copy`，或者函数把它还回来。

**把这些行排好顺序**。先是结构体，然后是它的`impl`，最后是`main`。

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**输出**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## 第 7 章: 枚举、Option和match

1.  每一个可能的值都必须有一个分支，否则代码无法构建。它的用处在于：以后你加了一个变体，编译器会指出每一个需要更新的`match`。
2.  `Some(5)`是装着数字5的盒子，`None`是空盒子。两者的类型都是`Option<i32>`。
3.  它们是不同的类型。`Option`可能是空的，Rust要求你先决定好这种情况怎么办，才能用里面的数字。
4.  当你只关心一个模式，想忽略其余情况时。
5.  「其他任何情况」。它匹配每一个值，并且不把值绑定到任何名字上。
6.  `&self`借用这个值是为了读取它。`&mut self`借用它是为了修改它。
7.  一个，而且同时不能有任何`&`引用存在。

**把这些行排好顺序。**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**输出**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## 第 8 章: 集合：Vec、String和HashMap

1.  `v.get(i)`返回一个`Option`：`Some(&item)`或`None`。`v[i]`直接返回那一项，如果`i`超出范围就会panic。
2.  按值对`Vec`做`for`循环会拿走它（一次移动）。写成`for x in &v`，就是改为借用它。
3.  文本是UTF-8，一个字符可能用到好几个字节，所以单个下标并不代表一个字符。改用`.chars()`，或者在你确定时用字节范围。
4.  它给`word`的计数加一，如果这个单词是新的，就从零开始。
5.  `HashMap`没有固定的顺序，所以每次运行的输出可能不同。
6.  `Some(value)`和`None`。
7.  `push`可能把各项移到更大的一块内存里，那么这个引用就可能指向已释放的内存。Rust在编译时强制执行这条「读者与写者」的规则。

**把这些行排好顺序。**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**输出**

``` text
2
```

<a id="answers-09-errors"></a>

## 第 9 章: 处理错误

1.  panic用于bug，并且会结束程序：例如下标越过了`Vec`的末尾。`Result`用于意料之中、应由调用者处理的失败：例如解析一段不是数字的文本。
2.  成功用`Ok(T)`，失败用`Err(E)`。
3.  遇到`Err`，它立刻从当前函数返回这个错误。遇到`Ok`，它把里面的值交给你，函数继续往下走。
4.  `?`需要有个地方可以把错误返回过去。`main`默认返回`()`，装不下错误。把它改成返回`Result`。
5.  可以用：在测试里、在快速实验里，或者对一个你知道是合法的字面量。不可以用：对用户输入、文件内容或网络数据。
6.  `Option`表示「一个值，或者什么都没有」（`Some` /
    `None`）。`Result`表示「一个值，或者一个说明哪里出了错的错误」（`Ok` / `Err`）。
7.  `None`。`get`方法返回一个`Option`，而下标99处没有任何一项。

**把这些行排好顺序。**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**输出**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## 第 10 章: 特征与泛型，轻轻上手

1.  `T`代表任何类型。`: PartialOrd`把它限制为可以用`<`和`>`比较的类型，这正是函数能够比较其中两个值的原因。
2.  一份有名字的方法清单，类型承诺提供这些方法，这样就可以为「任何有这些方法的类型」编写代码。
3.  `Debug`打印的是给程序员看的形式（`{:?}`），你可以派生它。`Display`打印的是给用户看的形式（`{}`），你必须自己写。
4.  结构体在赋值和传给函数时是被复制，而不是被移动，所以旧变量仍然可用。它的所有字段也必须是`Copy`。
5.  返回的引用借用自哪些输入，这样编译器就能检查结果不会比它们活得更久。它不会改变任何东西活多久。
6.  一个泛型枚举，有两个变体：`Some(T)`和`None`。
7.  移动会改变所有者，并让旧变量不可用。复制是把一个小的、只在栈上的值复制一份，两个变量都仍然可用。

**把这些行排好顺序。**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**输出**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## 第 11 章: 闭包与迭代器

1.  一个带两个参数`a`和`b`的闭包，返回它们的和。
2.  闭包会捕获它被创建的地方的变量，通常是借用它们。函数没有这样的周围环境。
3.  `map`和`filter`这样的方法只是制定一份计划。当某个东西来要结果时，比如`collect`、`sum`或`for`循环，工作才会发生。
4.  `.iter()`借用每个`String`（`&String`），不动这个列表。`.into_iter()`把每个`String`从列表里取出来，并把列表用光。
5.  它需要知道要构建哪种集合。可以用类型标注（`let v: Vec<i32> = ...`）或*turbofish*（`.collect::<Vec<i32>>()`）告诉它。
6.  它立刻把那个错误从当前函数中返回出去。
7.  一个`Option`：如果下标或键存在，就是`Some(&item)`，否则是`None`。

**把这些行排好顺序。**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**输出**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## 第 12 章: 模块、crate与测试

1.  包是Cargo构建的东西：一个带有`Cargo.toml`的文件夹。crate是其中的一个程序或一个库。模块是crate里一组有名字的代码。
2.  私有。在项前面加上`pub`，它就在模块之外可见。
3.  它把一个名字带入作用域，这样你就能用短名字代替完整的路径。
4.  `cargo add <name>`。
5.  它标记只有在运行测试时才会被编译的代码，这样测试用的辅助代码就不会进入你平时的程序。
6.  对泛型类型的一个条件，比如`T: PartialOrd`，它说明这个类型必须能做什么。
7.  它运行迭代器流水线，并把元素收集到一个新的集合里，比如`Vec`。

**把这些行排好顺序。**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**输出**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## 第 13 章: 项目：单词计数器

1.  它接收文本，返回一个值，不涉及文件或输入，所以测试可以用一个小字符串调用它，再比较结果。`main`要读文件、要打印，更难检查。
2.  它只读取文本。`&str`是借用，所以调用者保留所有权，并且可以传入字面量、`String`或切片。
3.  它用来决胜负。如果两项的次数比较结果相等，`then`就改为按单词来比较它们。
4.  一切顺利，没有值要返回。`Ok`是成功的变体，`()`表示「什么也没有」。
5.  `fs::read_to_string(path)?`返回一个`Err`，`?`把这个错误从`main`返回，于是程序打印出它，并以失败的退出码结束。
6.  它可以使用这个值，却不拥有它。所有者继续持有，函数返回时借用就结束了。
7.  不能。`word`已经被移动到映射里了，现在是映射拥有它。`String`不是`Copy`。
