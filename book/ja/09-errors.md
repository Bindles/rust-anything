<!-- i18n: source=ea6859c1 status=draft -->

# エラーの扱い

<div class="lede">

物事はうまくいかないことがあります。ファイルがない、ユーザーが数を入れるはずのところに「forty」と打つ、ネットワークの呼び出しが失敗する。Rustはこうしたことを関数の型の一部として扱うので、忘れることができません。この章では、その方法を見ていきます。

</div>

> **この章で学ぶこと.**
>
> - バグ（パニック）と、起こりうる失敗（`Result`）の違い。
> - `Result<T, E>`の仕組みと、`match`での扱い方。
> - `?`演算子が、エラーを呼び出し元へ渡す仕組み。
> - `unwrap`と`expect`を使ってよいとき。

## 2種類の失敗

Rustは、失敗を2つのグループに分けます。

- **バグ。**
  プログラムが、ありえないはずの状態になっています。末尾を越えたインデックスや、あるはずだった値がないといった場合です。正しい対応は、大きな音を立てて止まることです。Rustはこれを**パニック**（panic）と呼びます。
- **起こりうる失敗。**
  ファイルが存在しないことがあります。入力が数ではないこともあります。これらは普通のことで、どうするかはプログラムが決めるべきです。Rustは、これらを**`Result`**として返します。

パニックには、すでに出会っています。短いリストに`v[99]`と書いたときです。`panic!("message")`と書いて自分で起こすことも、失敗したものに`unwrap`を呼んで起こすこともできます。

> **まず予想しましょう.**
>
> `"forty"`は数ではありません。`parse`は何をして、`unwrap`はその結果をどうすると思いますか。

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**プログラムのメッセージ**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

パニックは、場所と理由を出力し、プログラムは0以外の終了コードで終わります。バグなら、それでかまいません。しかし、ユーザーが入力しただけで起こせることには、それでは困ります。次の節が大切なのは、そのためです。

## Result：成功か失敗かを、値として表す

`parse`は推測しません。標準ライブラリの列挙型である`Result`を返します。

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)`は、型`T`の、成功した値を持ちます。`Err(error)`は、型`E`のエラーを持ちます。[第7](07-enums-and-match.md)章の`Option`と同じ考え方ですが、失敗に理由が付いています。両方を扱うには`match`を使います。

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**出力**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()`は、`parse`にどの型を作るかを伝えています。この小さな`::<i32>`は*ターボフィッシュ*（turbofish）と呼ばれ、Rustが型を自分では判断できないときに書きます。

## 自分の関数からResultを返す

自分で書く関数が失敗するかもしれないなら、`Result`を返します。ここではエラーを単なる`String`にしています。最初のプログラムなら、これで十分です。

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**出力**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

シグネチャ`Result<u32, String>`は、すべての呼び出し元への約束です。*年齢を受け取るか、そうでない理由を説明するメッセージを受け取るか、どちらかです*。呼び出し元は、先に`Err`の場合を処理しなければ、年齢を使えません。

## ?演算子

1つの関数が、失敗しうることをいくつも呼ぶとき、1つずつ`match`で扱うと、うるさくなります。`?`演算子は、よくある処理を代わりにやってくれます。値が`Ok`なら、中の値を取り出して先へ進みます。`Err`なら、**そのエラーを今の関数からすぐに返します**（図
14）。

<figure>
<img src="figures/result.svg"
alt="図 14. 3つのステップがあり、どれも失敗するかもしれません。?のたびに、プログラムはOkの線路にとどまるか、Errの線路へ外れて残りを飛ばします。" />
<figcaption aria-hidden="true"><strong>図 14.</strong>
3つのステップがあり、どれも失敗するかもしれません。?のたびに、プログラムはOkの線路にとどまるか、Errの線路へ外れて残りを飛ばします。</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**出力**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

肝心なのは、`part.trim().parse()?`の行です。数が不正なら、`sum_numbers`はその時点で止まり、エラーを呼び出し元に渡します。`match`はなく、エラーを無視することもできません。`?`は「でなければエラーを返す」の短縮形です。さらに、エラーを関数のエラー型に変換してくれます。`Box<dyn Error>`が標準のどんなエラーも受け取れるのは、そのためです。

`?`が使えるのは、それ自身が`Result`（または`Option`）を返す関数の中だけです。`main`は、デフォルトでは何も返さないので、次のコードは失敗します。

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**コンパイラのメッセージ**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

コンパイラの完全なメッセージには、直し方も書かれています。`main`が`Result`を返すように変えるのです。初心者向けの定番の型は`Result<(), Box<dyn Error>>`です。「成功したら何もなし、失敗したら*どんな種類のエラーでも*」と読みます。`Box<dyn Error>`は、どんなエラー型でも入れられる箱なので、`?`はどのエラーにも使えます。

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**プログラムのメッセージ**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

`main`が`Err`を返すと、プログラムはそれを出力し、失敗を表す終了コードで終わります。すべてがうまくいったときは、`main`は`Ok(())`で終わります。`()`は「返すものがない」という意味で、`Ok`がそれを包んでいます。この形は、[第13](13-project-wordfreq.md)章のプロジェクトの土台になります。

