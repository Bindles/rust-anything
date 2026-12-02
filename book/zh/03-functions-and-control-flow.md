<!-- i18n: source=71eff349 status=draft -->

# 函数与控制流

<div class="lede">

现在你会存放值了。这一章讲如何用它们做事：把步骤组合成函数，用`if`做选择，用循环重复工作。它还会教你一个让大多数新手感到意外的概念：在Rust里，几乎一切都是表达式。

</div>

> **你将学到什么.**
>
> - 如何写一个带参数和返回值的函数。
> - 语句和表达式有什么区别。
> - `if`、`loop`、`while`和`for`。
> - 为什么一个多余的分号会让函数出错。

## 函数

你已经写过一个函数（function）了：`main`。这里是第二个。

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**输出**

``` text
2 + 3 = 5
```

把第一行拆开来读：

- `fn add`的意思是「一个名叫`add`的函数」。
- `(a: i32, b: i32)`列出*参数*（parameter）。每个参数都有名字和类型。在这里，Rust总是要求你把类型写出来。
- `-> i32`表示这个函数*返回*一个`i32`。
- 函数体是`a + b`。没有`return`，也没有分号。这是有意为之，下一节会解释原因。

不返回任何东西的函数没有`->`。你在`main`上已经见过了。

## 语句和表达式

Rust有两种行。

- **语句**（statement）做某件事，不给出值。`let x = 5;`是语句。
- **表达式**（expression）算出一个值。`a + b`是表达式。`5`也是。像`add(2, 3)`这样的调用也是。

代码块`{ ... }`也是表达式。它的值就是最后一行的值，**前提是那一行没有分号**。

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**输出**

``` text
y is 4
```

内层的代码块创建了`x`，它的最后一行`x + 1`没有分号，所以这个代码块的值是`4`。这个值被放进了`y`。函数体是一个代码块，所以没有分号的最后一个表达式，就是函数返回的值。这就是上面`a + b`能行的原因。

### 分号陷阱

加上分号，会把表达式变成语句，而语句没有值。

> **先预测.**
>
> 这个版本的`add_one`在`x + 1`后面有一个分号。它能编译吗？编译器会说什么？

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**编译器说了什么**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

这个函数承诺返回`i32`，却返回了`()`，那是Rust里表示「什么都没有」的名字。编译器指着那个分号，告诉你把它删掉。这是初学者最常见的错误之一，现在你一眼就能认出它了。

你也可以用`return`提前离开函数。想在中途停下来时，就用它：

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**输出**

``` text
negative
zero
positive
```

现在先别管`&'static str`：它是代码里写在引号之间的文本的类型。接下来的两章里，你会正式认识它。

## 用if做选择

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**输出**

``` text
mild
```

有两条规则和许多语言不同：

1.  条件（condition）两边不需要括号。
2.  条件必须是`bool`。Rust不会把数字当作真或假。

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**编译器说了什么**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

因为`if`是表达式，所以它可以给出一个值。每个分支必须有相同的类型：

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**输出**

``` text
7 is odd
```

`%`号给出除法之后的余数。给出一个值的`if`，起的是其他语言里三元运算符`? :`的作用。它只是一个普通的`if`。

## 重复工作

Rust有三种循环（loop）。

**`loop`**一直重复，直到你`break`。你可以给`break`一个值，这样循环也是表达式。

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**输出**

``` text
result is 40
```

`count += 1`是`count = count + 1`的简写。

**`while`**在条件为真的时候一直重复。

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**输出**

``` text
3...
2...
1...
liftoff
```

**`for`**逐个走过某样东西里的各项。它是你用得最多的循环。

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**输出**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4`是一个*范围*（range）：它从1开始，在4**之前**停止。`1..=3`包含最后一个数。`.rev()`倒着走。当你像`for name in names`那样直接遍历各项本身时，就没有会弄错的下标。

`continue`跳过这一轮剩下的部分，进入下一轮。`break`离开循环。

## 综合起来

这个程序打印一个数，或者对能被3或5整除的数打印一个单词。它用到了一个函数、一个循环和一串`if`。

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**输出**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

这个函数返回一个`String`，它是一段拥有所有权的文本，可以在运行时（run
time）创建。（`String::from("fizz")`用一个带引号的字面量创建它。）为什么有两种文本，我们会在[第4](04-ownership.md)章里解释。现在只需要注意：`if`的每个分支都返回一个`String`，而且没有一个以分号结尾。

## 注释

`//`后面的任何内容，编译器都会忽略。用注释来说明**为什么**，而不是做了什么。

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**输出**

``` text
90
```

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这些行组成一个依次打印`3`、`2`、`1`，然后打印`go!`的程序。请把它们排成正确的顺序。
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## 试一试

> **试一试.**
>
> 1.  在fizzbuzz程序里，把循环改成`1..=30`。
> 2.  让`label`对能被7整除的数也返回`"bang"`。
> 3.  在`label`的最后一个表达式后面加一个分号，然后读一读错误。
> 4.  写一个`for`循环，打印从2到10的偶数。用`.step_by(2)`：`for i in (2..=10).step_by(2)`。

## 动手做

> **动手做.**
>
> 写一个函数`fn is_leap(year: u32) -> bool`。如果一年能被4整除，它就是闰年；但能被100整除的年份除外，除非它们同时也能被400整除。然后打印从1896年到1912年的每一年是不是闰年。
>
> 提示：你可以用`&&`（与）、`||`（或）和`!`（非）来组合条件。

## 自我检查

> **自我检查.**
>
> 1.  一个函数以`a * b;`（带分号）结尾，并且有`-> i32`。编译器会说什么，怎么修？
> 2.  这个代码块的值是什么？`{ let a = 2; a + 1 }`
> 3.  `for i in 1..5`包含5吗？
> 4.  为什么Rust拒绝`if 1 { ... }`？
> 5.  *来自[第2](02-values-and-variables.md)章：*`let x = 5;`后面再跟一句`let x = "five";`会怎样，为什么行得通？
> 6.  *来自[第2](02-values-and-variables.md)章：*怎样得到一个可以改变的变量？
>
> [答案在本书末尾。](answers.md#answers-03-functions-and-control-flow)

> **小结.**
>
> - 函数列出带类型的参数和以`->`引出的返回类型。没有分号的最后一个表达式就是它的值。
> - 分号把表达式变成没有值的语句。
> - `if`的条件必须是`bool`，而`if`本身可以给出一个值。
> - `loop`、`while`和`for`重复工作。通常的选择是对一个范围用`for`。
