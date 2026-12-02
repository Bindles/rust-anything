<!-- i18n: source=73d54996 status=draft -->

# 闭包与迭代器

<div class="lede">

带计数器的循环和`if`都行得通，但许多Rust程序员更喜欢一种更简短的风格：一步一步地描述应该对一个列表做什么，然后让Rust去做循环。这种风格用到两个概念：叫作闭包（closure）的无名小函数，以及迭代器（iterator）。

</div>

> **你将学到什么.**
>
> - 什么是闭包，它如何使用周围的变量。
> - 什么是迭代器，`map`、`filter`、`sum`和`collect`如何配合在一起。
> - 为什么迭代器的代码是惰性的（lazy）。
> - `iter()`、`iter_mut()`和`into_iter()`的区别。

## 闭包

**闭包**是写在其他代码中间的小函数，没有名字。它的参数放在竖线`| |`之间，后面跟着函数体。

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**输出**

``` text
5
42
```

类型可以省略，因为Rust会根据闭包的使用方式推断出来。超过一行时，就像函数一样，用大括号。

闭包还可以**使用它周围的变量**。普通函数做不到。

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**输出**

``` text
15
30
```

闭包通过借用来*捕获*（capture）`factor`，所以通常的规则依然适用：闭包存在期间，`factor`不能被修改。如果你需要闭包取得所有权，就在竖线前面加上`move`这个词。你主要在启动线程时才需要它，所以我们留到以后再讲。

闭包通常被传给其他函数，那些函数需要你提供一点行为。最有名的就是下一节里的迭代器方法。

## 迭代器

**迭代器**是一个一次给你一个元素的东西。你已经在`for x in &v`里用过一个了。`for`循环不断向迭代器要下一个元素，直到没有为止。

迭代器有许多有用的方法。下面是Rust里最常见的模式，一条*流水线*（pipeline）：从一些元素开始，一步步地改变它们，最后把结果收集起来（图
15）。

<figure>
<img src="figures/iterator.svg"
alt="图 15. 迭代器流水线。每一步只做一件小事。直到collect来要结果，才会运行任何东西。" />
<figcaption aria-hidden="true"><strong>图 15.</strong>
迭代器流水线。每一步只做一件小事。直到collect来要结果，才会运行任何东西。</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**输出**

``` text
[20, 40, 60]
```

像读一句话一样从上往下读：*取出这些数字，留下偶数，把每个乘以十，收集成一个列表。*

- `.iter()`开始一个**借用**每个元素的迭代器（所以每个`n`都是`&i32`）。
- `.filter(|n| ...)`保留闭包返回`true`的元素。这里的`n`是`&&i32`。`*n`去掉一个`&`，而Rust仍然可以对`&i32`使用`%`。要得到纯粹的数字，就写`**n`，就像下一个例子那样。
- `.map(|n| n * 10)`把每个元素变成别的东西。
- `.collect()`把结果收集到一个新的集合里。类型标注`Vec<i32>`告诉它要收集成哪一种。

