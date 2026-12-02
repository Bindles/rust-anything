<!-- i18n: source=c739cd00 status=draft -->

# 结构体与方法

<div class="lede">

对大多数程序来说，只有数字和文本是不够的。一个银行账户有所有者和余额。一本书有书名和页数。*结构体*（struct）让你把相关的值归在同一个名字之下，并赋予它行为。

</div>

> **你将学到什么.**
>
> - 如何定义一个结构体，并创建它的值。
> - 如何打印结构体，用于调试。
> - 如何用`impl`添加方法（method）和关联函数（associated function）。
> - `&self`、`&mut self`和`self`如何与所有权和借用联系起来。

## 用结构体把数据组合在一起

**结构体**是你自己设计的类型。你列出它的**字段**，每个字段都有名字和类型。

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**输出**

``` text
The Rust Programming Language has 560 pages
finished? false
```

创建一个值时，写出结构体的名字，并给每个字段一个值，顺序随意。用点号访问字段。

要修改某个字段，整个变量都必须是`mut`。Rust不允许你把单个字段标记为可变。

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**输出**

``` text
Dune (412 pages) finished: true
```

当变量与字段同名时，名字只写一次就行。这叫*字段初始化简写*（field init shorthand）：

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**输出**

``` text
(3, 4)
```

### 结构体拥有它的字段

结构体*拥有*它里面的值。上面的`Book`拥有它的`title`字符串。`Book`被丢弃时，它的`title`也随之被丢弃。[第4](04-ownership.md)章的所有规则都适用：移动一个结构体，就会移动它里面的所有东西；只有在你明确要求、并且每个字段都是`Copy`的情况下，结构体才是`Copy`。

## 打印结构体

如果你试一试`println!("{}", book)`，它无法编译，因为Rust不知道你希望`Book`长什么样子。为了调试，在结构体上面加一行：`#[derive(Debug)]`。它请编译器替你把相应的代码写出来。然后使用`{:?}`，或者用`{:#?}`得到分成多行的版本。

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**输出**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## 方法

**方法**是属于某个结构体的函数。方法写在`impl`块里（`impl`是*implementation*的缩写，意思是「实现」）。方法的第一个参数总是`self`，它代表调用这个方法的那个值。

> **先预测.**
>
> 这段代码有一个叫`area`的方法。运行之前，先算出它会打印什么。看看`self`的三种写法。你认为每一种是什么意思？

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**输出**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

你用点号调用方法：`big.area()`。Rust会替你把`big`作为`self`传进去。`self`的三种形式，是所有权规则换了一种样子：

| 写法        | 含义                               | 章  |
|-------------|------------------------------------|-----|
| `&self`     | 借用这个值，用来**读取**它。       | 5   |
| `&mut self` | 借用这个值，用来**修改**它。       | 5   |
| `self`      | **拿走**这个值。调用者就失去了它。 | 4   |

大多数方法使用`&self`。方法要修改值时使用`&mut self`，而`self`很少用：比如当方法把一个值变成另一种东西的时候。

## 关联函数

`impl`块里**没有**`self`的函数是*关联函数*。你用类型名加`::`来调用它。常见的例子是创建值的函数，通常叫`new`。你已经用过一个了：`String::from`。

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**输出**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

你可以有任意多个`impl`块。它们可以用来把相关的函数归在一起。

> **来自其他语言？.**
>
> - **Python**：`&self`就像`self`，但Rust会标明方法是读取、修改还是消耗它。没有`__init__`：结构体由它的字段创建，`new`只是一种约定。
> - **JavaScript和Java**：Rust里没有类，也没有继承。结构体保存数据，`impl`添加方法。要在类型之间共享行为，你会在[第10](10-traits-and-generics.md)章用到*特征*（trait）。
> - **C和C++**：结构体就像C的结构体，`impl`就像成员函数。没有隐藏的指针：`&self`是显式写出来的。

## 元组结构体

结构体也可以有没有名字的字段。当整体需要一个名字、而各个部分不需要名字时，这很方便。

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**输出**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters`和普通的`f64`是不同的类型，所以在需要距离的地方，你不能直接传一个裸数字。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序定义了一个带有`increment`方法的`Counter`，然后使用它。请把这些行排好顺序。
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## 试一试

> **试一试.**
>
> 1.  给`Book`加上`#[derive(Debug)]`，并用`{:#?}`打印它。
> 2.  给`Book`添加一个方法`fn is_long(&self) -> bool`，页数超过500时返回`true`。
> 3.  让`grow`接收`&self`而不是`&mut self`，然后读一读错误。
> 4.  给`Book`添加`fn finish(&mut self)`，它把`finished`设为`true`。

## 动手做

> **动手做.**
>
> 构建一个`BankAccount`结构体，包含`owner: String`和`balance: i64`。
>
> - `BankAccount::new(owner: &str) -> BankAccount`让余额从`0`开始。（使用`owner.to_string()`。）
> - `deposit(&mut self, amount: i64)`往余额里加钱。
> - `withdraw(&mut self, amount: i64) -> bool`从余额里扣钱，只有在钱够的时候才返回`true`。否则什么都不改变，并返回`false`。
> - `describe(&self) -> String`返回形如`Ada: 80`的文本。（使用`format!("{}: {}", ...)`，它的用法和`println!`类似，但会返回一个`String`。）
>
> 创建一个账户，存几笔钱，再做一次失败的取款，并打印结果。

## 自我检查

> **自我检查.**
>
> 1.  方法和关联函数有什么区别？
> 2.  第一个参数有哪三种形式，每一种对所有权意味着什么？
> 3.  要让`{:?}`能用，你要在结构体上面加什么？
> 4.  你能只让结构体的某一个字段可变吗？
> 5.  *来自[第5](05-borrowing.md)章*：如果`big`是用普通的`let`创建的，为什么不能调用`big.grow(5)`？
> 6.  *来自[第4](04-ownership.md)章*：如果一个函数按值接收`book: Book`，你的变量会怎么样？
>
> [答案在本书末尾。](answers.md#answers-06-structs-and-methods)

> **小结.**
>
> - 结构体把有名字的字段组合成一个类型。它拥有里面的东西。
> - `#[derive(Debug)]`让你可以用`{:?}`和`{:#?}`打印它。
> - 方法写在`impl`块里。`&self`读取，`&mut self`修改，`self`消耗。
> - 没有`self`的函数，比如`new`，用`::`调用。
