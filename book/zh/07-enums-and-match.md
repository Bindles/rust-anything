<!-- i18n: source=5a18260a status=draft -->

# 枚举、Option和match

<div class="lede">

结构体说的是「一个值既有*这个，又有这个，还有这个*」。枚举说的是「一个值要么是*这个，要么是那个，要么是另一个*」。枚举加上`match`，就是Rust表达那些在其他语言里要靠`null`、标志位和注释来表达的意思的方式。

</div>

> **你将学到什么.**
>
> - 如何定义枚举，包括里面带数据和不带数据两种。
> - `match`如何选出要执行的动作，以及它为什么必须覆盖每一种情况。
> - `Option`是什么，Rust如何避开`null`。
> - `if let`如何处理单独的一种情况。

## 在几种类别之间做选择

有些值分成几种不同的类别。红绿灯是红灯、黄灯或绿灯。硬币是一分、五分、十分或二十五分。**枚举（enum）**（*enumeration*的缩写）把这些类别列出来，每一种类别叫作**变体（variant）**。

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**输出**

``` text
stop
slow down
go
```

写变体时要带上枚举名和`::`，例如`Light::Red`。`Light`类型的值恰好是这三种之一：不会同时是两种，也不会是别的东西。

## match

`match`把一个值与一列**模式（pattern）**从上到下逐个比较，第一个符合的模式就执行它对应的代码（图
11）。每一行叫作一个*分支*：由一个模式、`=>`和一个表达式组成。`match`本身也是表达式，所以它会产生一个值。

<figure>
<img src="figures/match.svg"
alt="图 11. match如何做选择。它从上到下把值与每个模式比较，第一个符合的获胜。如果漏掉了某种情况，代码就无法构建。" />
<figcaption aria-hidden="true"><strong>图 11.</strong>
match如何做选择。它从上到下把值与每个模式比较，第一个符合的获胜。如果漏掉了某种情况，代码就无法构建。</figcaption>
</figure>

### match必须覆盖每一种情况

> **先预测.**
>
> 这个`match`没有`Dime`的分支。你觉得编译器会怎么做？

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**编译器说了什么**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

程序被拒绝了。`match`必须是**穷尽的（exhaustive）**：每一个可能的值都要有一个分支。这其实是份礼物。以后你给枚举加一个新变体时，编译器会把程序里所有因此出现漏洞的`match`都指给你看（除非它以`_`分支结尾，那样会把问题藏起来）。你不可能漏掉一个。

想表达「其他任何情况」，就用模式`_`：

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**输出**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

这里有好几个新模式：`1 | 2 | 3`表示「1或2或3」，`4..=10`是一个范围，`x if x % 2 == 0`把值绑定到`x`上，并加了一个条件（叫作*守卫*）。`_`匹配任何值。

## 携带数据的变体

真正的威力在于，变体可以持有值，而且每个变体持有的东西可以各不相同。

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**输出**

``` text
saying: hello
moving by 3,-1
bye
```

在分支`Command::Say(text)`里，模式把数据*解包*，并给它起了个名字。只有当这个值确实是`Say`时，你才能拿到那段文字。在许多语言里，你会用一个类的继承体系，或者一个带「种类」字段的结构体，再加上一些只对某几种类别有意义的字段。而在这里，编译器保证你绝不会读到错的那一个。

枚举同样可以有方法，写在`impl`块里，和结构体一样。

## Option：告别null

