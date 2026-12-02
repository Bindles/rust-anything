<!-- i18n: source=611137c1 status=draft -->

# 模块、crate与测试

<div class="lede">

只有一个文件、却有五十个函数的程序很难读。本章讲如何把代码拆分成模块（module）和文件，如何使用别人写的库，以及如何写测试（test），让你改代码时不用提心吊胆。

</div>

> **你将学到什么.**
>
> - `mod`、`pub`和`use`如何组织代码。
> - 如何把一个程序拆分成多个文件。
> - 如何用`cargo add`添加一个库（一个*crate*）。
> - 如何用`cargo test`编写并运行测试。

## 你会听到的词

- **包**（package）是`cargo new`做出来的东西：一个带有`Cargo.toml`的文件夹。
- **crate**是一个编译单元：要么是一个程序（*二进制crate*，从`src/main.rs`开始），要么是一个库（*库crate*，从`src/lib.rs`开始）。一个包里有一个或多个crate。
- **模块**是crate内部一组有名字的代码。

## 模块

模块把相关的项（item）归在一起，并决定其中哪些从外部可见。你用`mod`来写一个模块：

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**输出**

``` text
planted beans
carrot
```

模块构成一棵树（图 16）。你用`::`在树上走，就像沿着路径走过一个个文件夹。

<figure>
<img src="figures/module-tree.svg"
alt="图 16. 一个crate就是一棵模块树。crate本身是根。像crate::kitchen::cook这样的路径，通过沿着树往下走来指明一个函数。" />
<figcaption aria-hidden="true"><strong>图 16.</strong>
一个crate就是一棵模块树。crate本身是根。像crate::kitchen::cook这样的路径，通过沿着树往下走来指明一个函数。</figcaption>
</figure>

### 项默认是私有的

> **先预测.**
>
> `plant`写的时候没有`pub`。`main`在`garden`模块之外，却调用了它。能编译吗？

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**编译器说了什么**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

模块里的项是私有的：外部的代码够不到它们。加上`pub`就可以共享一个。这是个好的默认。一个模块可以把它的辅助函数藏起来，只向程序的其余部分展示一小组整洁的函数。

### 用use缩短名字

写很长的路径会让人厌倦。`use`把一个名字带入作用域：

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**输出**

``` text
27
16
```

你已经为`std::collections::HashMap`用过`use`了。在模块里面，`super::`的意思是「我上面的那个模块」，`crate::`的意思是「这个crate的根」。

## 拆分成文件

模块一旦变大，就给它单独一个文件。把代码放进`src/garden.rs`，然后在`src/main.rs`里写`mod garden;`，用分号代替大括号。Rust会替你加载这个文件。

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      包含这一行：mod garden;
    └── garden.rs    放着garden模块的代码
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

这些代码和原来在`mod garden { ... }`里面时一模一样，只是搬了地方。大括号变成了文件，`garden::plant`仍然可用。

## 使用库

Rust的库叫作crate，它们共享在[crates.io](https://crates.io)上。你用`cargo add`添加一个。以`itertools`为例，它是一个提供额外迭代器方法的库。

**终端**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo会替你编辑`Cargo.toml`：

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

你读到这里时，版本号可能已经更新了，这没有关系。现在在`src/main.rs`里使用它：

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**终端**

``` bash
cargo run
```

**输出**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo下载了这个crate和它所依赖的那个crate，编译了它们，并运行了你的程序。第一次构建花的时间更长，之后的构建会重用已完成的工作。Cargo还写了一个叫作`Cargo.lock`的文件，它记录了所用的确切版本，这样你的构建明天还是一样的。

> **当心.**
>
> crate是别人写的代码，却以和你的代码相同的权限运行。优先选择被广泛使用且持续维护的crate，在[docs.rs](https://docs.rs)上阅读它们的文档，并让你的依赖列表保持简短。

## 测试

测试是一个检查其他代码是否正常工作的函数。Rust内置了测试，不需要额外的库。你用`#[test]`标记一个函数，用`assert_eq!(left, right)`来比较。测试如果顺利结束就通过，如果panic了就失败。

通常把测试放在同一个文件底部的一个模块里，用`#[cfg(test)]`标记，这样它只在你运行测试时才会被构建：

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;`把上面那个模块里的所有东西带进测试里。用下面的命令运行它们：

**终端**

``` bash
cargo test
```

**输出**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

（`cargo test`还会多打印几行，关于编译以及测试在哪里。这里列出的是要紧的几行。）现在故意弄坏一个。把第二个测试的期望值改成`-6`：

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**编译器说了什么**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

一条好的失败信息会告诉你测试的名字、哪一行，以及两个值。注意，一个测试失败并不会让其他测试停下来。把数字改对，再运行一次，那一行就变绿了。

> **提示.**
>
> 发现bug时就写一个测试：先写一个因为这个bug而失败的测试，再修改代码，直到它通过。这样这个bug就再也不会悄无声息地回来。在本书后面，最大的例子是[第13](13-project-wordfreq.md)章，在那里测试让我们有信心去修改代码。

你还可以用`#[should_panic]`测试某件事会出错，测试也可以返回一个`Result`，这样你就能在里面使用`?`。眼下，`assert_eq!`和`assert!`已经能满足大部分需要。

> **来自其他语言？.**
>
> - **JavaScript：**`cargo test`像Jest或Vitest，是内置的。**Python：**像`pytest`，测试就放在代码旁边。
> - **Java：**`mod tests`像同一个文件里的一个JUnit类。**Go：**和`go test`是同一个想法。
> - **npm、pip、Maven：**`Cargo.toml`就是`package.json`，`Cargo.lock`就是`package-lock.json`。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序有一个带公有函数的模块，`main`通过一个`use`调用它。把这些行排好顺序。
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## 试一试

> **试一试.**
>
> 1.  把`garden::vegetables`前面的`pub`去掉，读一读错误。
> 2.  为`cube`加一个`#[test]`（在模块那个例子里面），然后运行`cargo test`。
> 3.  在一个新项目里运行`cargo add fastrand`，看看`Cargo.toml`里变了什么。
> 4.  写一个你预期会失败的测试，并读完整条失败信息。

## 动手做

> **动手做.**
>
> 创建一个项目，里面有一个模块`temperature`，其中有两个公有函数`c_to_f`和`f_to_c`，就是[第2](02-values-and-variables.md)章里的那两个。把这个模块移到它自己的文件里。再加一个测试模块，检查`c_to_f(100.0) == 212.0`，并检查转换过去再转换回来能得到同一个值（用一个在浮点数里是精确的值，比如`0.0`）。

## 自我检查

> **自我检查.**
>
> 1.  包、crate和模块有什么区别？
> 2.  模块里的项默认是公有的还是私有的？怎么改变？
> 3.  `use`有什么作用？
> 4.  哪条命令把一个库添加到你的项目里？
> 5.  `#[cfg(test)]`有什么作用？
> 6.  *来自[第10](10-traits-and-generics.md)章：*什么是特征约束？
> 7.  *来自[第11](11-closures-and-iterators.md)章：*`.collect()`做什么？
>
> [答案在本书末尾。](answers.md#answers-12-modules-crates-tests)

> **小结.**
>
> - 一个包里有若干个crate。一个crate是一棵模块树。路径用`::`。
> - 项在你写`pub`之前都是私有的。`use`缩短路径。
> - `mod name;`从`name.rs`加载一个模块。
> - `cargo add`添加一个库。`Cargo.lock`锁定确切的版本。
> - `#[test]`和`assert_eq!`写出一个测试。`cargo test`把它们全部运行。
