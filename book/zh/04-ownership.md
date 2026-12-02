<!-- i18n: source=5b41a157 status=draft -->

# 所有权

<div class="lede">

这个概念让Rust和你可能熟悉的每一种语言都不一样。要花一点时间才能看明白。请慢慢读这一章，运行每个示例，并做好读两遍的准备。这很正常，并不说明你学得不好。

</div>

> **你将学到什么.**
>
> - 值在内存中放在哪里：栈（stack）和堆（heap）。
> - 所有权的三条规则。
> - 什么是*移动*（move），以及编译器为什么不让你使用已经被移动的值。
> - 移动、复制和克隆的区别。
> - 把一个值传给函数时会发生什么。

## 所有权解决的问题

每个程序都需要内存来存放数据。其中一部分内存是在程序运行时才取用的，例如读取文件，或者根据用户的输入构建一个列表。数据不再需要时，必须有人把内存还回去。常见的做法有三种。

- **垃圾回收器**（Java、Go、JavaScript，Python以相关的形式也是如此）。语言运行时的一部分负责查找不再使用的数据，并把它释放。你用起来很轻松，代价是程序运行时要花费时间和内存。
- **手动管理**（C、C++）。你自己释放内存。这样速度很快，但也很容易出错：释放得太早，就会用到已经失效的数据；释放两次，就会破坏内存；忘了释放，就会泄漏。
- **所有权**（Rust）。由一小组规则决定每块内存何时释放，并由编译器来检查。没有垃圾回收器，也没有手动的`free`。如果你的代码违反了某条规则，就无法编译。

Rust这种方式的代价是，你必须学会这些规则。本章接下来的内容就是这些规则。

## 数据的两个存放处：栈和堆

计算机把你的数据放在两个地方。你只需要对它们各有一个大致的印象。

**栈**又快又整齐。想象一摞盘子。你只能把盘子放到最上面，也只能从最上面拿走一个。每个大小事先已知的变量，比如一个`i32`，都放在这里。函数结束时，它的那些盘子就被拿走了。

**堆**是一大片开阔的空间。当你需要为大小事先未知的东西（比如用户输入的文本）腾出空间时，就向堆申请一块，并得到它的地址。这个地址很小，大小固定，所以可以放在栈上。它指向的数据则一直留在堆上，直到有人把它释放。

`String`两处都会用到（图
6）。在栈上，它保存三个小字段：指向字符的指针、目前有多少个字符（*长度*，length），以及预留了多大的空间（*容量*，capacity）。字符本身放在堆上。

<figure>
<img src="figures/stack-heap.svg"
alt="图 6. String放在两个地方。体积小、大小固定的部分在栈上，并指向堆上的文本。" />
<figcaption aria-hidden="true"><strong>图 6.</strong>
String放在两个地方。体积小、大小固定的部分在栈上，并指向堆上的文本。</figcaption>
</figure>

本章接下来的部分，请把这幅图记在脑子里。所有权关心的主要是堆上的那一部分：*谁负责释放它*？

## 三条规则

> **要记住的图景.**
>
> 1.  每个值都有一个**所有者**（owner）：目前就是一个变量。
> 2.  同一时刻只能有**一个所有者**。
> 3.  当所有者**离开作用域**（out of scope）时，这个值就被**丢弃**（drop）：它的内存被释放。

*作用域*是代码中变量存在的那一部分。它从`let`开始，到它所在代码块的右花括号`}`结束。

你可以亲眼看看这些规则是怎样起作用的。下面的程序定义了一个小类型，它在被丢弃时会打印一条消息。先不用研究这个类型是怎么写的，只看输出就行。

> **先预测.**
>
> 这里创建了三个值：`a`、`b`和`c`。你认为「drop」这几行会以什么顺序出现？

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