你会一直用到的其他方法：

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**输出**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum`把所有元素加起来。`count`计数。`find`给出第一个匹配的元素，结果是`Option`，因为可能一个也没有。`any`和`all`回答是或否的问题。`enumerate`把每个元素和它的位置配成一对，`zip`让两个列表并排前进。`take(2)`在取了两个元素之后就停止。

### 迭代器是惰性的

`map`和`filter`这样的方法，在你调用它们时并不做任何工作。它们只是制定一份*计划*。只有当某个东西来要结果时，比如`collect`、`sum`或`for`循环，工作才会发生。

> **先预测.**
>
> 这个程序创建了一个内部带有`println!`的迭代器，然后打印「before
> collect」，接着收集结果。这些行以什么顺序出现？

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**输出**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

在`collect`之前，什么也没有被访问。惰性是好事：流水线对数据只走一遍，步骤之间不产生临时列表，所以在发布构建里，它通常和你手写的循环跑得差不多快。

## 开始迭代器的三种方式

迭代器如何对待元素，对所有权很重要。常见的开头有三种：

| 方法                                      | 它给你什么                     | 之后的列表 |
|-------------------------------------------|--------------------------------|------------|
| `.iter()`                                 | `&T`：对每个元素的借用         | 仍然是你的 |
| `.iter_mut()`                             | `&mut T`：对每个元素的可变借用 | 仍然是你的 |
| 对一个拥有所有权的`Vec`调用`.into_iter()` | `T`：元素本身                  | **用光了** |

（对一个*被借用*的列表调用`.into_iter()`，就像`for x in &v`那样，给出的是`&T`，并且不动这个列表。）除非你有理由不这样做，否则就用`.iter()`。`into_iter()`用在你想把元素取出来的时候，比如把一些`String`移到一个新列表里。在它之后，旧列表就没有了，这和你在[第4](04-ownership.md)章学到的移动是同一回事：

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**编译器说了什么**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

编译器甚至用提示*moved due to this method
call*点出了罪魁祸首。修复办法是改用`.iter()`和`.map(|n| n.to_uppercase())`，这样只会借用每个名字。

## 用闭包排序

排序是使用闭包的好地方：

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**输出**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key`按闭包算出的值来排序。键相同的元素保持它们原来的先后顺序（所以`kiwi`仍然排在`pear`前面）。`sort_by`给你两个元素去比较，而`b.cmp(a)`把顺序反过来。

> **来自其他语言？.**
>
> - **Python：**`filter(...).map(...)`像生成器流水线或列表推导式：`[n * 10 for n in numbers if n % 2 == 0]`。
> - **JavaScript：**`.iter().filter().map().collect()`就是`array.filter().map()`。区别在于：在Rust里它是惰性的，不产生临时数组。
> - **Java：**它是`Stream` API。**C#：**它是LINQ。**C++：**它是ranges。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序把每个数字平方，并打印总和。把这些行排好顺序。
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## 试一试

> **试一试.**
>
> 1.  把第一条流水线里的过滤条件改成保留大于3的数字。
> 2.  用`.map(|w| w.len())`，把一个单词列表变成它们的长度列表。
> 3.  对一个列表使用`.iter().max()`和`.iter().min()`。它们返回什么类型？为什么？
> 4.  把前面某一章里的一个`for`循环改写成迭代器流水线。

## 动手做

> **动手做.**
>
> 给定`let text = "the quick brown fox jumps over the lazy dog";`，写一个程序，打印出：
>
> 1.  有多少个单词的字母数超过3个，
> 2.  最长的单词，使用`.split_whitespace().max_by_key(|w| w.len())`，
> 3.  由这些单词的大写形式组成的`Vec<String>`。

## 自我检查

> **自我检查.**
>
> 1.  `|a, b| a + b`是什么意思？
> 2.  为什么闭包可以使用定义在它外面的变量，而函数不行？
> 3.  对迭代器来说，*惰性*是什么意思？工作在什么时候发生？
> 4.  对于`Vec<String>`，`.iter()`和`.into_iter()`有什么区别？
> 5.  `.collect()`需要知道什么，你怎么告诉它？
> 6.  *来自[第9](09-errors.md)章：*对一个`Err`使用`?`会怎样？
> 7.  *来自[第8](08-collections.md)章：*`get`返回什么？
>
> [答案在本书末尾。](answers.md#answers-11-closures-and-iterators)

> **小结.**
>
> - 闭包是一个无名的小函数：`|x| x * 2`。它可以使用周围的变量。
> - 迭代器流水线以`.iter()`开始，用`map`和`filter`改变元素，以`collect`、`sum`或类似的方法收尾。
> - 迭代器是惰性的：只走一遍，没有临时列表，在发布构建里通常和手写的循环一样快。
> - `.iter()`借用，`.iter_mut()`可变地借用，`.into_iter()`取走元素并用光列表。
