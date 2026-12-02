<!-- i18n: source=ab0214e4 status=draft -->

# プロジェクト：単語カウンター

<div class="lede">

ここまでで、本物のツールを作れるだけのRustを学びました。この章では`wordfreq`を書きます。テキストファイルを読み込んで、よく出てくる単語を表示するコマンドラインプログラムです。小さなステップに分けて作り、テストもして、本書のほぼすべての考え方を使います。

</div>

> **この章で学ぶこと.**
>
> - プログラムを、テストしやすい小さな部品に分けて計画する方法。
> - `HashMap`、`Vec`、クロージャ（closure）、`Result`、`?`を1つのプログラムで組み合わせる方法。
> - コマンドライン引数、ファイル、標準入力を読み取る方法。
> - ロジックを、入力や出力とは別にテストする方法。

## 作るもの

**ターミナル**

``` bash
wordfreq story.txt 3
```

**出力**

``` text
   8  the
   4  fox
   3  was
```

1番目の引数はファイル、2番目の引数は表示する単語の数です。ファイルを指定しなければ、プログラムは標準入力から読み込むので、パイプラインでも使えます。数を指定しなければ、5個を表示します。

コードを書く前に、仕事を部品に分けましょう。これはプログラミングでいちばん大切な習慣です。

1.  テキストの**単語を数えます**。ファイルは要らないので、テストしやすい部分です。
2.  集計結果から**上位の数個を選びます**。
3.  ファイルまたは標準入力から**テキストを受け取ります**。
4.  結果を**表示し**、エラーを報告します。

最初の2つは純粋なロジックで、テキストを入れるとデータが出てきます。残りは外の世界に触れる部分です。この2つを分けておけば、ファイルがなくてもロジックをテストできます。

## ステップ1：単語を数える

プロジェクトを作ります。

**ターミナル**

``` bash
cargo new wordfreq
cd wordfreq
```

`src/main.rs`を開きます。テキストを受け取り、単語ごとの出現回数を表すマップを返す関数が必要です。何を単語と数えるのでしょうか。単純にしましょう。空白で区切り、両端の句読点を取り除き、大文字と小文字は区別しません。こうすると、`The`も`the,`も`THE!`も、すべて`the`になります。

> **まず予想しましょう.**
>
> コードを読む前に考えてみましょう。「それぞれが何回出てくるかを数える」のに向いているのは、[第8](08-collections.md)章のどのコレクション（collection）でしょうか。同じ作業で使ったのは、そのコレクションのどのメソッドでしたか。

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

**出力**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

ループの本体を、1つの物語として読んでみましょう。

- `raw`は`"HAT."`のようなテキストの断片です。`text`から借りた`&str`なので、まだ何もコピーされていません。
- `trim_matches(...)`は、両端から文字を取り除きます。クロージャ`|c: char| !c.is_alphanumeric()`は、句読点のように、文字でも数字でもない文字に対して真になります（[第11](11-closures-and-iterators.md)章）。
- `.to_lowercase()`は、所有された新しい`String`を作ります。マップがそれを保存するので、所有しておく必要があります。
- `if word.is_empty() { continue; }`は、`...`のように句読点だけでできた「単語」を読み飛ばします。
- `*counts.entry(word).or_insert(0) += 1;`は、[第8](08-collections.md)章で見た数える行です。ここで`word`はマップに**ムーブ**されます。この行のあとでは、`word`はもう私たちのものではありません（[第4](04-ownership.md)章）。

関数が`String`ではなく`&str`を受け取っていることに注目してください。関数はテキストを読むだけなので、借用します（[第5](05-borrowing.md)章）。呼び出し元は、リテラルでも、`&`で借りた`String`でも、その一部でも渡せます。

## ステップ2：上位の数個を選ぶ

`HashMap`には順序がないので、組（ペア）の`Vec`に変えて、それを並べ替えます。出現回数が多いものを先にし、回数が同じ場合は単語をA〜Zの順にして、出力がいつも同じになるようにします。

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

**出力**

``` text
   3  b
   2  a
```

新しい関数は`top_n`です。部分ごとに見ていきましょう。

