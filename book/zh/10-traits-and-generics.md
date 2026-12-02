<!-- i18n: source=35654892 status=draft -->

# 特征与泛型，轻轻上手

<div class="lede">

到目前为止，每个函数处理的都是某一种具体的类型。你常常希望同一段代码能用于许多类型：在任何一组可以比较的东西里找出最大的，或者打印任何能说出自己名字的东西。泛型（generic）和特征（trait）就是Rust做到这一点的办法。我们这里只迈出第一步，而且是轻轻的一步。

</div>

> **你将学到什么.**
>
> - 什么是泛型函数，`T`是什么意思。
> - 什么是特征，以及如何为你自己的类型实现特征。
> - 如何用特征约束（trait bound）表达「任何能做这件事的类型」。
> - 你会一直用到的特征：`Debug`、`Display`、`Clone`、`PartialEq`。
> - 编译器提到*生命周期*（lifetime）时是什么意思，以及现在该怎么应对。

## 你已经用过泛型了

回头看看：`Vec<i32>`、`Option<String>`、`HashMap<&str, u32>`。尖括号里的部分是*类型参数*（type
parameter）。`Vec<T>`是一个定义，对任何`T`都适用。这就是**泛型**类型。

你也可以自己写泛型函数。先从一个在列表里找最大数、但只适用于`i32`的函数开始：

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**输出**

``` text
9
```

要让它适用于每一种类型，把`i32`换成一个类型参数`T`：

> **先预测.**
>
> 我们只把`i32`改成了`T`，别的什么都没动。它能编译吗？比较两个未知类型的值，可能会出什么问题？

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**编译器说了什么**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T`可以是*任何*类型，而并非每种类型都能用`>`来比较。一个代表「任何东西」的类型什么也做不了，除非你说明它必须能做什么。编译器的`help`行正好给出了做法：**用特征来限制`T`**。

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**输出**

``` text
9
1.5
zebra
```

现在一个函数就能用于整数、浮点数和文本。`T: PartialOrd`读作「任何可以按顺序比较的类型`T`」。这个条件就是**特征约束**。

## 特征：共享的行为

**特征**是一份清单，列出一个类型能做哪些事。它是一个承诺：*任何实现了这个特征的类型，都有这些方法*。如果你了解Java、C#或TypeScript里的接口，特征与它非常接近。

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**输出**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }`列出方法的签名。`impl Speak for Dog { ... }`的意思是「`Dog`履行了这个承诺」，并给出方法体。一个类型可以实现许多特征。

现在来写一个函数，它接受**任何**实现了`Speak`的类型：

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**输出**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak`和`<T: Speak>`的意思相同。前者更短，后者更灵活。Rust会为你实际用到的每个类型各生成一份专门化的机器码，所以没有运行时查找，速度和你为每个类型手写一个函数一样。代价在构建时支付：要编译更多的代码，程序也更大。（Rust还有一种在运行时做决定的办法，留到以后再说。）

特征可以包含一个*默认*方法，类型可以原样使用它，也可以替换它：

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**输出**

``` text
Hello, Ada!
```

## 你每天都会用到的特征

标准库定义了许多特征。其中几个几乎出现在每个程序里。

| 特征         | 它给你什么                             | 怎么得到它                         |
|--------------|----------------------------------------|------------------------------------|
| `Debug`      | 用`{:?}`打印                           | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                             | `#[derive(Clone)]`                 |
| `Copy`       | 复制而不是移动（小的、只在栈上的类型） | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==`和`!=`                             | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`、`>`等等                           | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | 用`{}`打印                             | 你自己手写                         |

`derive`请编译器替你写出实现。下面是一个派生了几个特征的类型：

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**输出**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

因为`Point`是`Copy`，`let b = a;`是复制而不是移动（对照[第4](04-ownership.md)章）。

`Display`不能派生，因为只有你知道自己的类型应该是什么样子。没有它，`println!("{}", p)`就是一个错误：

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**编译器说了什么**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

所以自己来写：

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**输出**

``` text
(1, 2)
(1, 2)
```

`fmt`的样子永远一样：用`write!`往`f`里写。另外还有一个好处：任何实现了`Display`的类型，都白送一个`.to_string()`。

