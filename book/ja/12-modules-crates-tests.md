<!-- i18n: source=611137c1 status=draft -->

# モジュール、クレート、テスト

<div class="lede">

1つのファイルに50個の関数が並んだプログラムは、読むのが大変です。この章では、コードをモジュールやファイルに分ける方法、ほかの人が作ったライブラリを使う方法、そして安心してコードを変えられるようにテストを書く方法を紹介します。

</div>

> **この章で学ぶこと.**
>
> - `mod`、`pub`、`use`でコードをどう整理するか。
> - プログラムを複数のファイルに分ける方法。
> - `cargo add`でライブラリ（*クレート*）を追加する方法。
> - `cargo test`でテストを書いて実行する方法。

## よく聞く言葉

- **パッケージ**（package）は、`cargo new`が作るもの、つまり`Cargo.toml`のあるフォルダーです。
- **クレート**（crate）はコンパイルの単位です。プログラム（`src/main.rs`から始まる*バイナリクレート*）か、ライブラリ（`src/lib.rs`から始まる*ライブラリクレート*）のどちらかです。1つのパッケージには、1つ以上のクレートが入ります。
- **モジュール**（module）は、クレートの中にある、名前の付いたコードのまとまりです。

## モジュール

モジュールは、関連する項目をまとめ、そのうちどれを外から見えるようにするかを決めます。`mod`で書きます。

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

**出力**

``` text
planted beans
carrot
```

モジュールは木の形になります（図 16）。パスのフォルダーをたどるように、`::`でたどっていきます。

<figure>
<img src="figures/module-tree.svg"
alt="図 16. クレートはモジュールの木です。クレート自身が根です。crate::kitchen::cookのようなパスは、木を下にたどって関数を指し示します。" />
<figcaption aria-hidden="true"><strong>図 16.</strong>
クレートはモジュールの木です。クレート自身が根です。crate::kitchen::cookのようなパスは、木を下にたどって関数を指し示します。</figcaption>
</figure>

### 項目はデフォルトで非公開

> **まず予想しましょう.**
>
> `plant`は`pub`なしで書かれています。`main`は`garden`モジュールの外にあり、それを呼び出しています。コンパイルは通るでしょうか。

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

**コンパイラのメッセージ**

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

モジュールの中の項目は非公開で、外のコードからは届きません。公開したい項目には`pub`を付けます。これはよいデフォルトです。モジュールは補助的な関数を隠したまま、小さく整った関数の集まりだけをプログラムのほかの部分に見せられます。

### useで名前を短くする

長いパスを書くのは、すぐに面倒になります。`use`は、名前をスコープに持ち込みます。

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

**出力**

``` text
27
16
```

`std::collections::HashMap`では、すでに`use`を使っています。モジュールの中では、`super::`は「1つ上のモジュール」を、`crate::`は「このクレートの根」を意味します。

## ファイルに分ける

モジュールが大きくなったら、専用のファイルを与えましょう。コードを`src/garden.rs`に置き、`src/main.rs`には波かっこの代わりにセミコロンを付けて`mod garden;`と書きます。ファイルはRustが読み込んでくれます。

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      mod garden;という行がある
    └── garden.rs    gardenモジュールのコードが入っている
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

コードは`mod garden { ... }`の中にあったときとまったく同じで、場所を移しただけです。波かっこがファイルに変わり、`garden::plant`は今までどおり使えます。

## ライブラリを使う

