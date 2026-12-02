<!-- i18n: source=35654892 status=draft -->

# トレイトとジェネリクス入門

<div class="lede">

ここまでの関数は、どれも特定の1つの型を相手にしてきました。けれども、同じコードをいろいろな型で使いたいことはよくあります。比べられるものならどんなリストからでも最大値を探したい、自分の名前を言えるものなら何でも表示したい、といった場合です。Rustでは、ジェネリクスとトレイトがその役目を果たします。この章では、その最初のやさしい一歩だけを踏み出します。

</div>

> **この章で学ぶこと.**
>
> - ジェネリック関数とは何か、`T`は何を表すのか。
> - トレイト（trait）とは何か、自分の型にトレイトを実装する方法。
> - トレイト境界で「これができる型なら何でも」と書き表す方法。
> - よく使うトレイト：`Debug`、`Display`、`Clone`、`PartialEq`。
> - コンパイラが*ライフタイム*（lifetime）と言ってきたときの意味と、今のところの対処法。

## ジェネリクスはもう使っています

思い出してください。`Vec<i32>`、`Option<String>`、`HashMap<&str, u32>`。山かっこの中の部分は*型パラメータ*です。`Vec<T>`は、どんな`T`にも使える1つの定義です。これが**ジェネリック**な型です。

関数もジェネリックに書けます。まずは、リストの中で最大の数を探す関数を、`i32`専用で書いてみましょう。

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**出力**

``` text
9
```

どんな型でも使えるようにするには、`i32`を型パラメータ`T`に置き換えます。

> **まず予想しましょう.**
>
> `i32`を`T`に変えただけで、ほかは何も変えていません。コンパイルは通るでしょうか。どんな型かわからない2つの値を比べることには、どんな問題がありそうでしょうか。

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**コンパイラのメッセージ**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T`は*どんな*型にもなり得ますが、すべての型が`>`で比べられるわけではありません。「何でも」を表す型は、何ができるべきかを伝えるまでは、何もできません。コンパイラのhelp行は、その方法をそのまま示しています。**`T`をトレイトで制限する**のです。

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**出力**

``` text
9
1.5
zebra
```

これで1つの関数が、整数にも浮動小数点数にも文字列にも使えます。`T: PartialOrd`は「順序をつけて比べられる型`T`なら何でも」と読みます。この条件が**トレイト境界**（trait
bound）です。

## トレイト：共通のふるまい

**トレイト**は、型ができることの一覧です。約束でもあります。*このトレイトを実装した型は、これらのメソッドを持っています*、という約束です。JavaやC#、TypeScriptのインターフェースを知っているなら、トレイトはそれにとても近いものです。

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**出力**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }`はメソッドのシグネチャ（名前・引数・戻り値の型）を並べたものです。`impl Speak for Dog { ... }`は「`Dog`はその約束を守ります」という宣言で、メソッドの中身を与えます。1つの型は、たくさんのトレイトを実装できます。

では、`Speak`を実装した型なら**どれでも**受け取れる関数を書いてみましょう。

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**出力**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak`と`<T: Speak>`は同じ意味です。前者のほうが短く、後者のほうが柔軟です。Rustは、実際に使う型ごとに専用の機械語コードを作ります。そのため実行時の探索はなく、型ごとに自分で関数を書いた場合と同じ速さになります。その代わりに、ビルド時に代金を払います。コンパイルするコードが増え、プログラムも大きくなります。（Rustには、実行時に決める方法もあります。それはあとの話です。）

トレイトには*デフォルト*メソッドを含めることもできます。型はそれをそのまま使っても、置き換えてもかまいません。

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**出力**

``` text
Hello, Ada!
```

## 毎日使うトレイト

標準ライブラリには多くのトレイトが定義されています。そのうちのいくつかは、ほとんどすべてのプログラムに登場します。

| トレイト     | 使えるようになること                                 | 入手の方法                         |
|--------------|------------------------------------------------------|------------------------------------|
| `Debug`      | `{:?}`での表示                                       | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                           | `#[derive(Clone)]`                 |
| `Copy`       | ムーブではなくコピー（スタックだけに収まる小さな型） | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==`と`!=`                                           | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`、`>`など                                         | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | `{}`での表示                                         | 自分で書く                         |

`derive`は、実装をコンパイラに書いてもらうための指定です。次の型には、導出したトレイトがいくつか付いています。

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**出力**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

`Point`は`Copy`なので、`let b = a;`はムーブではなくコピーになります（[第4](04-ownership.md)章と比べてみてください）。

`Display`は導出できません。型をどう見せたいかは、あなたにしかわからないからです。`Display`がないまま`println!("{}", p)`と書くと、エラーになります。

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**コンパイラのメッセージ**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

そこで、自分で書きましょう。

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**出力**

``` text
(1, 2)
(1, 2)
```

