<!-- i18n: source=a09ed981 status=draft -->

# 集合：Vec、String和HashMap

<div class="lede">

数组的大小是固定的。真正的程序需要会增长的列表、会变化的文本，以及按名字查找的功能。标准库为此提供了三种集合（collection），它们涵盖了初学者需要的大部分内容。

</div>

> **你将学到什么.**
>
> - 如何使用`Vec<T>`，一种可增长的列表。
> - `String`究竟是怎么工作的，以及为什么不能用数字给它做索引。
> - 如何用`HashMap<K, V>`按键查找东西。
> - 所有权（ownership）和借用（borrowing）如何作用于集合里的值。

## Vec：会增长的列表

`Vec<T>`（读作「向量（vector）」）把任意数量的同一类型`T`的值一个接一个地存放起来。这些值存放在堆（heap）上，所以列表可以在程序运行时增长。

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**输出**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()`创建一个空列表，`push`在末尾添加一项。`vec![...]`宏创建一个带初始值的列表。你用`scores[0]`读取一项，下标从零开始数。

### 当下标不对时

> **先预测.**
>
> 如果你要的那一项并不存在，比如在只有三项的列表里取`v[99]`，会发生什么？

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**程序说了什么**

``` text
index out of bounds: the len is 3 but the index is 99
```

程序因为一次*panic*而停止。这是一种安全的失败方式：它带着一条信息结束程序，而不是像C里那样去读不属于你的内存。如果找不到某一项是正常情况、不是bug，就用`get`，它返回一个`Option`：

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**输出**

``` text
no item at 99
Some(2)
```

### 遍历Vec

用`for`。要读取，就用`&`借用这个列表；要修改每一项，就用`&mut`。如果你写`for x in v`而不借用，循环就会**拿走**这个列表，因为`for`会移动它所遍历的东西。

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**输出**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

在第二个循环里，`x`是一个`&mut i32`：指向那一项的引用。`*x *= 10`里的`*`意思是「`x`所指向的那个东西」。要修改数字本身，就需要它。

这里你也碰到了[第5](05-borrowing.md)章的规则。当一个循环正在读取`v`时，你不能对`v`调用`push`。循环持有一个`&`引用，所以写者必须等待。

### Vec如何增长

`Vec`会预留一些空位，这样大多数`push`都不需要新的内存。它的*长度*是它装着多少项，它的*容量*是它有多少项的空间。装满时，它会申请一块更大的内存，通常是原来的两倍，再把各项移到那里。我们实测过了（图
13）。你不需要自己管理这件事。不过值得了解，因为它解释了为什么[第5](05-borrowing.md)章里的`push`会让引用失效。

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**输出**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="图 13. 推入100个值的过程中，Vec&lt;i32&gt;的容量变化。具体的数字属于实现细节，在其他版本的Rust里可能会变。" />
<figcaption aria-hidden="true"><strong>图 13.</strong>
推入100个值的过程中，<code>Vec&lt;i32&gt;</code>的容量变化。具体的数字属于实现细节，在其他版本的Rust里可能会变。</figcaption>
</figure>

## String：会增长的文本

`String`是一个字节的`Vec`，而且已知这些字节是合法的文本。所以它们的行为很相似。你可以创建一个，往里添加内容，也可以拼接字符串：

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**输出**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

看看`a + "-" + &b`。`+`按值接收`a`，所以`a`被移动了，不能再用。右边是借用的文本。`format!`宏是更省事的办法：它的用法和`println!`一样，返回一个新的`String`，而且不会移动任何东西。

### 为什么不能给String做索引

你在别的语言里大概试过`s[0]`。Rust说不行。

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**编译器说了什么**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

原因在于Unicode。文本以UTF-8存储，其中一个字符可能占一到四个字节。第0个字节可能只是某个字符的一半。数一数`"héllo"`的字节数和字符数：

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**输出**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()`数的是**字节**。`é`占两个。要逐个字符地遍历，就用`.chars()`（一个带重音的字母如果分成两部分来写，会算作两个字符）；只有在你确定字节位置的时候，才用范围来切片（`&s[0..2]`）。把一个字符从中间切开的切片会panic。这里严格一点，能避免一大类文本bug。

