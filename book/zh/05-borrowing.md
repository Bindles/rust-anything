<!-- i18n: source=e6fe90b8 status=draft -->

# 引用与借用

<div class="lede">

上一章以一个问题收尾：把值交给函数，就意味着失去它。解决办法是让函数*借用*（borrow）这个值。借用只有一条简单的规则，而你会看到的大多数借用错误，都是因为违反了它。

</div>

> **你将学到什么.**
>
> - `&`如何让代码查看一个值而不拥有它。
> - `&mut`如何让代码修改被借用的值，以及为什么同一时刻只能存在一个。
> - 规则：多个读者（`&`），或者一个写者（`&mut`），绝不同时存在。
> - 什么是切片（slice），以及为什么`&str`是文本参数的正确类型。

## 借用：看一看，不拿走

**引用**（reference）是一个地址，沿着它你可以找到别人拥有的值。你用`&`创建引用。创建引用就叫**借用**：就像从图书馆借书，你可以使用它，而且必须归还。你并不拥有它。

把这个程序和[第4](04-ownership.md)章末尾那个笨拙的程序比一比：

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**输出**

``` text
'Ada Lovelace' has 12 bytes
```

两个小小的记号完成了全部工作。调用中的`&name`把`name`*借给*了函数。签名里的`s: &String`说明这个参数是一个指向`String`的引用。`length`结束时，`s`离开作用域，但它并不拥有这段文本，所以什么也不会被丢弃。调用之后，`main`仍然拥有`name`，可以把它打印出来。

*借用*这个词很准确。所有者自始至终都是所有者。

## 修改被借用的值

> **先预测.**
>
> 这个函数想给被借用的字符串加一个感叹号。它能编译吗？

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**编译器说了什么**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

普通的`&`引用是只读的，就像变量除非你写上`mut`，否则就是固定不变的。要修改被借用的值，你需要一个**可变引用**（mutable
reference），也就是`&mut`。变量、调用和参数都必须写明这一点：

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**输出**

``` text
hi!!
```

有三个地方写了`mut`：变量（`let mut s`）、调用（`&mut s`）和参数（`&mut String`）。这是有意为之。读代码的人只看调用，就能知道`s`可能会被改变。

## 规则：多个读者，或者一个写者

下面这条规则让Rust的引用变得安全。在任何时刻，你可以拥有：

- **任意数量的`&`引用**（读者），**或者**
- **恰好一个`&mut`引用**（写者），

但绝不会两者同时存在。

这和公告栏是同一个道理。许多人可以一起看它。而当有人正在给它重新刷漆时，其他人既不该看它，也不该去涂它，因为他们看到的会是一团糟。Rust在程序编译时检查这条规则，所以它在运行时不会有任何开销。

我们来打破它。（图 10先展示了这个想法。）

<figure>
<img src="figures/borrow-timeline.svg"
alt="图 10. 逐行看你能对v做什么。引用first存在期间（示例的第二行和第三行），v可以被读取，但不能被修改。first最后一次使用之后，v又可以完全自由地使用了。" />
<figcaption aria-hidden="true"><strong>图 10.</strong>
逐行看你能对v做什么。引用first存在期间（示例的第二行和第三行），v可以被读取，但不能被修改。first最后一次使用之后，v又可以完全自由地使用了。</figcaption>
</figure>

> **先预测.**
>
> `first`是指向`v`第一个元素的引用。然后`v`被修改，然后`first`被打印。它能编译吗？如果你认为不能，编译器会怪哪一行？

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**编译器说了什么**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

为什么这很危险？`push`可能需要更多空间，所以它可能把所有数字搬到内存中的新位置，并释放旧位置。那样`first`就会指向已经释放的内存。在C或C++里，这段代码可以编译，有时会崩溃。在Rust里，它根本构建不出来。

这个错误又用三行讲了一个故事：读者是在哪里创建的（第3行），写者想在哪里开始（第4行），以及读者在哪里**再次被使用**（第5行）。最后这一行最重要。借用从创建的地方开始，持续到它的**最后一次使用**，而不是到代码块结束。把`println!`移到`push`上面，程序就能编译了：

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**输出**

``` text
1
[1, 2, 3, 4]
```

同时有两个写者，违反的是同一条规则：

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**编译器说了什么**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **要记住的图景.**
>
> **把每个变量想象成拥有一些权限**。一个拥有值、且带`mut`的变量，具有*读*、*写*和*拥有*三种权限。只要指向它的`&`引用还存活，它就失去写的权限，也失去把值交出去（移动或丢弃它）的权限。只要`&mut`引用还存活，它就失去一切权限，直到那个引用用完为止。引用的最后一次使用过去之后，权限就回来了。
>
> 这种思考方式来自布朗大学的一项研究：读了以权限来讲解所有权的那一章的人，在所有权测验中的得分高于读原始章节的人（Crichton、Gray和Krishnamurthi，2023）。我们在上面的图里也是这样使用它的。

