<!-- i18n: source=d013b583 status=draft -->

# 术语表

<div class="lede">

本书用到的词的简短定义，按英文术语的字母顺序排列。数字告诉你去哪一章读更多内容。

</div>

| 术语                                | 含义                                                                               | 章                                    |
|-------------------------------------|------------------------------------------------------------------------------------|---------------------------------------|
| **分支（Arm）**                     | `match`的一行：一个模式、`=>`和一个表达式。                                        | [7](07-enums-and-match.md)            |
| **数组（Array）**                   | 大小固定、元素类型相同的值的列表：`[1, 2, 3]`。                                    | [2](02-values-and-variables.md)       |
| **关联函数（Associated function）** | `impl`块里没有`self`的函数，用`::`调用，比如`String::from`。                       | [6](06-structs-and-methods.md)        |
| **借用（Borrow）**                  | 通过引用使用一个值，而不拥有它。                                                   | [5](05-borrowing.md)                  |
| **Cargo**                           | Rust的构建工具、包管理器和测试运行器。                                             | [1](01-hello-cargo.md)                |
| **克隆（Clone）**                   | 用`.clone()`做出一个值完整、独立的副本。                                           | [4](04-ownership.md)                  |
| **闭包（Closure）**                 | 一种没有名字的小函数，写作`\|x\| x + 1`，可以使用它周围的变量。                      | [11](11-closures-and-iterators.md)    |
| **编译器（Compiler）**              | 检查你的代码并把它变成程序的程序（`rustc`）。                                      | [1](01-hello-cargo.md)                |
| **复制（Copy）**                    | 一种被复制而不是被移动的类型，比如整数。                                           | [4](04-ownership.md)                  |
| **crate**                           | 编译的单位：一个程序或一个库。                                                     | [12](12-modules-crates-tests.md)      |
| **派生（Derive）**                  | `#[derive(...)]`：让编译器替你写好一个常见的特征。                                 | 6、10                                 |
| **丢弃（Drop）**                    | 当所有者离开作用域时，清理这个值并释放它的内存。                                   | [4](04-ownership.md)                  |
| **枚举（Enum）**                    | 取值为若干变体之一的类型。                                                         | [7](07-enums-and-match.md)            |
| **表达式（Expression）**            | 算出一个值的代码，比如`a + b`。                                                    | [3](03-functions-and-control-flow.md) |
| **泛型（Generic）**                 | 对许多类型都适用的代码，用类型参数（比如`T`）来实现。                              | [10](10-traits-and-generics.md)       |
| **堆（Heap）**                      | 内存区域，存放事先不知道大小的数据。                                               | [4](04-ownership.md)                  |
| **不可变（Immutable）**             | 不能被改变。变量是不可变的，除非标上`mut`。                                        | [2](02-values-and-variables.md)       |
| **迭代器（Iterator）**              | 一次给出一个元素的东西。                                                           | [11](11-closures-and-iterators.md)    |
| **生命周期（Lifetime）**            | 引用保持有效的时间有多长。像`'a`这样的标签，把传入函数的引用和传出的引用联系起来。 | [10](10-traits-and-generics.md)       |
| **宏（Macro）**                     | 写代码的代码。类似函数的宏以`!`结尾，比如`println!`。                              | [1](01-hello-cargo.md)                |
| **方法（Method）**                  | 属于某个类型、用点号调用的函数。                                                   | [6](06-structs-and-methods.md)        |
| **模块（Module）**                  | crate里一组有名字的代码。                                                          | [12](12-modules-crates-tests.md)      |
| **移动（Move）**                    | 把所有权从一个变量交给另一个变量。旧变量不能再用。                                 | [4](04-ownership.md)                  |
| **可变（Mutable）**                 | 可以被改变。用`mut`标记。                                                          | [2](02-values-and-variables.md)       |
| **Option**                          | 取值为`Some(value)`或`None`的枚举。Rust用它来代替`null`。                          | [7](07-enums-and-match.md)            |
| **所有者（Owner）**                 | 唯一负责某个值、并负责丢弃它的变量。                                               | [4](04-ownership.md)                  |
| **包（Package）**                   | `cargo new`做出来的东西：一个带有`Cargo.toml`的文件夹。                            | [12](12-modules-crates-tests.md)      |
| **panic**                           | 让程序停下来的崩溃，用来应对bug。                                                  | 8、9                                  |
| **模式（Pattern）**                 | 在`match`、`if let`和`let`里，用来和值比较的一种形状。                             | [7](07-enums-and-match.md)            |
| **引用（Reference）**               | 一个地址，让你不拥有某个值也能访问它。写作`&x`。                                   | [5](05-borrowing.md)                  |
| **Result**                          | 取值为`Ok(value)`或`Err(error)`的枚举。                                            | [9](09-errors.md)                     |
| **作用域（Scope）**                 | 变量存在的那部分代码，一直到结尾的`}`。                                            | [4](04-ownership.md)                  |
| **遮蔽（Shadowing）**               | 用旧变量的名字创建一个新变量。                                                     | [2](02-values-and-variables.md)       |
| **切片（Slice）**                   | 指向列表或文本的一部分的引用：`&s[0..3]`。                                         | [5](05-borrowing.md)                  |
| **栈（Stack）**                     | 快速的内存区域，存放大小固定的数据和函数调用。                                     | [4](04-ownership.md)                  |
| **语句（Statement）**               | 做某件事但不产生值的代码，比如`let x = 5;`。                                       | [3](03-functions-and-control-flow.md) |
| **String**                          | 你拥有的、可以增长的文本。                                                         | [8](08-collections.md)                |
| **`&str`（字符串切片）**            | 借用来的一段文本。字符串字面量就是这种类型。                                       | [5](05-borrowing.md)                  |
| **结构体（Struct）**                | 把若干有名字的字段组合在一起的类型。                                               | [6](06-structs-and-methods.md)        |
| **特征（Trait）**                   | 一个类型承诺具有的一组方法。                                                       | [10](10-traits-and-generics.md)       |
| **特征约束（Trait bound）**         | 对泛型类型的一个条件，比如`T: PartialOrd`。                                        | [10](10-traits-and-generics.md)       |
| **元组（Tuple）**                   | 大小固定的一组值，其中的值可以是不同的类型。                                       | [2](02-values-and-variables.md)       |
| **类型推断（Type inference）**      | 编译器替你推断出类型。                                                             | [2](02-values-and-variables.md)       |
| **变体（Variant）**                 | 枚举的其中一个选项。                                                               | [7](07-enums-and-match.md)            |
| **Vec**                             | 堆上可以增长的列表。                                                               | [8](08-collections.md)                |