## HashMap：按键查找

`HashMap<K, V>`存放成对的数据：类型为`K`的键和类型为`V`的值。你用键来要值，很快就能找到。其他语言管它叫字典、映射（map）或对象。

它不在预导入（prelude）里，所以要用`use`把它引入：

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**输出**

``` text
Some(36)
None
2
Some(37)
```

`get`返回一个`Option`，因为键可能不存在。插入一个已有的键会替换它的值。这里的键是拥有所有权的`String`，所以`insert`会拿走它们：映射成了它们的所有者。

### 用entry计数

一个很常见的任务是「给这个键的计数加一，如果它是新的，就从零开始」。`entry`方法一行就能搞定：

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**输出**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

把关键的那一行拆开来读。`counts.entry(word)`查找这个键。`.or_insert(0)`在它是新键时放进一个`0`，不管新旧，都会返回指向这个值的可变引用。然后`*`和`+= 1`就把它加一。

> **当心.**
>
> `HashMap`**没有固定的顺序**。如果你用循环把它打印出来，每次运行的顺序可能不同。只要顺序重要，就像示例那样，先把各项收集到一个`Vec`里再排序。

> **来自其他语言？.**
>
> - **Python：**`Vec`就是`list`，`HashMap`就是`dict`。Python的`dict`会记住插入顺序，而Rust的`HashMap`不会。排过序的`Vec`就像`sorted(d.items())`。
> - **JavaScript：**`Vec`就是`Array`，`HashMap`就是`Map`。Rust的列表只能装一种类型。
> - **Java和C#：**`Vec<T>`就是`ArrayList<T>`/`List<T>`，`HashMap<K, V>`就是`HashMap`/`Dictionary`。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序从一个列表里留下高于50的分数，并打印有多少个。请把这些行排好顺序。
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## 试一试

> **试一试.**
>
> 1.  加一行，弹出`scores`的最后一项：`let last = scores.pop();`。`last`是什么类型？
> 2.  在计数的例子里，改为数一个单词里的**字母**，而不是数单词。用`.chars()`。
> 3.  对一个`String`试试`let c = s.chars().nth(0);`。它返回什么？
> 4.  把`v.push(4)`放进`for x in &v`循环里，读一读错误信息。

## 动手做

> **动手做.**
>
> 写一个程序，存一个「姓名到电话号码」的映射，添加三个条目，然后查找两个名字，一个存在，一个不存在。对不存在的那个，用`match`打印`not found`。
>
> 延伸：写`fn longest(words: &[String]) -> Option<&String>`，返回最长的单词；如果列表为空，就返回`None`。

## 自我检查

> **自我检查.**
>
> 1.  `Vec::get(i)`返回什么？它和`v[i]`有什么不同？
> 2.  为什么`for x in v`会让你在循环之后不能再用`v`？要保留`v`，该怎么写？
> 3.  为什么Rust不允许`my_string[0]`？
> 4.  `*counts.entry(word).or_insert(0) += 1;`做了什么？
> 5.  为什么在打印`HashMap`之前应该先排序？
> 6.  *来自[第7](07-enums-and-match.md)章：*`Option<T>`的两个变体是什么？
> 7.  *来自[第5](05-borrowing.md)章：*为什么当你持有指向`Vec`某一项的引用时，不能对它`push`？
>
> [答案在本书末尾。](answers.md#answers-08-collections)

> **小结.**
>
> - `Vec<T>`是可增长的列表。找不到某一项属于正常情况时，用`get`。
> - `String`是以UTF-8存储的可增长文本。你不能用数字给它做索引，但可以遍历它的`chars()`。
> - `HashMap<K, V>`按键查找值。计数或分组时，用`entry(...).or_insert(...)`。
> - 集合拥有它们的各项。想读取或修改而不拿走它们，就借用（`&`、`&mut`）。