Rustのライブラリはクレートと呼ばれ、[crates.io](https://crates.io)で共有されています。追加するには`cargo add`を使います。例として、イテレータの追加メソッドを集めたライブラリ`itertools`を取り上げましょう。

**ターミナル**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargoが`Cargo.toml`を編集してくれます。

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

あなたが読むころには、バージョン番号がもっと新しくなっているかもしれませんが、問題ありません。では、`src/main.rs`で使ってみましょう。

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**ターミナル**

``` bash
cargo run
```

**出力**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargoは、そのクレートと、それが依存するもう1つのクレートをダウンロードし、コンパイルして、あなたのプログラムを実行しました。最初のビルドは時間がかかりますが、次からは作業を再利用します。Cargoは`Cargo.lock`というファイルも書き出しました。使った正確なバージョンが記録されているので、明日も同じビルドになります。

> **注意.**
>
> クレートは他人が書いたコードで、あなたのコードと同じ権限で動きます。広く使われていて、メンテナンスされているクレートを選び、[docs.rs](https://docs.rs)でドキュメントを読み、依存関係のリストを短く保ちましょう。

## テスト

テストとは、ほかのコードが正しく動くことを確かめる関数です。Rustにはテストが最初から組み込まれていて、追加のライブラリは要りません。関数に`#[test]`を付け、比べるには`assert_eq!(left, right)`を使います。テストは、最後まで終われば成功で、パニックすれば失敗です。

テストは、同じファイルの末尾にあるモジュールに入れるのが一般的です。そのモジュールに`#[cfg(test)]`を付けておくと、テストするときだけビルドされます。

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

`use super::*;`は、1つ上のモジュールのすべてをテストの中に持ち込みます。次のコマンドで実行します。

**ターミナル**

``` bash
cargo test
```

**出力**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

（`cargo test`は、コンパイルの様子やテストの場所についての行も、いくつか表示します。ここには大事な行だけを載せています。）では、わざと1つ壊してみましょう。2つ目のテストの期待値を`-6`に変えます。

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

**コンパイラのメッセージ**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

よい失敗メッセージは、テストの名前、どの行か、そして2つの値を教えてくれます。1つのテストが失敗しても、ほかのテストは止まらないことに注目してください。数を直してもう一度実行すれば、その行は緑に戻ります。

> **ヒント.**
>
> バグを見つけたら、テストを書きましょう。まずそのバグのせいで失敗するテストを書き、テストが通るまでコードを直します。そうすれば、バグが気づかれないまま戻ってくることはありません。このあと最大の例になるのは[第13](13-project-wordfreq.md)章で、そこではテストのおかげで、自信を持ってコードを変えられます。

何かがうまくいかないことをテストするには`#[should_panic]`が使え、テストが`Result`を返すようにして、中で`?`を使うこともできます。今のところは、`assert_eq!`と`assert!`でほとんどの必要を満たせます。

> **ほかの言語から来た方へ.**
>
> - **JavaScript：** `cargo test`は、JestやVitestが組み込まれているようなものです。**Python：**
>   `pytest`に似ていて、テストがコードの隣にあります。
> - **Java：** `mod tests`は、同じファイルにあるJUnitのクラスのようなものです。**Go：**
>   `go test`と同じ考え方です。
> - **npm、pip、Maven：**
>   `Cargo.toml`は`package.json`にあたり、`Cargo.lock`は`package-lock.json`にあたります。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムには、公開関数を持つモジュールがあり、`main`が`use`を通してそれを呼び出します。行を正しい順に並べましょう。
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

## 試してみましょう

> **試してみましょう.**
>
> 1.  `garden::vegetables`から`pub`を取り除いて、エラーを読んでみましょう。
> 2.  （モジュールの例の中の）`cube`に`#[test]`を追加して、`cargo test`を実行しましょう。
> 3.  新しいプロジェクトで`cargo add fastrand`を実行して、`Cargo.toml`の何が変わったかを見てみましょう。
> 4.  失敗すると思うテストを書いて、失敗メッセージを全部読みましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> [第2](02-values-and-variables.md)章の`c_to_f`と`f_to_c`の2つの公開関数を持つモジュール`temperature`を、プロジェクトの中に作りましょう。そのモジュールを専用のファイルに移します。テストモジュールを加えて、`c_to_f(100.0) == 212.0`であることと、往復して変換しても同じ値に戻ることを確かめましょう（浮動小数点数で正確に表せる値、たとえば`0.0`で）。

## 理解度チェック

> **理解度チェック.**
>
> 1.  パッケージ、クレート、モジュールの違いは何ですか。
> 2.  モジュールの中の項目は、デフォルトで公開ですか、非公開ですか。どうやって変えますか。
> 3.  `use`は何をしますか。
> 4.  プロジェクトにライブラリを追加するコマンドはどれですか。
> 5.  `#[cfg(test)]`は何をしますか。
> 6.  *[第10](10-traits-and-generics.md)章より：* トレイト境界とは何ですか。
> 7.  *[第11](11-closures-and-iterators.md)章より：* `.collect()`は何をしますか。
>
> [解答は巻末にあります。](answers.md#answers-12-modules-crates-tests)

> **まとめ.**
>
> - パッケージはクレートを持ちます。クレートはモジュールの木です。パスには`::`を使います。
> - 項目は、`pub`と書くまでは非公開です。`use`はパスを短くします。
> - `mod name;`は、`name.rs`からモジュールを読み込みます。
> - `cargo add`はライブラリを追加します。`Cargo.lock`は正確なバージョンを固定します。
> - `#[test]`と`assert_eq!`でテストを書きます。`cargo test`はすべてを実行します。