`fmt`の形はいつも同じです。`write!`を使って`f`に書き込みます。おまけとして、`Display`を実装した型には`.to_string()`も自動で付いてきます。

> **ほかの言語から来た方へ.**
>
> - **Java、C#、TypeScript：**
>   トレイトはインターフェースに似ています。違いは2つあります。型にトレイトを持たせるときは別の`impl`ブロックを使うこと、そして標準ライブラリの型に対して自分のトレイトを実装できることです。
> - **Python：**
>   トレイトは、プロトコルや抽象基底クラスに似ています。`Display`は`__str__`、`Debug`は`__repr__`、`PartialEq`は`__eq__`にあたります。
> - **C++：**
>   ジェネリクスはテンプレートに似ていますが、1つ違いがあります。トレイト境界は使うたびにではなく、関数を書いた時点で検査されるので、エラーメッセージが短くなります。（C++20のコンセプトも似たことをします。）
> - **Go：** インターフェースに似ていますが、型がどのトレイトを実装するのかを明示的に書きます。

## ライフタイムをのぞいてみる

もうすぐ、*ライフタイム*に関するエラーに出会うでしょう。あわてて出会うよりも、ここで落ち着いた説明とともに見ておくほうがよいのです。

> **あとのために.**
>
> ライフタイムは大きな話題です。本書で必要なのは、このページの内容までです。初心者のうちは、自分で書くことはめったにありません。

次の関数は、2つの文字列のうち長いほうを返します。

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**コンパイラのメッセージ**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

この関数は参照を返します。参照は、十分長く生きているものを指していなければなりません（[第5](05-borrowing.md)章）。そこでコンパイラは知りたがります。答えは`a`から借りたものなのか、それとも`b`から借りたものなのか。それを伝えるのが、`'a`と書く**ライフタイム名**です。意味は「結果は、元になった入力より長くは生きない」です。

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**出力**

``` text
hello
```

ライフタイムとは、参照が有効でいられる期間のことで、`'a`はその名前にすぎません。シグネチャの中では、入ってくる参照と出ていく参照を結びつける札の役目をします。何かが生きる長さを変えるわけではありません。それらの関係をコンパイラに伝えて、コードを検査してもらうためのものです。コンパイラに求められたら、上のように、提案された札を付ければ大丈夫です。入力の参照がちょうど1つだけの関数（または`&self`を取るメソッド）なら、コンパイラが札を自動で補ってくれます。[第5](05-borrowing.md)章の`first_word(s: &str) -> &str`が、札なしでコンパイルできたのはそのためです。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、トレイト`Area`を定義し、`Square`に実装して、面積を表示します。行を正しい順に並べましょう。
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  `Speak`を実装する3つ目の型を追加して、それに対して`announce`を呼んでみましょう。
> 2.  `Robot`に`#[derive(Debug)]`を付けて、`{:?}`で表示してみましょう。
> 3.  `a == b`が偽になるように`Point`を変え、`PartialOrd`を導出して`a < b`を試しましょう。
> 4.  `longest`から`<'a>`を取り除いて、エラーをもう一度読みましょう。`help:`には今度は何と書いてありますか。

## 作ってみましょう

> **作ってみましょう.**
>
> メソッド`fn area(&self) -> f64`とメソッド`fn name(&self) -> String`を持つトレイト`Shape`を書きましょう。それを`Circle { radius: f64 }`と`Rect { w: f64, h: f64 }`に実装します。さらに、`circle: 78.5`のような文字列を返すジェネリック関数`fn describe<T: Shape>(shape: &T) -> String`を書きましょう。

## 理解度チェック

> **理解度チェック.**
>
> 1.  `fn largest<T: PartialOrd>`の`T`は何を表しますか。`: PartialOrd`は何を加えますか。
> 2.  トレイトとは何ですか。1文で答えてください。
> 3.  `Debug`と`Display`の違いは何ですか。導出できるのはどちらですか。
> 4.  `#[derive(Clone, Copy)]`は、構造体の何を変えますか。
> 5.  `'a`のようなライフタイムは、コンパイラに何を伝えますか。
> 6.  *[第7](07-enums-and-match.md)章より：* `Option<T>`とは何ですか。
> 7.  *[第4](04-ownership.md)章より：* ムーブとコピーの違いは何ですか。
>
> [解答は巻末にあります。](answers.md#answers-10-traits-and-generics)

> **まとめ.**
>
> - ジェネリックな関数や型は、`T`のような型パラメータを使って、多くの型を相手にします。
> - トレイトは、型が持つと約束するメソッドの集まりです。`impl Trait for Type`で約束を守ります。
> - トレイト境界（`T: Speak`や`&impl Speak`）は、ジェネリックな型が何をできなければならないかを表します。
> - `derive`は、よく使うトレイトを代わりに書いてくれます。`Display`は自分で書きます。
> - `'a`のようなライフタイムの札は、入ってくる参照と出ていく参照を結びつけます。
