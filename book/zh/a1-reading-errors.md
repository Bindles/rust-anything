<!-- i18n: source=b9eac050 status=draft -->

# 编译器错误实用指南

<div class="lede">

你每天都会看到编译器错误，它们是Rust最快的老师。这一页告诉你怎样读懂一条错误，并用通俗的话列出初学者最常遇到的那些错误，以及通常的修复办法。

</div>

## 面对任何错误的五个步骤

1.  **读标题行。**它是第一行，以`error[E....]`开头。方括号里的编号，比如`E0382`，就是这个错误的名字。你可以拿它去搜索，也可以运行`rustc --explain E0382`，得到一篇带示例的详细解释。
2.  **找到位置。**以`-->`开头的那一行给出文件、行和列。
3.  **读代码下面的标注。**Rust会画出标记（`^^^`和`---`），并附上简短的说明。它们合起来讲了一个故事：某个东西从哪里开始，在哪里变了，又在哪里被用到。
4.  **找`help:`和`note:`。**修复办法常常已经替你写好了。照抄之前先读一读。它只是一个建议，有时候并不是正确的设计。
5.  **先修第一个错误，再重新运行。**后面的错误常常是第一个引起的。修好它，可能一下子就消掉五个。

每做一个小改动就运行一次`cargo check`。这是向编译器询问它怎么想的最快办法。

## 你最常遇到的错误

| 编号    | 标题行，用通俗的话说                                 | 通常的修复办法                                                                               | 章节                             |
|---------|------------------------------------------------------|----------------------------------------------------------------------------------------------|----------------------------------|
| `E0382` | 你在一个值被移动之后又用了它。                       | 改成借用它（`&x`），而不是移动它；如果确实需要第二份，就用`.clone()`。                       | [4](04-ownership.md)             |
| `E0502` | 你想在某个东西正被读取的时候修改它。                 | 先用完读取的一方，或者调整代码行的顺序。                                                     | [5](05-borrowing.md)             |
| `E0499` | 同一个东西同时有两个`&mut`。                         | 一次只用一个。先结束第一个，再开始第二个。                                                   | [5](05-borrowing.md)             |
| `E0596` | 你想通过`&`引用，或者通过不是`mut`的变量来修改东西。 | 写成`let mut x`，或者在签名里使用`&mut`，并传入`&mut x`。                                    | 2、5                             |
| `E0384` | 你给一个不是`mut`的变量赋了值。                      | 写成`let mut x`。                                                                            | [2](02-values-and-variables.md)  |
| `E0308` | 类型不匹配：期望一种类型，却得到另一种。             | 转换类型（`as`、`.to_string()`、`.parse()`），或者改正类型。检查函数末尾是不是多了一个分号。 | 2、3                             |
| `E0597` | 引用比它指向的东西活得更久。                         | 让所有者活得更久，或者返回一个拥有所有权的值。                                               | [5](05-borrowing.md)             |
| `E0004` | `match`没有覆盖所有情况。                            | 补上缺的分支，或者加上`_ =>`。                                                               | [7](07-enums-and-match.md)       |
| `E0277` | 某个类型不具备代码所需要的能力（缺少特征）。         | 添加特征约束，用`derive`派生该特征，或者换一个类型。对于`?`：返回`Result`。                  | 9、10                            |
| `E0106` | 缺少生命周期标注。                                   | 加上编译器建议的`'a`。                                                                       | [10](10-traits-and-generics.md)  |
| `E0603` | 你用了私有的东西。                                   | 给它加上`pub`。                                                                              | [12](12-modules-crates-tests.md) |

还有四个错误也很常见，原因都很简单。下面逐个列出，并附上引起它们的代码。

### E0425：找不到值

名字拼错了。编译器甚至会猜你的本意。

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**编译器说了什么**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599：没有名为……的方法

你调用了这个类型没有的方法。检查拼写，并到文档里查这个类型提供了什么。比如整数有`abs`和`pow`，但没有`length`。

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**编译器说了什么**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433：使用了未声明的类型

你用了一个还没有导入的名字。加上编译器建议的那行`use`。

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**编译器说了什么**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282：需要类型标注

Rust无法从代码里推断出某个类型。用类型标注或者*turbofish*语法告诉它。

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**编译器说了什么**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

这个程序里，列表始终没有放进任何元素，所以Rust没办法知道它的类型。写成`let items: Vec<i32> = Vec::new();`，或者放进一个元素。

## 几个省时间的好习惯

- **不要靠猜去和编译器较劲。**先问问这个错误说的是哪个概念。几乎所有错误都是下面几种之一：*移动之后又使用*（[第4](04-ownership.md)章），*被借用了两次*或*修改时被借用*（[第5](05-borrowing.md)章）。
- **把它画出来。**把变量画成方框，每个引用画一支箭头。[第4](04-ownership.md)章里的那幅图能解释大多数错误。
- **把示例缩小。**一直删代码，直到只剩下这个错误。问题的形状就会变得清楚，向别人求助时这也是最好的办法。
- **相信`help:`那一行，但要检查。**按编译器说的加上`.clone()`或`mut`，常常是对的，有时却会掩盖设计上的问题。
- **明天再读一遍这个错误。**周一读不懂的错误，到了周五往往就像大白话一样好懂。