**输出**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b`在它所在的代码块一结束就被丢弃了。在`main`结束时，各个值按创建顺序的**相反**顺序被丢弃：先是`c`，然后是`a`。你从来没有写过一行用来释放什么东西的代码。Rust在右花括号处替你插入了这个调用。

## 移动一个值

现在说说那个会让人意外的部分。下面是一个用数字的程序：

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**输出**

``` text
x = 5, y = 5
```

两个变量都能用。现在换成`String`，写法完全一样。

> **先预测.**
>
> 这段代码能编译吗？只有两种可能的答案，而你已经知道那三条规则了。

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**编译器说了什么**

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

它无法编译。把这个错误当作一个故事来读（图
7）：`s1`在第2行诞生，在第3行被*移动*，到第5行才被使用，而那时它已经不在了。

<figure>
<img src="figures/error-anatomy.svg"
alt="图 7. 编译器错误的各个部分，以上面的错误为例。过长的行已缩短。请按编号顺序阅读：出了什么问题、在哪里、一开始是怎么回事、在哪里被移动、哪一行违反了规则，以及一个建议的修复方法。" />
<figcaption aria-hidden="true"><strong>图 7.</strong>
编译器错误的各个部分，以上面的错误为例。过长的行已缩短。请按编号顺序阅读：出了什么问题、在哪里、一开始是怎么回事、在哪里被移动、哪一行违反了规则，以及一个建议的修复方法。</figcaption>
</figure>

为什么`s1`不见了？看看`let s2 = s1;`对内存做了什么（图
8）。Rust复制了栈上的三个小字段：指针、长度、容量。它**没有**复制堆上的文本，因为文本很大时，那样做可能会很慢。现在`s1`和`s2`都指向同一份堆数据。如果两者都允许继续存在，到结尾时它们都会去释放这份数据，这块内存就会被释放两次，这是一个严重的错误。

规则1和规则2避免了这种情况。所有者只能有一个，所以在`let s2 = s1;`这一行之后，所有者是`s2`，而`s1`不再有效。我们说这个值从`s1`**移动**到了`s2`。

<figure>
<img src="figures/move.svg"
alt="图 8. let s2 = s1做了什么。只有栈上的那一小部分被复制。旧变量被划掉了，所以只会有一个所有者去释放堆上的文本。" />
<figcaption aria-hidden="true"><strong>图 8.</strong> let s2 =
s1做了什么。只有栈上的那一小部分被复制。旧变量被划掉了，所以只会有一个所有者去释放堆上的文本。</figcaption>
</figure>

移动改变的是由谁负责清理。堆上的文本没有被复制，也没有任何东西被释放。只有栈上的那一小部分被复制（图
9）。

<figure>
<img src="figures/ownership-timeline.svg"
alt="图 9. 逐行看谁拥有这段文本。在示例的第二行，所有权从s1传给了s2，最后由s2的右花括号释放内存。" />
<figcaption aria-hidden="true"><strong>图 9.</strong>
逐行看谁拥有这段文本。在示例的第二行，所有权从s1传给了s2，最后由s2的右花括号释放内存。</figcaption>
</figure>

> **来自其他语言？.**
>
> - **Python和JavaScript**：`s2 = s1`会让同一个对象有两个名字，两个名字都保持有效。Rust不允许对拥有所有权的数据这样做，因为那样它就不知道该由谁来释放内存了。
> - **C++**：在C++里，`s2 = s1`会做一次复制。Rust的`let s2 = s1;`则类似于`s2 = std::move(s1)`，区别是不会运行任何移动构造函数，而且编译器**禁止**你之后再使用`s1`。
> - **Java和Go**：你从来不用考虑这件事，因为垃圾回收器会处理它。Rust要求你事先多想一点，作为回报，程序运行时没有回收器。

## Copy：什么时候移动不算移动

为什么`i32`的例子行得通？因为整数完全放在栈上。它没有堆数据，所以没有什么需要释放，也不会产生任何混淆。这样的类型被标记为`Copy`：给它赋值会产生一份真正独立的副本，两个变量都保持有效。

在你见过的类型里，下面这些是`Copy`：所有整数、浮点数、`bool`、`char`、`&`引用（reference），以及只由`Copy`类型构成的元组和数组。`String`不是，因为它拥有堆数据。

## 克隆：你主动要求的复制

如果你确实想要两个互相独立的`String`，就用`.clone()`来说明。它连堆上的数据也会一起复制。

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**输出**

``` text
s1 = hello, s2 = hello
```

现在有了两个所有者，各自拥有一份独立的堆数据。代码里的`.clone()`是一个小小的信号：*这可能开销很大*。Rust绝不会在你不知情时复制堆数据，出现`.clone()`就是在告诉你复制发生了。

> **当心.**
>
> 不要靠添加`.clone()`来修复每一个所有权错误。这样做有效，但它掩盖了真正的问题：*这部分代码应该拥有这份数据，还是只是看一看它*？下一章会给你一个更好的答案。

## 所有权与函数

把值传给函数，和`let`的效果完全一样：它会移动。

> **先预测.**
>
> `takes`接收一个`String`。调用之后，`main`打印`name`。这样行得通吗？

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

**编译器说了什么**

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

`takes(name)`把`String`交给了函数。函数的参数`s`成了所有者，`takes`结束时，`s`离开作用域，文本也随之被丢弃。到了第8行，已经没有什么可以打印的了。

看看编译器的`note`：*consider changing this parameter type to borrow
instead*（考虑把这个参数的类型改为借用）。这正是下一章的内容。

有一种办法是把值还回去，也就是把它返回：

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

**输出**

``` text
Ada!
```

这样可行：`name`移了进去，一个新的所有者又移了出来。但它也显得笨拙。如果你只是想问「这段文本有多长？」，你不会想把它交出去，再拿回来。为此，Rust有*引用*。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序创建一个`String`，做一份独立的副本，给副本加上`!`，再把两个都打印出来。请把这些行排好顺序。
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## 试一试

> **试一试.**
>
> 1.  从克隆的示例里删掉`.clone()`，读一读错误。
> 2.  把数字示例里的`x`和`y`改成`String`，看看是哪一行报错。
> 3.  在`Noisy`示例里，在一个新的内层代码块中加入第四个值`_d`，运行之前先预测输出。
> 4.  把`takes(name)`改成`takes(name.clone())`。它能编译。这是正确的修复方法吗，还是有更好的办法？（记住你的答案；[第5](05-borrowing.md)章会再回头讨论。）

## 自我检查

> **自我检查.**
>
> 1.  说出所有权的三条规则。
> 2.  在`let b = a;`之后，什么时候还能使用`a`，什么时候不能？
> 3.  `.clone()`做了什么，是移动没有做的？
> 4.  值在什么时候被丢弃？
> 5.  如果`takes`有一个`String`参数，调用`takes(name)`时，`name`会怎么样？
> 6.  *来自[第3](03-functions-and-control-flow.md)章*：如果一个代码块的最后一行以分号结尾，这个代码块的值是什么？
>
> [答案在本书末尾。](answers.md#answers-04-ownership)

> **小结.**
>
> - 每个值都有一个所有者。所有者离开作用域时，值就被丢弃。
> - 对拥有所有权的值赋值或传递，会**移动**它。旧变量不能再使用。
> - 数字这类简单的、只放在栈上的类型是`Copy`，所以它们会被复制。
> - `.clone()`会按你的要求做出一份真正的副本。
> - **要记住的图景**：`String`是栈上的一个小东西，它指向堆上的文本，而且恰好有一个变量拥有它。
