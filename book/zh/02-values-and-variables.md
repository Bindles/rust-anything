<!-- i18n: source=45a1d5c2 status=draft -->

# 值与变量

<div class="lede">

程序在很大程度上就是各种值在流动：数字、文本、是或否的回答。这一章讲Rust如何存放它们，为什么变量除非你说了才能改变，以及基本类型有哪些。

</div>

> **你将学到什么.**
>
> - `let`如何创建变量，以及它为什么默认是固定的。
> - `mut`、遮蔽和`const`各有什么用。
> - 基本类型：整数、浮点数、`bool`、`char`、元组和数组。
> - 如何用`{}`和`{:?}`打印值。

## 变量默认是固定的

你用`let`创建一个变量（variable）。一旦它有了值，它就保持那个值。

> **先预测.**
>
> 这个程序能编译吗？如果不能，你认为编译器（compiler）会抱怨什么？

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

它编译不过。下面是编译器说的话，缩短到只剩重要的几行：

**编译器说了什么**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*不可变*（immutable）的意思是「不能改变」。在Rust里，除非你加上关键字`mut`，否则变量就是不可变的。编译器甚至把修复办法也给你看了：`let mut x = 5;`。

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**输出**

``` text
x is 5
x is 6
```

为什么一门语言要你主动申请才能改变呢？因为大多数变量根本不需要改变，而你读代码的时候，一个固定的变量就意味着少一件需要追踪的事。代码里的`mut`在告诉你：*留意这一个。*

## 打印值

你已经在`println!`里见过`{x}`。花括号里的变量名会被这个变量的值替换。你也可以让花括号空着，把值列在文本的后面。

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**输出**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}`的意思是「小数点后保留两位」。`{:>6}`在六个字符宽的区域里右对齐，`{:<6}`左对齐，`{:^6}`居中。你不需要把这些背下来，要用的时候再去查。

对于没有普通文本形式的值，比如元组和列表，要用`{:?}`。这个`?`表示「调试格式」：一种给程序员看的形式。

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**输出**

``` text
(3, 4) and [2, 3, 5, 7]
```

## 遮蔽：同名的新变量

你可以用`let`创建一个新变量，用的名字可以是已经存在的。新的变量会*遮蔽*（shadow）旧的：从这一行起，这个名字指的就是新变量。

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**输出**

``` text
3
```

第一个`spaces`是文本，第二个`spaces`是数字。遮蔽让你在保留一个好名字的同时改变类型。`mut`做不到这一点，因为`mut`变量一辈子都保持它的类型。

> **当心.**
>
> `let x = 6;`和`x = 6;`不一样。前者创建一个**新**变量。后者**改变**一个旧变量，而且只有配合`mut`才行。

## 常量

`const`是在整个程序里固定不变的值。按惯例，它的名字用大写字母，而且必须写明类型。

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**输出**

``` text
3600
```

对有含义的数字使用常量，这样就没有人需要琢磨`3600`是从哪里来的。

## 类型

每个值都有一个*类型*（type）：它说明这个值是哪一种东西。Rust通常会替你推断出类型（*类型推断*，type
inference），你也可以用冒号把它写出来：`let x: i32 = 5;`。

**整数**（integer）是不带小数部分的数。名字说明了大小：`i8`、`i16`、`i32`、`i64`、`i128`是有符号的（可以是负数）。`u8`、`u16`、`u32`、`u64`、`u128`是无符号的（从零开始往上）。如果没有别的东西决定类型，整数就是`i32`。

**浮点数**（float）是带小数点的数：`f32`和`f64`。默认是`f64`。

**`bool`**是`true`或`false`。

**`char`**是一个字符，写在单引号里：`'a'`、`'7'`、`'é'`、`'🦀'`。一个`char`占四个字节，所以它可以存放任何Unicode字符。

这些大小是真实的，我们量过了（图
5）。`char`是四个字节，`bool`是一个字节。请注意`String`和`&str`：它们占的空间比大多数单个数字都多，因为它们还要记住字符在哪里、有多少个（`String`还要记住它的容量）。我们会在[第4](04-ownership.md)章讲这个。

<figure>
<img src="figures/type-sizes.svg"
alt="图 5. 常见类型的大小，单位是字节，用std::mem::size_of测得。橙色的文本类型比大多数数字都大，因为它们带着一个指针和一个长度。" />
<figcaption aria-hidden="true"><strong>图 5.</strong>
常见类型的大小，单位是字节，用std::mem::size_of测得。橙色的文本类型比大多数数字都大，因为它们带着一个指针和一个长度。</figcaption>
</figure>

### 类型不会混用

Rust从不悄悄地把一种数字类型变成另一种。把一个`i32`和一个`i64`相加是错误。

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**编译器说了什么**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

（编译器还会打印第二条类似的、关于`i32 + i64`的信息。读第一条就行。）要转换，你得用`as`明说：

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**输出**

``` text
15
44
3
```

看最后两行。`as`可能会丢失信息。`300`放不进`u8`，所以结果会回绕成`44`。`3.99`变成了`3`：小数部分被砍掉了。转换要有意为之，并且要清楚自己放弃了什么。

> **来自其他语言？.**
>
> - **JavaScript：**那里只有一种`number`类型。Rust有很多种，由你来选。JavaScript的`x | 0`把一个数挤进32位，但这个值仍然是普通的`number`，而且每次计算之后你都得重复这个小把戏。Rust的`i32`永远是32位。
> - **Python：**那里的整数永远不会溢出。在Rust里，`i32`有固定的范围。在调试构建里，越过这个范围会让程序panic而停止。在`--release`构建里，它会悄悄地回绕，所以在要紧的时候，请自己检查范围。
> - **C和C++：**Rust在数字类型之间没有自动转换。它也不会让你在变量有值之前读取它。

## 元组和数组

**元组**（tuple）把几个类型可以不同的值组合在一起。它的大小是固定的。你用一个点和一个位置来访问其中一部分，位置从零开始数。

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**输出**

``` text
Ada is 36
Ada / 36
```

`let (name, age, _) = person;`这一行把元组*解包*成三部分。`_`的意思是「这一个我不需要」。

**数组**（array）存放好几个**相同**类型的值，大小同样是固定的。你用方括号访问其中一项，同样从零开始。

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**输出**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]`的意思是「五个0」。数组不能变长。当你需要一个能增长的列表时，要用`Vec`，在[第8](08-collections.md)章里会讲。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这些行组成一个打印`area = 12`的程序。请把它们排成正确的顺序。
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## 试一试