- `counts: HashMap<...>`は、マップを**値で**受け取ります。この関数はマップの最後の利用者なので、所有権を受け取ります。そして`into_iter()`は、組をコピーせずに外へ取り出します。
- `.sort_by(|a, b| ...)`は、クロージャを使って並べ替えます。`b.1.cmp(&a.1)`は`b`を先にして回数を比べるので順序が逆になり、回数がいちばん多いものが先頭に来ます。`.then(...)`は回数が等しいときだけ使われ、そのときは単語を、`a`を先にして比べます。
- `truncate(n)`は、リストを最大`n`個に切り詰めます。それより少なければ、何もしません。

組は`(String, usize)`のタプルです。`.0`が単語、`.1`が回数です（[第2](02-values-and-variables.md)章）。

## ステップ3：ロジックをテストする

2つの関数はどちらも純粋なので、テストが簡単です。下にテストモジュールを追加します（[第12](12-modules-crates-tests.md)章）。各テストは、小さな入力で関数を呼び、答えを確かめます。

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

**ターミナル**

``` bash
cargo test
```

**出力**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

すべて緑です。真ん中のテストが、いちばん面白いテストです。うっかり忘れやすい場合、つまり句読点だけでできた入力を確かめているからです。あとでバグを見つけたときは、まずこのようなテストを追加しましょう。

## ステップ4：ファイル、引数、エラー

いよいよ外の世界です。コマンドライン引数を読み取り、ファイルか標準入力からテキストを受け取り、問題が起きたら丁寧に知らせる必要があります。どれも失敗する可能性があるので、`main`から`Result`を返し、`?`を使います（[第9](09-errors.md)章）。

`main`を、次のものに置き換えます。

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

ゆっくり読みましょう。すでに知っていることがたくさん使われています。

- `env::args()`は、コマンドラインの語を順に返すイテレータ（iterator）です。最初の語はプログラム自身の名前なので、`.skip(1)`で捨てます。`args.next()`は次の語を`Option<String>`として取り出します。ユーザーが入力していれば`Some`、していなければ`None`です。
- `match args.next() { Some(text) => text.parse()?, None => 5 }`は、省略できる個数の引数を読みます。ユーザーが数でないものを入力すると、`?`が`main`からエラーを返します。何も入力しなければ、デフォルト値は5です。
- `match path { ... }`は、テキストの取得元を選びます。`fs::read_to_string(path)?`はファイル全体を`String`に読み込み、`?`がファイルが見つからない場合を処理します。ファイルが指定されていなければ、`io::read_to_string(io::stdin())?`が、パイプで渡されたすべてを読み込みます。
- `for`ループは、各組を表示します。`{count:>4}`は、回数を4桁の幅で右寄せにします。
- `Ok(())`は「すべてうまくいった。返すものは何もない」という意味です。

先頭に`use`の行を追加すると、プログラム全体は次のようになります。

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

`///`のコメントは*ドキュメントコメント*（doc
comment）です。すぐ下の項目を説明するもので、ツールがこれをドキュメントに変換できます。

## ステップ5：動かしてみる

プロジェクトのフォルダーに、`story.txt`という小さなテキストファイルを作ります。

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

数を指定して、指定しないで、そしてパイプ経由で、実行してみましょう。

**ターミナル**

``` bash
cargo run -- story.txt 3
```

**出力**

``` text
   8  the
   4  fox
   3  was
```

（`--`は、そのあとに続くものが`cargo`ではなく*あなたの*プログラムのためのものだと、`cargo`に伝えます。）

**ターミナル**

``` bash
cargo run -- story.txt
```

**出力**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**ターミナル**

``` bash
echo "to be or not to be" | cargo run --
```

**出力**

``` text
   2  be
   2  to
   1  not
   1  or
```

同じ回数のものはA〜Zの順に並ぶので、`be`は`to`の前に、`not`は`or`の前に来ます。これは、テストで確かめた動作です。

次は、エラーがどう見えるかを確かめましょう。回数が不正な場合と、ファイルがない場合です。

**ターミナル**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**出力**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

どちらもメッセージと0以外の終了コードを出してきれいに失敗し、パニック（panic）は起きません。メッセージはあまり親切ではないので、自分で最初に改良するのにちょうどよい題材です（下の「作ってみましょう」を見てください）。

