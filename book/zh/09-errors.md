<!-- i18n: source=ea6859c1 status=draft -->

# 处理错误

<div class="lede">

事情总会出岔子：文件不见了，用户在该输入数字的地方敲了「forty」，网络调用失败了。Rust把这些情况当作函数类型的一部分，所以你不可能忘掉它们。这一章就来讲怎么做。

</div>

> **你将学到什么.**
>
> - bug（panic）和意料之中的失败（`Result`）有什么区别。
> - `Result<T, E>`是怎么工作的，以及如何用`match`处理它。
> - `?`运算符如何把错误向上传给调用者。
> - 什么时候可以使用`unwrap`和`expect`。

## 两种失败

Rust把失败分成两类。

- **bug。**程序处在一个本不该出现的状态：下标越过了末尾，或者本该存在的值不存在。正确的做法是停下来，而且要大声地停。Rust把这叫作**panic**。
- **意料之中的失败。**文件可能不存在，输入可能不是数字。这些都很正常，程序应该自己决定怎么办。Rust把它们作为**`Result`**返回。

你已经见过panic了：在一个很短的列表上取`v[99]`。你也可以用`panic!("message")`亲手制造一个，或者对一个失败的结果调用`unwrap`：

> **先预测.**
>
> `"forty"`不是数字。你觉得`parse`会怎么做？`unwrap`又会怎么处理这个结果？

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**程序说了什么**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

panic会打印出发生的位置和原因，然后程序以非零的退出码结束。如果这是个bug，这样没问题。但对于用户敲几下键盘就能引起的情况，这样就不行了，所以下一节很重要。

## Result：把成功或失败当作一个值

`parse`不会瞎猜。它返回一个`Result`，这是标准库里的一个枚举：

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)`装着成功的值，类型是`T`。`Err(error)`装着错误，类型是`E`。这和[第7](07-enums-and-match.md)章的`Option`是同一个思路，只不过失败时还附带了原因。用`match`处理两种情况：

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**输出**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()`告诉`parse`要产生哪种类型。这个小小的`::<i32>`叫作*turbofish*，在Rust自己推断不出类型时才需要它。

## 让你自己的函数返回Result

当你自己的函数可能失败时，就返回一个`Result`。这里的错误只是一个普通的`String`，对第一个程序来说已经够用了：

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**输出**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

签名`Result<u32, String>`是对每个调用者的承诺：*你要么拿到一个年龄，要么拿到一条说明为什么没有年龄的消息。*调用者必须先处理`Err`的情况，才能用到这个年龄。

## ?运算符

当一个函数要调用好几件可能失败的事时，每一件都用`match`处理会很啰嗦。`?`运算符替你做了最常见的那件事：如果值是`Ok`，就把里面的值取出来，继续往下走；如果是`Err`，就**立刻从当前函数返回这个错误**（图
14）。

<figure>
<img src="figures/result.svg"
alt="图 14. 三个步骤，每一步都可能失败。每遇到一个 ?，程序要么留在Ok轨道上，要么转到Err轨道，并跳过剩下的步骤。" />
<figcaption aria-hidden="true"><strong>图 14.</strong> 三个步骤，每一步都可能失败。每遇到一个
?，程序要么留在Ok轨道上，要么转到Err轨道，并跳过剩下的步骤。</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**输出**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

`part.trim().parse()?`这一行就是关键。遇到不合法的数字时，`sum_numbers`当场停下，把错误交给它的调用者。这里没有`match`，错误也无法被忽略。`?`是「否则就返回这个错误」的简写。它还会把错误转换成这个函数的错误类型，这就是`Box<dyn Error>`能接收任何标准错误的原因。

`?`只能用在本身返回`Result`（或`Option`）的函数里。`main`默认什么都不返回，所以下面这段会失败：

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**编译器说了什么**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

完整的编译器信息还会给出修改办法：让`main`返回一个`Result`。初学者常用的类型是`Result<(), Box<dyn Error>>`。可以这样读它：「成功时什么也没有，失败时是*任何一种错误*」。`Box<dyn Error>`是一个能装下任何错误类型的盒子，所以`?`对它们全都适用。

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**程序说了什么**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

当`main`返回一个`Err`时，程序会把它打印出来，并以失败码退出。一切顺利时，`main`以`Ok(())`结束：`()`的意思是「没有东西可返回」，`Ok`把它包起来。这个写法是[第13](13-project-wordfreq.md)章那个项目的基础。