许多语言都有一个特殊的值，叫`null`、`None`或`nil`，任何变量都可能悄悄地持有它。误用它是出了名的崩溃来源。Rust没有`null`。标准库用一个枚举来表达「可能有一个值，也可能没有」这个意思：

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T`代表任意类型。`Option<i32>`要么是`Some(5)`，一个装着数字的盒子，要么是`None`，一个空盒子（图
12）。你不需要在前面写`Option::`：`Some`和`None`在任何地方都能直接用。

<figure>
<img src="figures/option.svg"
alt="图 12. Option是一个可能为空的盒子。在你往里看之前，Rust要求你把两种情况都处理好。" />
<figcaption aria-hidden="true"><strong>图 12.</strong>
Option是一个可能为空的盒子。在你往里看之前，Rust要求你把两种情况都处理好。</figcaption>
</figure>

可能找不到答案的函数会返回一个`Option`：

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**输出**

``` text
found 4
no even number
```

调用者**必须**处理`None`，因为`match`是穷尽的。而且你不能把`Option<i32>`当成`i32`来用：

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**编译器说了什么**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

整个窍门就在这里。「可能缺失」这种情况是类型的一部分，所以在值能用之前，你必须先处理它。在Rust里，`String`永远不可能是null。如果某样东西可能不存在，它的类型就会写成`Option<String>`，编译器会盯着你照做。

> **来自其他语言？.**
>
> - **JavaScript、Python、Java、C#：**在这些语言里，任何对象变量都可能是`null`或`None`，直到崩溃时你才会发现。在Rust里，只有`Option`可以为空，而且编译器会检查每一处使用。
> - **C和C++：**可以把`Option<&T>`想成一个要么有效、要么为空的指针，只不过编译器会强制你做空值检查。

## Option的几种简便写法

每个`Option`都写一个完整的`match`，会很冗长。三种简便写法能覆盖大多数情况。

**`if let`**只为一个模式运行代码，其余情况一概忽略：

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**输出**

``` text
hello, Ada
```

**`unwrap_or`**在盒子为空时给出一个默认值：

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**输出**

``` text
best = 90
best = 0
```

**`unwrap`和`expect`**把值取出来，如果盒子是空的，就会**让程序崩溃**。做快速实验时，或者你确信值一定在的时候，用它们没问题。但不要把它们用在来自外部世界的值上。[第9](09-errors.md)章会告诉你该用什么来代替。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序对`Red`打印`stop`，对其他任何情况打印`go`。请把这些行排好顺序。
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## 试一试

> **试一试.**
>
> 1.  给第一个例子加上变体`Light::Flashing`，然后读一读错误信息。它指向哪一行？
> 2.  在`Command`的例子里加一个变体`Shout(String)`，看看编译器强制你更新多少个地方。
> 3.  用`if let Some(n) = first_even(&[2, 4])`来打印`n`。
> 4.  对`first_even(&[1, 3])`试试`.unwrap()`，读一读panic的信息。

## 动手做

> **动手做.**
>
> 写一个枚举`Shape`，变体有`Circle(f64)`（半径）、`Rect { w: f64, h: f64 }`和`Square(f64)`。再加一个用`match`实现的方法`area(&self) -> f64`。圆的面积请用`std::f64::consts::PI * r * r`。
>
> 然后写一个`fn largest_area(shapes: &[Shape]) -> Option<f64>`，返回最大的面积；如果列表为空，就返回`None`。

## 自我检查

> **自我检查.**
>
> 1.  `match`是*穷尽的*，这是什么意思？它为什么有用？
> 2.  `Some(5)`和`None`有什么区别？
> 3.  为什么不能把`Option<i32>`和`i32`相加？
> 4.  什么时候你会选`if let`而不是`match`？
> 5.  模式里的`_`是什么意思？
> 6.  *来自[第6](06-structs-and-methods.md)章：*`&self`和`&mut self`有什么区别？
> 7.  *来自[第5](05-borrowing.md)章：*对同一个值，同一时刻最多可以有多少个`&mut`引用？
>
> [答案在本书末尾。](answers.md#answers-07-enums-and-match)

> **小结.**
>
> - 枚举是一个值，它是若干变体中的一种，而变体可以携带数据。
> - `match`把一个值与若干模式比较，而且必须覆盖每一种情况。
> - `Option<T>`要么是`Some(value)`，要么是`None`。Rust里没有`null`。
> - `if let`处理一种情况。`unwrap_or`给出默认值。`unwrap`遇到`None`就会崩溃。
