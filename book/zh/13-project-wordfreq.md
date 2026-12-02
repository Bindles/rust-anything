<!-- i18n: source=ab0214e4 status=draft -->

# 项目：单词计数器

<div class="lede">

现在你学到的Rust已经足够做出一个真正的工具了。这一章我们来写`wordfreq`：一个命令行程序，读取一个文本文件，打印其中出现次数最多的单词。我们分小步来写，给它写测试，并用上书里几乎所有的知识。

</div>

> **你将学到什么.**
>
> - 如何把程序拆成小而可测试的部分。
> - 如何在一个程序里组合使用`HashMap`、`Vec`、闭包（closure）、`Result`和`?`。
> - 如何读取命令行参数、文件和标准输入（standard input）。
> - 如何把逻辑和输入输出分开测试。

## 我们要做什么

**终端**

``` bash
wordfreq story.txt 3
```

**输出**

``` text
   8  the
   4  fox
   3  was
```

第一个参数是文件，第二个参数是要显示多少个单词。如果不给文件，程序就从标准输入读取，所以它也能用在管道里。如果不给数量，就显示五个。

动手写代码之前，先把任务拆成几块。这是编程中最重要的习惯：

1.  **统计单词**：对一段文本计数。这一步不需要文件，所以很容易测试。
2.  **挑出前几名**：从计数结果里选出最靠前的几个。
3.  **获取文本**：从文件或标准输入得到文本。
4.  **打印**结果，并报告错误。

前两块是纯粹的逻辑：文本进，数据出。其余两块要和外部世界打交道。我们把它们分开，这样不需要任何文件就能测试逻辑。

## 第一步：统计单词

新建一个项目：

**终端**

``` bash
cargo new wordfreq
cd wordfreq
```

打开`src/main.rs`。我们需要一个函数，接收文本，返回一个映射，把每个单词对应到它出现的次数。什么算一个单词？简单起见：按空白字符切分，去掉两端的标点，并且忽略大小写。这样`The`、`the,`和`THE!`都算作`the`。

> **先预测.**
>
> 读代码之前先想一想：[第8](08-collections.md)章里的哪种集合适合「数一数每样东西出现了多少次」？当时我们用它的哪个方法做过同样的事？

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**输出**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

把循环体当成一个小故事来读：

- `raw`是一小段文本，比如`"HAT."`。它是从`text`借用来的`&str`，所以到现在还没有复制任何东西。
- `trim_matches(...)`从两端删掉字符。闭包`|c: char| !c.is_alphanumeric()`对所有不是字母也不是数字的字符返回真，比如标点（[第11](11-closures-and-iterators.md)章）。
- `.to_lowercase()`创建一个新的、拥有所有权的`String`。我们需要拥有它，因为映射要把它存起来。
- `if word.is_empty() { continue; }`跳过只由标点组成的「单词」，比如`...`。
- `*counts.entry(word).or_insert(0) += 1;`就是[第8](08-collections.md)章里的计数那一行。这里`word`被**移动**到了映射里。这一行之后它就不再归我们了（[第4](04-ownership.md)章）。

注意这个函数接收的是`&str`，不是`String`。它只读取文本，所以只是借用（[第5](05-borrowing.md)章）。调用者可以传入字面量、用`&`借用的`String`，或者`String`的一部分。

## 第二步：挑出前几名

`HashMap`没有顺序，所以我们把它变成由键值对组成的`Vec`，再对它排序。我们希望次数最多的排在最前面；次数相同时，按A到Z的顺序排列单词，这样输出每次都一样。

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**输出**

``` text
   3  b
   2  a
```

新函数是`top_n`。我们来看看它的各个部分。

- `counts: HashMap<...>`**按值**接收映射。这个函数是映射的最后一个使用者，所以它取得所有权，`into_iter()`把键值对移出来，不用复制。
- `.sort_by(|a, b| ...)`用一个闭包来排序。`b.1.cmp(&a.1)`比较次数时把`b`放在前面，这会让顺序反过来，于是次数最大的排在最前。`.then(...)`只在次数相等时才用，这时它比较单词，`a`在前，`b`在后。
- `truncate(n)`把列表截短到最多`n`项。如果本来就不到`n`项，它什么也不做。

这些键值对是元组`(String, usize)`。`.0`是单词，`.1`是次数（[第2](02-values-and-variables.md)章）。

## 第三步：测试逻辑

这两个函数都是纯函数，所以测试很容易写。我们在文件底部加一个测试模块（[第12](12-modules-crates-tests.md)章）。每个测试用一个小输入调用函数，再检查答案。

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**终端**

``` bash
cargo test
```

**输出**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

全部通过。中间那个测试最值得一看：它检查一种很容易被忘掉的情况，也就是只由标点组成的输入。以后你发现了bug，先写一个这样的测试。

## 第四步：文件、参数和错误

现在轮到外部世界了。我们要读取命令行参数，从文件或标准输入得到文本，并且礼貌地报告问题。这几件事都可能失败，所以让`main`返回`Result`，并使用`?`（[第9](09-errors.md)章）。

把`main`换成下面这个：

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

慢慢读。它用到了很多你已经认识的东西。