## 把Option变成Result

有时你手里是一个`Option`，却想得到一个带原因的错误。`ok_or`就能做到：

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**输出**

``` text
Ok("hello")
Err("the text is empty")
```

## 读取输入

真正的程序要从用户那里拿到文本。下面这个程序读取一行，并尝试把它变成数字。你没法把它当作本书的一部分来运行，因为它会等你输入，但你可以自己用`cargo run`来运行它：

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line`也返回一个`Result`，因为读取可能失败。这里我们用了`expect`，它出错时会带着我们写的消息崩溃。对一个很小的程序来说，这是可以接受的。人们要依赖的工具则会用`?`。`read_line(&mut input)`这一行把我们的`String`以`&mut`的形式借出去，`read_line`再把敲进来的文本追加到里面（又是[第5](05-borrowing.md)章的内容）。

## 什么时候可以用unwrap？

`unwrap()`和`expect("why this cannot fail")`会把错误变成panic。可以在这些场合使用它们：

- **示例和快速实验里**，崩溃无所谓，
- **测试里**，panic正是测试失败的方式，
- **你知道失败不可能发生时**，比如解析一个你刚写下的字面量：`"42".parse::<i32>().unwrap()`。

如果用`expect`，请写下这个调用*为什么应该成功*的理由。它失败时，你就能知道作者当初是怎么想的：

``` text
the list should not be empty
```

凡是用户、文件或网络可能弄错的事，都不要用它们。对这些情况，要返回`Result`，并使用`?`。

> **来自其他语言？.**
>
> - **JavaScript、Python、Java、C#：**异常会顺着调用栈一路向上飞，而在Python、JavaScript和C#
>   里，函数签名不会提醒你。（Java的受检异常会，但只限一部分。）在Rust里，可能失败这件事写在返回类型里，而`?`是一种看得见的、只有一个字符的向上传递方式。
> - **Go：**`Result`和`?`与`val, err := ...; if err != nil { return err }`是同一个思路，只不过检查被内置进了类型里。
> - **C：**不会再有没人去检查的`-1`返回码。被忽略的`Result`会让编译器给出警告。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个函数从文本里读出一个数字并把它翻倍，或者返回解析错误。请把这些行排好顺序。
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## 试一试

> **试一试.**
>
> 1.  在`parse_age`里加第二条规则：小于1的年龄也是错误。
> 2.  在`sum_numbers`里加一个对`i32`来说太大的数字，比如`99999999999`，然后读一读错误信息。它和`InvalidDigit`是同一种吗？
> 3.  在`sum_numbers`里把`?`换成`.unwrap()`，并用`"1, x"`调用它。有什么变化？
> 4.  让`main`返回`Result<(), Box<dyn Error>>`，并在其中一个调用上使用`?`。

## 动手做

> **动手做.**
>
> 写`fn divide(a: f64, b: f64) -> Result<f64, String>`，当`b`为零时返回错误。用几组数调用它，并打印每个结果或消息。
>
> 然后写`fn average(numbers: &[f64]) -> Result<f64, String>`，对空切片返回错误，否则返回平均值。提示：`numbers.iter().sum::<f64>()`。

## 自我检查

> **自我检查.**
>
> 1.  panic和`Result`有什么区别？各举一个例子。
> 2.  `Result<T, E>`的两个变体是什么？
> 3.  `?`遇到`Err`时做什么？遇到`Ok`时呢？
> 4.  为什么`?`在什么都不返回的`main`里无法编译？
> 5.  说出一个可以用`unwrap`的地方，和一个不可以用的地方。
> 6.  *来自[第7](07-enums-and-match.md)章：*`Option`和`Result`有什么区别？
> 7.  *来自[第8](08-collections.md)章：*对一个很短的列表，`v.get(99)`返回什么？
>
> [答案在本书末尾。](answers.md#answers-09-errors)

> **小结.**
>
> - panic用于bug。`Result<T, E>`用于你预料到的失败。
> - `match`处理`Ok`和`Err`。`?`把`Err`向上传给调用者，并把`Ok`解开。
> - 使用`?`的函数本身必须返回`Result`。对`main`，用`Result<(), Box<dyn Error>>`。
> - `unwrap`和`expect`会panic。只把它们留给测试、实验和不可能发生的情况。
