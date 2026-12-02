<!-- i18n: source=71eff349 status=draft -->

# 関数と制御フロー

<div class="lede">

値を保存できるようになりました。この章では、その値を使って何かをします。手順を関数にまとめること、`if`で選択をすること、ループで作業を繰り返すことです。多くの初心者が驚く考え方も1つ学びます。Rustでは、ほとんどすべてが式だということです。

</div>

> **この章で学ぶこと.**
>
> - 引数と戻り値を持つ関数の書き方。
> - 文と式の違い。
> - `if`、`loop`、`while`、`for`。
> - 余分なセミコロンが関数を壊すことがある理由。

## 関数

関数は、すでに1つ書いています。`main`です。2つ目の関数を見てみましょう。

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**出力**

``` text
2 + 3 = 5
```

最初の行を、部分に分けて読みます。

- `fn add`は、「`add`という名前の関数」という意味です。
- `(a: i32, b: i32)`は、*引数*（parameter）の一覧です。それぞれに名前と型があります。Rustでは、ここで必ず型を書かなければなりません。
- `-> i32`は、この関数が`i32`を*返す*ことを表します。
- 本体は`a + b`です。`return`もセミコロンもありません。これはわざとで、理由は次の節で説明します。

何も返さない関数には、`->`がありません。`main`で見たとおりです。

## 文と式

Rustの行には、2種類あります。

- **文**（statement）は、何かをして、値を返しません。`let x = 5;`は文です。
- **式**（expression）は、値を求めます。`a + b`は式です。`5`もそうです。`add(2, 3)`のような呼び出しもそうです。

ブロック`{ ... }`も式です。ブロックの値は、**その行にセミコロンがなければ**、最後の行の値になります。

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**出力**

``` text
y is 4
```

内側のブロックは`x`を作ります。最後の行`x + 1`にはセミコロンがないので、ブロックの値は`4`です。その値が`y`に入ります。関数の本体はブロックです。そのため、セミコロンのない最後の式が、関数の返す値になります。先ほど`a + b`で動いたのは、このためです。

### セミコロンの落とし穴

セミコロンをつけると、式は文になります。そして、文には値がありません。

> **まず予想しましょう.**
>
> この`add_one`には、`x + 1`の後ろにセミコロンがあります。コンパイルできるでしょうか。コンパイラは何と言うでしょうか。

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**コンパイラのメッセージ**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

関数は`i32`を約束したのに、`()`を返しました。`()`は、Rustでの「何もない」の名前です。コンパイラは、セミコロンを指して、取るように言っています。これは初心者がいちばんよくやるエラーの1つです。もう、見ればわかりますね。

`return`で、関数を途中で抜けることもできます。途中で止めたいときに使います。

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**出力**

``` text
negative
zero
positive
```

`&'static str`は、今のところは気にしないでください。コードの中で引用符の間に書いた文字列の型です。次の2つの章で、きちんと出会います。

## ifで選択する

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**出力**

``` text
mild
```

多くの言語とは違う規則が2つあります。

1.  条件をかっこで囲む必要はありません。
2.  条件は`bool`でなければなりません。Rustは、数値を真や偽として扱いません。

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**コンパイラのメッセージ**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

`if`は式なので、値を返せます。どの分岐も、同じ型でなければなりません。

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**出力**

``` text
7 is odd
```

`%`は、割り算の余りを求めます。値を返す`if`は、ほかの言語の三項演算子`? :`と同じ仕事をします。普通の`if`にすぎません。

## 作業を繰り返す

Rustには、ループが3種類あります。

**`loop`**は、`break`するまで永遠に繰り返します。`break`に値を渡すこともできます。つまり、このループも式です。

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**出力**

``` text
result is 40
```

`count += 1`は、`count = count + 1`の短い書き方です。

**`while`**は、条件が真である間、繰り返します。

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**出力**

``` text
3...
2...
1...
liftoff
```

**`for`**は、何かの要素を順に処理します。いちばんよく使うループです。

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**出力**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4`は*範囲*（range）です。1から始まって、4の**手前**で止まります。`1..=3`は、最後の数値を含みます。`.rev()`は、逆順に進みます。`for name in names`のように要素そのものをループするときは、間違えるようなインデックスがありません。

`continue`は、今回の残りを飛ばして、次の回へ進みます。`break`は、ループを抜けます。

## 組み合わせる

次のプログラムは、数値を表示します。ただし、3か5で割り切れる数値は、代わりに単語を表示します。関数、ループ、`if`の連なりを使っています。

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**出力**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

この関数は`String`を返します。`String`は、実行時に作れる、所有された文字列です。（`String::from("fizz")`は、引用符で囲んだリテラルから、`String`を作ります。）文字列に2種類ある理由は、[第4](04-ownership.md)章で説明します。今は、`if`のどの分岐も`String`を返していて、どれもセミコロンで終わっていないことに注目してください。

## コメント

`//`の後ろは、コンパイラに無視されます。コメントには、何をしているかではなく、**なぜ**そうしているかを書きましょう。

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**出力**

``` text
90
```

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> これらの行を並べると、`3`、`2`、`1`、そして`go!`を表示するプログラムになります。正しい順に並べましょう。
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  fizzbuzzのプログラムで、ループを`1..=30`に変えましょう。
> 2.  7で割り切れる数値には、`label`が`"bang"`も返すようにしましょう。
> 3.  `label`の最後の式の後ろにセミコロンをつけて、エラーを読みましょう。
> 4.  2から10までの偶数を表示する`for`ループを書きましょう。`.step_by(2)`を使います。`for i in (2..=10).step_by(2)`です。

## 作ってみましょう

> **作ってみましょう.**
>
> 関数`fn is_leap(year: u32) -> bool`を書きましょう。4で割り切れる年はうるう年です。ただし、100で割り切れる年は除きます。そのうち400でも割り切れる年は、うるう年です。そのうえで、1896年から1912年までの各年がうるう年かどうかを表示します。
>
> ヒント：条件は、`&&`（かつ）、`||`（または）、`!`（でない）で組み合わせられます。

## 理解度チェック

> **理解度チェック.**
>
> 1.  関数が、セミコロンつきの`a * b;`で終わっていて、`-> i32`がついています。コンパイラは何と言いますか。直し方は何ですか。
> 2.  このブロックの値は何ですか。`{ let a = 2; a + 1 }`
> 3.  `for i in 1..5`は、5を含みますか。
> 4.  Rustが`if 1 { ... }`を拒否するのはなぜですか。
> 5.  *[第2](02-values-and-variables.md)章から：*`let x = 5;`のあとに`let x = "five";`と書くと、何が起こりますか。それが動くのはなぜですか。
> 6.  *[第2](02-values-and-variables.md)章から：*変更できる変数は、どうやって作りますか。
>
> [解答は巻末にあります。](answers.md#answers-03-functions-and-control-flow)

> **まとめ.**
>
> - 関数は、型つきの引数と、`->`のあとの戻り値の型を書きます。セミコロンのない最後の式が、その値です。
> - セミコロンは、式を、値を持たない文に変えます。
> - `if`の条件は`bool`でなければならず、`if`自体も値を返せます。
> - `loop`、`while`、`for`が、作業を繰り返します。普通は、範囲に対する`for`を選びます。
