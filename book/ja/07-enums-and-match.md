<!-- i18n: source=5a18260a status=draft -->

# 列挙型、Option、match

<div class="lede">

構造体は「値は*これと、これと、これ*を持つ」と表します。列挙型は「値は*これか、あれか、それ*のどれか」と表します。`match`と組み合わせると、ほかの言語が`null`やフラグやコメントに任せていることを、Rustはきちんと型で表せます。

</div>

> **この章で学ぶこと.**
>
> - データを持つ列挙型と持たない列挙型を、どう定義するか。
> - `match`がどう動作を選ぶのか、そしてなぜすべての場合を網羅しなければならないのか。
> - `Option`とは何か、Rustが`null`をどう避けているか。
> - `if let`が1つの場合だけをどう扱うか。

## 種類を選び分ける

値には、いくつかの異なる種類に分かれるものがあります。信号は赤、黄、青のどれかです。硬貨は1セント、5セント、10セント、25セントのどれかです。**列挙型**（enum。*enumeration*の略）は、その種類を並べたものです。それぞれの種類を**バリアント**（variant）と呼びます。

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**出力**

``` text
stop
slow down
go
```

バリアントは、列挙型の名前と`::`を使って`Light::Red`のように書きます。`Light`型の値は、3つのうちのちょうど1つです。2つが同時に成り立つことも、ほかの何かになることもありません。

## match

`match`は、値を**パターン**（pattern）のリストと上から順に比べます。最初に当てはまったパターンのコードが実行されます（図
11）。1行ずつを*アーム*（腕）と呼びます。パターン、`=>`、式の組です。`match`自体も式なので、値を返します。

<figure>
<img src="figures/match.svg"
alt="図 11. matchが選ぶ仕組み。値を上から順に各パターンと照らし合わせ、最初に当てはまったものが採用されます。場合が足りないと、コードはビルドできません。" />
<figcaption aria-hidden="true"><strong>図 11.</strong>
matchが選ぶ仕組み。値を上から順に各パターンと照らし合わせ、最初に当てはまったものが採用されます。場合が足りないと、コードはビルドできません。</figcaption>
</figure>

### matchはすべての場合を網羅しなければならない

> **まず予想しましょう.**
>
> この`match`には、`Dime`のアームがありません。コンパイラはどうすると思いますか。

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**コンパイラのメッセージ**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

このプログラムは受け付けられません。`match`は**網羅的**（exhaustive）でなければならず、取りうるすべての値にアームが必要です。これはありがたい決まりです。あとで列挙型に新しいバリアントを足すと、コンパイラが、穴のできたプログラム中のすべての`match`を示してくれます（`_`のアームで終わっている場合は別で、問題が隠れてしまいます）。直し忘れることはありません。

「それ以外すべて」と言いたいときは、パターン`_`を使います。

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**出力**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

ここには新しいパターンがいくつか出てきます。`1 | 2 | 3`は「1か2か3」という意味、`4..=10`は範囲、`x if x % 2 == 0`は値を`x`に束縛したうえで条件（*ガード*）を加えています。`_`は何にでもマッチします。

## データを持つバリアント

本当の強みは、バリアントが値を持てることです。バリアントごとに、違うものを持たせられます。

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**出力**

``` text
saying: hello
moving by 3,-1
bye
```

`Command::Say(text)`のアームでは、パターンがデータを*取り出して*名前を付けています。文字列に触れるのは、値が本当に`Say`であるときだけです。多くの言語では、クラスの継承関係を作ったり、「種類」を表すフィールドと、特定の種類でしか意味を持たないフィールドを持つ構造体を作ったりするでしょう。ここでは、間違ったほうを読んでしまうことがないよう、コンパイラが保証してくれます。

列挙型にも、構造体と同じように`impl`ブロックでメソッドを持たせられます。

## Option：nullの終わり