- `env::args()`给出命令行里各个词的迭代器。第一个是程序自己的名字，所以用`.skip(1)`把它去掉。`args.next()`取下一个，类型是`Option<String>`：用户输入了就是`Some`，没输入就是`None`。
- `match args.next() { Some(text) => text.parse()?, None => 5 }`读取可选的数量。如果用户输入的不是数字，`?`会把错误从`main`返回。如果什么也没输入，默认值是5。
- `match path { ... }`决定文本从哪里来。`fs::read_to_string(path)?`把整个文件读进一个`String`，文件不存在时由`?`来处理。没有文件时，`io::read_to_string(io::stdin())?`读取通过管道传进来的全部内容。
- `for`循环打印每一对。`{count:>4}`让次数在四列的宽度里右对齐。
- `Ok(())`的意思是：一切顺利，没有东西要返回。

在顶部加上`use`行，完整的程序就是这样：

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

`///`注释是*文档注释*：它们描述下面的那一项，工具可以把它们变成文档。

## 第五步：试一试

在项目文件夹里建一个小文本文件，名叫`story.txt`：

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

现在运行它：带数量、不带数量，再通过管道。

**终端**

``` bash
cargo run -- story.txt 3
```

**输出**

``` text
   8  the
   4  fox
   3  was
```

（`--`告诉`cargo`，后面的内容属于*你的*程序，不属于`cargo`。）

**终端**

``` bash
cargo run -- story.txt
```

**输出**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**终端**

``` bash
echo "to be or not to be" | cargo run --
```

**输出**

``` text
   2  be
   2  to
   1  not
   1  or
```

次数相同的按A到Z排序，所以`be`在`to`前面，`not`在`or`前面。这正是我们测试过的行为。

再来看看错误是什么样子：一个是数量不对，一个是文件不存在。

**终端**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**输出**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

两种情况都干净地失败了，有一条消息，退出码不是零，而且没有任何panic。这些消息不太友好，这正是一个很好的、可以自己动手做的第一个改进（见下面的*动手做*）。

## 收尾

有两个工具能让你的代码看起来和大家的一样。分享项目之前先运行它们：

**终端**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt`按标准风格格式化你的代码。`cargo clippy`是一个检查工具（linter）：它读你的代码并给出改进建议，常常还带着解释。这一章的程序运行这两个工具都不会有任何提示。

想要一个更快的程序拿去分享时，用发布构建模式来构建它：

**终端**

``` bash
cargo build --release
```

结果在`target/release/wordfreq`。你可以把这一个文件复制到另一台同类的电脑上（操作系统和CPU相同），那台电脑不需要安装Rust。

## 回顾你用到的东西

这个小程序用到了书里的很大一部分：

| 知识点                          | 出现在哪里                          | 章节 |
|---------------------------------|-------------------------------------|------|
| 函数、`if`、`for`、`continue`   | `count_words`                       | 3    |
| 用`&str`借用                    | `text`参数                          | 5    |
| 所有权和移动                    | `word`移入映射，`counts`移入`top_n` | 4    |
| 元组                            | `(String, usize)`                   | 2    |
| `HashMap`、`Vec`、`String`      | 数据                                | 8    |
| `Option`和`match`               | 命令行参数                          | 7    |
| `Result`、`?`、`Box<dyn Error>` | `main`                              | 9    |
| 闭包、排序                      | `trim_matches`、`sort_by`           | 11   |
| `mod tests`、`assert_eq!`       | 测试                                | 12   |

## 动手做

> **动手做.**
>
> 选一个或几个来做，一次做一个，每做完一个就运行测试。
>
> 1.  **更友好的错误。**如果文件打不开，就打印`could not read 'missing.txt'`，而不是原始的错误信息。（提示：对`fs::read_to_string(&path)`使用`match`，并在用`eprintln!`向标准错误打印之后调用`std::process::exit(1)`。）
> 2.  **最小长度。**加上第三个参数，表示单词的最小长度，忽略更短的单词。先写测试。
> 3.  **显示百分比。**对每个单词，同时打印它占全部单词的百分之几。你需要先算出总数。
> 4.  **最长的单词。**添加一个函数`longest_words(counts, n)`，并为它写一个测试。
> 5.  **用结构体。**把元组换成`struct WordCount { word: String, count: usize }`，并加上`#[derive(Debug, PartialEq)]`。更新测试。

## 自我检查

> **自我检查.**
>
> 1.  和`main`相比，为什么`count_words`是更适合测试的函数？
> 2.  为什么`count_words`接收`&str`而不是`String`？
> 3.  `sort_by`的闭包里，`.then(...)`起什么作用？
> 4.  `main`末尾的`Ok(())`是什么意思？
> 5.  如果用户给的文件不存在，会发生什么？由哪一行决定？
> 6.  *来自[第5](05-borrowing.md)章：*函数「借用」一个值，是什么意思？
> 7.  *来自[第4](04-ownership.md)章：*执行完`*counts.entry(word).or_insert(0) += 1;`之后，你还能使用`word`吗？为什么能或不能？
>
> [答案在本书末尾。](answers.md#answers-13-project-wordfreq)

> **小结.**
>
> - 把程序拆成纯逻辑（容易测试）和输入输出（保持轻薄）两部分。
> - 分成小步来规划，每一步之后都运行代码。
> - `main`可以返回`Result<(), Box<dyn Error>>`，这样`?`就能用来处理文件和数字。
> - 测试保护逻辑。`cargo fmt`和`cargo clippy`让代码保持整洁。
> - 现在你已经掌握了Rust的核心。附录里有实用指南、速查表、术语表和后续的学习方向。