## OptionをResultに変える

`Option`があって、理由の付いたエラーが欲しいことがあります。`ok_or`がそれをしてくれます。

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**出力**

``` text
Ok("hello")
Err("the text is empty")
```

## 入力を読む

実際のプログラムは、テキストをユーザーから受け取ります。次のプログラムは、1行を読んで、それを数に変えようとします。あなたの入力を待つので、この本の中では実行できませんが、`cargo run`で自分で動かせます。

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line`も、読み込みが失敗することがあるので、`Result`を返します。ここでは`expect`を使っていて、自分で書いたメッセージを出してクラッシュします。小さなプログラムなら、それでかまいません。人々が頼りにするツールなら、`?`を使うでしょう。`read_line(&mut input)`の行は、私たちの`String`を`&mut`として貸し出し、`read_line`は入力されたテキストをそこへ追加します（また[第5](05-borrowing.md)章の話です）。

## unwrapを使ってよいのはいつか

`unwrap()`と`expect("why this cannot fail")`は、エラーをパニックに変えます。次のような場合に使いましょう。

- **例や、ちょっとした実験で。** クラッシュしてもかまいません。
- **テストで。** テストはパニックによって失敗します。
- **失敗がありえないとわかっているとき。**
  たとえば、今書いたばかりのリテラルを解析する`"42".parse::<i32>().unwrap()`のような場合です。

`expect`を使うなら、その呼び出しがうまくいくはずの*理由*を書きましょう。失敗したとき、書いた人が何を信じていたのかがわかります。

``` text
the list should not be empty
```

ユーザーやファイルやネットワークが間違えうることには、使わないでください。そういう場合は、`Result`を返して`?`を使います。

> **ほかの言語から来た方へ.**
>
> - **JavaScript、Python、Java、C#：**
>   例外は呼び出しスタックを飛び越えて上へ伝わり、Python、JavaScript、C#では、関数のシグネチャから失敗の可能性はわかりません。（Javaの検査例外は知らせてくれますが、一部だけです。）Rustでは、失敗の可能性は戻り値の型の中にあり、`?`は、それを上へ渡すための、目に見える1文字の書き方です。
> - **Go：**
>   `Result`と`?`は、`val, err := ...; if err != nil { return err }`と同じ考え方で、そのチェックが型に組み込まれています。
> - **C：**
>   誰も確かめない`-1`の戻りコードは、もうありません。無視された`Result`には、コンパイラが警告を出します。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> この関数は、テキストから数を読み取って2倍にするか、解析エラーを返します。行を正しい順に並べましょう。
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  `parse_age`に2つ目の規則を足しましょう。1未満の年齢もエラーにします。
> 2.  `sum_numbers`に、`i32`には大きすぎる数（たとえば`99999999999`）を足して、エラーを読んでみましょう。`InvalidDigit`と同じ種類ですか。
> 3.  `sum_numbers`の`?`を`.unwrap()`に置き換えて、`"1, x"`で呼んでみましょう。何が変わりますか。
> 4.  `main`が`Result<(), Box<dyn Error>>`を返すようにして、呼び出しのどれか1つに`?`を使いましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> `b`が0のときにエラーを返す`fn divide(a: f64, b: f64) -> Result<f64, String>`を書きましょう。いくつかの組で呼び出し、答えかメッセージのどちらかを出力します。
>
> 次に、空のスライスにはエラーを、そうでなければ平均を返す`fn average(numbers: &[f64]) -> Result<f64, String>`を書きましょう。ヒント：`numbers.iter().sum::<f64>()`。

## 理解度チェック

> **理解度チェック.**
>
> 1.  パニックと`Result`は、どう違いますか。それぞれ例を1つ挙げてください。
> 2.  `Result<T, E>`の2つのバリアントは何ですか。
> 3.  `?`は、`Err`に対して何をしますか。`Ok`に対しては何をしますか。
> 4.  何も返さない`main`の中で、`?`がコンパイルできないのはなぜですか。
> 5.  `unwrap`を使ってよい場所と、よくない場所を、1つずつ挙げてください。
> 6.  *[第7](07-enums-and-match.md)章より：* `Option`と`Result`の違いは何ですか。
> 7.  *[第8](08-collections.md)章より：* 短いリストに`v.get(99)`と書くと、何が返りますか。
>
> [解答は巻末にあります。](answers.md#answers-09-errors)

> **まとめ.**
>
> - パニックはバグのためのものです。`Result<T, E>`は、予想できる失敗のためのものです。
> - `match`は`Ok`と`Err`を扱います。`?`は`Err`を呼び出し元へ渡し、`Ok`は中身を取り出します。
> - `?`を使う関数は、それ自身が`Result`を返さなければなりません。`main`では、`Result<(), Box<dyn Error>>`を使います。
> - `unwrap`と`expect`はパニックします。テストや実験、ありえない場合のために取っておきましょう。