多くの言語には、`null`や`None`や`nil`といった特別な値があり、どの変数も、こっそりそれを持っているかもしれません。うっかりそれを使ってしまうのは、クラッシュの原因として有名です。Rustには`null`がありません。代わりに標準ライブラリが、「値があるかもしれないし、ないかもしれない」という考えを表す列挙型を定義しています。

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T`は任意の型を表します。`Option<i32>`は、数を入れた箱である`Some(5)`か、空の箱である`None`のどちらかです（図
12）。前に`Option::`を付ける必要はありません。`Some`と`None`はどこでも使えます。

<figure>
<img src="figures/option.svg"
alt="図 12. Optionは、空かもしれない箱です。Rustは、中を見る前に、両方の場合を扱うよう求めます。" />
<figcaption aria-hidden="true"><strong>図 12.</strong>
Optionは、空かもしれない箱です。Rustは、中を見る前に、両方の場合を扱うよう求めます。</figcaption>
</figure>

答えが見つからないかもしれない関数は、`Option`を返します。

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**出力**

``` text
found 4
no even number
```

`match`は網羅的なので、呼び出し元は`None`を**必ず**扱わなければなりません。それに、`Option<i32>`を`i32`であるかのように使うことはできません。

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**コンパイラのメッセージ**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

仕掛けはこれだけです。「ないかもしれない」という場合が型の一部になっているので、値を使えるようになる前に、その場合を処理しなければなりません。Rustでは、`String`が`null`になることはありません。何かがないかもしれないなら、その型は`Option<String>`と書かれ、コンパイラがそれを守らせます。

> **ほかの言語から来た方へ.**
>
> - **JavaScript、Python、Java、C#：**
>   これらの言語では、オブジェクトを入れる変数ならどれでも`null`や`None`になりえて、クラッシュして初めてそれに気づきます。Rustで空になれるのは`Option`だけで、すべての使い方をコンパイラが確かめます。
> - **CとC++：**
>   `Option<&T>`は、有効かnullのどちらかであるポインタのようなものだと考えてください。ただし、nullチェックはコンパイラが強制します。

## Optionの近道

`Option`のたびに`match`を丸ごと書くと、長くなります。次の3つの近道で、ほとんどの場合をまかなえます。

**`if let`**は、1つのパターンについてだけコードを実行し、残りは無視します。

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**出力**

``` text
hello, Ada
```

**`unwrap_or`**は、箱が空のときのデフォルト値を与えます。

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**出力**

``` text
best = 90
best = 0
```

**`unwrap`と`expect`**は、中の値を取り出し、箱が空なら**プログラムをクラッシュさせます**。ちょっとした実験や、値が確実にあるとわかっているときには問題ありません。外の世界から来る値には使わないでください。代わりに何を使うかは、[第9](09-errors.md)章で説明します。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、`Red`には`stop`を、それ以外には`go`を出力します。行を正しい順に並べましょう。
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  最初の例に`Light::Flashing`というバリアントを足して、エラーを読んでみましょう。どの行を指していますか。
> 2.  `Command`の例に`Shout(String)`というバリアントを足して、コンパイラが何か所の更新を求めてくるか見てみましょう。
> 3.  `if let Some(n) = first_even(&[2, 4])`を使って、`n`を出力してみましょう。
> 4.  `first_even(&[1, 3])`に`.unwrap()`を付けて、パニックのメッセージを読んでみましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> 列挙型`Shape`を書きましょう。バリアントは、`Circle(f64)`（半径）、`Rect { w: f64, h: f64 }`、`Square(f64)`です。`match`を使うメソッド`area(&self) -> f64`を加えてください。円には`std::f64::consts::PI * r * r`を使います。
>
> 次に、最大の面積を返す`fn largest_area(shapes: &[Shape]) -> Option<f64>`を書きましょう。リストが空のときは`None`を返します。

## 理解度チェック

> **理解度チェック.**
>
> 1.  `match`が*網羅的*だとは、どういう意味ですか。それはなぜ役に立ちますか。
> 2.  `Some(5)`と`None`の違いは何ですか。
> 3.  `Option<i32>`を`i32`に足せないのはなぜですか。
> 4.  どんなときに、`match`ではなく`if let`を選びますか。
> 5.  パターンの中の`_`は何を意味しますか。
> 6.  *[第6](06-structs-and-methods.md)章より：* `&self`と`&mut self`の違いは何ですか。
> 7.  *[第5](05-borrowing.md)章より：* 1つの値への`&mut`参照は、同時にいくつ生きていられますか。
>
> [解答は巻末にあります。](answers.md#answers-07-enums-and-match)

> **まとめ.**
>
> - 列挙型は、複数のバリアントのどれか1つである値です。バリアントはデータを持てます。
> - `match`は値をパターンと比べ、すべての場合を網羅しなければなりません。
> - `Option<T>`は`Some(value)`か`None`のどちらかです。Rustに`null`はありません。
> - `if let`は1つの場合を扱います。`unwrap_or`はデフォルト値を与えます。`unwrap`は`None`でクラッシュします。