> **来自其他语言？.**
>
> - **Java、C#、TypeScript：**特征像接口。区别在于：类型通过单独的`impl`块获得特征，而且你可以为标准库里的类型实现你自己的特征。
> - **Python：**特征像协议（protocol）或抽象基类。`Display`对应`__str__`，`Debug`对应`__repr__`，`PartialEq`对应`__eq__`。
> - **C++：**泛型像模板，但有一点不同：特征约束是在写函数时检查的，而不是在每次使用时检查，所以错误信息很短。（C++20的concepts也有类似的作用。）
> - **Go：**像接口，但类型要明确说出它实现了哪些特征。

## 初识生命周期

你很快就会遇到一个关于*生命周期*的错误。与其以后匆忙地撞上它，不如现在在这里平静地把它讲清楚。

> **留到以后.**
>
> 生命周期是个更大的话题，而本书需要的不会超过这一页。作为初学者，你很少需要自己去写它们。

下面这个函数返回两个字符串中较长的那个：

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**编译器说了什么**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

这个函数返回一个引用。引用必须指向一个活得足够久的东西（[第5](05-borrowing.md)章）。编译器需要知道：答案是借用自`a`，还是借用自`b`？你用一个**生命周期名称**来告诉它，写作`'a`。它的意思是：「结果存活的时间，不会比它所来自的输入更长。」

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**输出**

``` text
hello
```

生命周期就是一个引用保持有效的时长，而`'a`只是它的名字。在函数签名里，它是一个标签，把传进来的引用和传出去的引用联系在一起。它不会改变任何东西活多久。它只是告诉编译器这些引用之间的关系，好让编译器检查你的代码。当编译器要你写一个生命周期时，就像上面那样，加上它建议的标签。如果一个函数的输入里恰好只有一个引用（或者它是一个接受`&self`的方法），编译器会替你补上这个标签。这就是为什么[第5](05-borrowing.md)章里的`first_word(s: &str) -> &str`不写它也能编译。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序定义了一个特征`Area`，为`Square`实现了它，并打印出一个面积。把这些行排好顺序。
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## 试一试

> **试一试.**
>
> 1.  添加第三个实现了`Speak`的类型，并对它调用`announce`。
> 2.  给`Robot`加上`#[derive(Debug)]`，并用`{:?}`打印它。
> 3.  修改`Point`，让`a == b`为假，然后派生`PartialOrd`，试试`a < b`。
> 4.  在`longest`里删掉`<'a>`，再读一遍错误。现在`help:`说了什么？

## 动手做

> **动手做.**
>
> 写一个特征`Shape`，带一个方法`fn area(&self) -> f64`和一个方法`fn name(&self) -> String`。为`Circle { radius: f64 }`和`Rect { w: f64, h: f64 }`实现它。再写一个泛型函数`fn describe<T: Shape>(shape: &T) -> String`，返回类似`circle: 78.5`的文本。

## 自我检查

> **自我检查.**
>
> 1.  `fn largest<T: PartialOrd>`里的`T`代表什么？`: PartialOrd`又加上了什么？
> 2.  用一句话说，什么是特征？
> 3.  `Debug`和`Display`有什么区别？哪一个可以派生？
> 4.  `#[derive(Clone, Copy)]`会给结构体带来什么变化？
> 5.  像`'a`这样的生命周期告诉了编译器什么？
> 6.  *来自[第7](07-enums-and-match.md)章：*`Option<T>`是什么？
> 7.  *来自[第4](04-ownership.md)章：*移动和复制有什么区别？
>
> [答案在本书末尾。](answers.md#answers-10-traits-and-generics)

> **小结.**
>
> - 泛型函数或泛型类型使用类型参数（比如`T`），来处理许多种类型。
> - 特征是一个类型承诺拥有的一组方法。`impl Trait for Type`就是在履行承诺。
> - 特征约束（`T: Speak`或`&impl Speak`）说明泛型类型必须能做什么。
> - `derive`替你写出常见的特征。`Display`要你自己写。
> - 像`'a`这样的生命周期标签，把传进来的引用和传出去的引用联系在一起。