> **试一试.**
>
> 1.  把第一个示例里的`x`改成`mut`，然后把`x`改三次。
> 2.  遮蔽`x`，让第一个是数字，第二个是文本`"five"`。把两个都打印出来。
> 3.  试试`let n: u8 = 256;`，并读一读错误。
> 4.  把`{:.2}`改成`{:.0}`和`{:.5}`。`3.14159`会怎样？

## 动手做

> **动手做.**
>
> 写一个程序，把摄氏温度转换成华氏温度。用`f = c * 9.0 / 5.0 + 32.0`。打印`100 C = 212 F`，两个数字都用变量。
>
> 提示：用`f64`，数字要写成带小数点的形式（写`9.0`，不要写`9`），因为Rust不会混用整数和浮点数。

## 自我检查

> **自我检查.**
>
> 1.  哪个关键字让你能改变一个变量？
> 2.  `mut`和遮蔽有什么区别？什么时候用遮蔽？
> 3.  `let x = 2.5;`的类型是什么？`let y = 7;`的类型是什么？
> 4.  `let total: i32 = 5 + 2.5;`能编译吗？为什么能或为什么不能？
> 5.  *来自[第1](01-hello-cargo.md)章：*哪个命令可以在不生成程序的情况下检查你的代码？
> 6.  `{:?}`在`println!`里有什么作用？
>
> [答案在本书末尾。](answers.md#answers-02-values-and-variables)

> **小结.**
>
> - `let`创建变量。除非你加上`mut`，否则它是固定的。
> - 遮蔽用旧名字创建新变量，而且可以改变类型。
> - 整数（`i32`、`u8`……）、浮点数（`f64`）、`bool`、`char`、元组和数组是基本类型。
> - Rust从不自己混用数字类型。要用`as`，并且清楚自己会丢失什么。
> - `{}`打印普通文本。`{:?}`打印调试形式。