> **来自其他语言？.**
>
> - **C和C++**：Rust的引用就像指针或C++的引用，不同之处在于它始终有效，而且编译器会检查上面的规则。它能防止的错误有迭代器失效、释放后使用和数据竞争。
> - **Python、JavaScript、Java**：在这些语言里，每个对象变量本来就是引用，任何人都可以随时修改这个对象。Rust要求你说明谁可以修改什么，并加以检查。

## 引用不能比它的所有者活得更久

还有一项保证。引用绝不能指向已经被丢弃的东西。

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**编译器说了什么**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x`只存在于内层花括号里。代码块结束时，`x`被丢弃。那样`r`就会指向一片虚无。Rust拒绝这个程序。在C里，它能编译，会打印出乱码，或者崩溃。

## 切片：通向数据的一扇窗

**切片**是指向序列一部分的引用。它保存一个指向起点的指针和一个长度，并且不拥有任何东西。

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**输出**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]`的意思是「从第0个字节开始，到第5个字节之前（不含第5个）」。`hello`的类型是`&str`：*一段被借用的文本*。`middle`的类型是`&[i32]`：*`i32`数组中被借用的一段*。

切片能修复一个真实存在的错误。下面这个函数通过返回第一个空格的**位置**来找出第一个单词：

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**输出**

``` text
end = 5, but s is now ""
```

程序能编译，但它是错的。`end`是一个与`s`没有任何联系的数字，所以`s`被清空后它仍然是`5`。用它去切`s`，程序会panic，因为`5`超出了空字符串的末尾。编译器无法知道这个`5`是属于`s`的。改为返回一个切片：

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**编译器说了什么**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

现在，前面那条规则抓住了这个错误。`word`是`s`的读者，`clear`是写者，而这个读者之后还要被使用。一个原本悄无声息的错误，现在成了编译错误，并且带着一条告诉你原因的消息。

（在这个函数里，`&s[..i]`的意思是「从开头到`i`之前」。返回类型`&str`与参数之间有一个隐藏的联系：结果是从`s`借来的。在这样简单的情况下，编译器会自己补上这层联系。我们在[附录D](a4-next-steps.md)里会说得更多。）

### 文本参数请使用`&str`

字符串字面量，比如`"hello"`，类型是`&str`：它们是指向程序自身的切片。它们的完整类型是`&'static str`，其中`'static`表示这段文本和程序活得一样久。接受`&str`的函数可以接受字面量、`String`的一部分，以及用`&`借用的整个`String`：

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**输出**

``` text
LITERAL
RUST
RU
```

所以，对于你只读取的参数，请优先使用`&str`而不是`&String`，优先使用`&[T]`而不是`&Vec<T>`。你的函数能在更多地方使用，而且不需要付出任何代价。

## 把这些行排好顺序

> **把这些行排好顺序.**
>
> 这个程序把一个`String`借给一个在末尾添加单词的函数，然后把它打印出来。请把这些行排好顺序。
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## 试一试

> **试一试.**
>
> 1.  在`first`和`push`的示例里，把`v.push(4)`移到`let first = &v[0];`上面。它能编译吗？为什么？
> 2.  同时对同一个`String`创建两个`&`引用，并把两个都打印出来。这样可行。为什么它没有违反规则？
> 3.  对同一个值创建一个`&`和一个`&mut`，然后同时使用它们。读一读错误。
> 4.  把一个数组的切片传给一个参数为`numbers: &[i32]`的函数。

## 动手做

> **动手做.**
>
> 写一个`fn longest_word(text: &str) -> &str`，它返回文本中最长的单词。用`text.split_whitespace()`遍历各个单词。然后分别对一个字面量和一个`String`调用它。
>
> 再写一个`fn make_loud(s: &mut String)`，它就地把文本变成大写。（使用`*s = s.to_uppercase();`。这里的`*`表示「`s`所指向的值」。）

## 自我检查

> **自我检查.**
>
> 1.  `&`和`&mut`有什么区别？
> 2.  用一句话说出借用规则。
> 3.  为什么`let first = &v[0]; v.push(4); println!("{first}");`是一个错误？
> 4.  `"hello"`的类型是什么？
> 5.  为什么`fn count(text: &str)`比`fn count(text: &String)`更好？
> 6.  *来自[第4](04-ownership.md)章*：在`let b = a;`之后，如果`a`是一个`String`，为什么不能打印`a`？
> 7.  *来自[第3](03-functions-and-control-flow.md)章*：如果一个函数的最后一行是`x + 1;`，它返回什么？
>
> [答案在本书末尾。](answers.md#answers-05-borrowing)

> **小结.**
>
> - `&x`借用但不拥有。`&mut x`借用，并且有权修改。
> - 多个读者，或者一个写者，绝不同时存在。借用持续到它的最后一次使用。
> - 引用永远不能比它所指向的值活得更久。
> - 切片（`&str`、`&[T]`）是通向一段序列的、被借用的窗口。
> - **要记住的图景**：每个变量都有权限（读、写、拥有），借用会拿走其中一部分，直到借用结束。