## 仕上げ

2つのツールを使うと、あなたのコードがほかの人のコードと同じ見た目になります。プロジェクトを公開する前に実行しましょう。

**ターミナル**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt`は、コードを標準の形に整えます。`cargo clippy`はリンターです。コードを読んで改善案を示し、理由も説明してくれることがよくあります。この章のプログラムは、どちらもメッセージなしで通ります。

ほかの人に渡す、より速いプログラムが欲しいときは、リリースモードでビルドします。

**ターミナル**

``` bash
cargo build --release
```

できあがったものは`target/release/wordfreq`にあります。このファイル1つを、同じ種類のコンピューター（同じオペレーティングシステムと同じCPU）にコピーすれば、Rustがインストールされていなくても動きます。

## 使ったものを振り返る

この小さなプログラムで、本書の大部分を使いました。

| 考え方                          | 登場した場所                                | 章  |
|---------------------------------|---------------------------------------------|-----|
| 関数、`if`、`for`、`continue`   | `count_words`                               | 3   |
| `&str`による借用                | `text`引数                                  | 5   |
| 所有権とムーブ                  | `word`がマップへ、`counts`が`top_n`へムーブ | 4   |
| タプル                          | `(String, usize)`                           | 2   |
| `HashMap`、`Vec`、`String`      | データ                                      | 8   |
| `Option`と`match`               | 引数                                        | 7   |
| `Result`、`?`、`Box<dyn Error>` | `main`                                      | 9   |
| クロージャ、並べ替え            | `trim_matches`、`sort_by`                   | 11  |
| `mod tests`、`assert_eq!`       | テスト                                      | 12  |

## 作ってみましょう

> **作ってみましょう.**
>
> 1つまたは複数を選び、1つずつ取り組んで、そのたびにテストを実行しましょう。
>
> 1.  **もっと親切なエラー。**
>     ファイルを開けないときは、生のエラーではなく`could not read 'missing.txt'`と表示します。（ヒント：`fs::read_to_string(&path)`に`match`を使い、`eprintln!`で標準エラー出力に表示してから`std::process::exit(1)`を呼びます。）
> 2.  **最小の長さ。**
>     3番目の引数として単語の最小の長さを追加し、それより短い単語は無視します。先にテストを書きましょう。
> 3.  **パーセントを表示する。**
>     各単語について、全体の何パーセントにあたるかも表示します。合計が必要です。
> 4.  **いちばん長い単語。** 関数`longest_words(counts, n)`とそのテストを追加します。
> 5.  **構造体（struct）。**
>     タプルを、`#[derive(Debug, PartialEq)]`付きの`struct WordCount { word: String, count: usize }`に置き換えます。テストも更新しましょう。

## 理解度チェック

> **理解度チェック.**
>
> 1.  `main`と比べて、`count_words`がテストしやすい関数なのはなぜですか。
> 2.  `count_words`が`String`ではなく`&str`を受け取るのはなぜですか。
> 3.  `sort_by`のクロージャの中で、`.then(...)`は何をしますか。
> 4.  `main`の最後の`Ok(())`は何を意味しますか。
> 5.  ユーザーが存在しないファイルを渡すと、何が起きますか。どの行がそれを決めますか。
> 6.  *[第5](05-borrowing.md)章より：* 関数が値を借用するとは、どういうことですか。
> 7.  *[第4](04-ownership.md)章より：*
>     `*counts.entry(word).or_insert(0) += 1;`のあとでも、`word`を使えますか。それはなぜですか。
>
> [解答は巻末にあります。](answers.md#answers-13-project-wordfreq)

> **まとめ.**
>
> - プログラムを、純粋なロジック（テストしやすい）と入出力（薄く保つ）に分けましょう。
> - 小さなステップで計画し、1つ終えるたびにコードを実行しましょう。
> - `main`は`Result<(), Box<dyn Error>>`を返せるので、ファイルや数に対して`?`が使えます。
> - テストはロジックを守ります。`cargo fmt`と`cargo clippy`はコードを整えます。
> - これでRustの中心部分がわかりました。付録には、現場ガイド、チートシート、用語集、次のステップがあります。
