<!-- i18n: source=e6fe90b8 status=draft -->

# 参照と借用

<div class="lede">

前の章は、問題を残して終わりました。関数に値を渡すと、その値を失ってしまうことです。解決策は、値を渡す代わりに、関数に値を*借用*（borrow）させることです。借用のルールは1つだけで、これから見かける借用のエラーの大半は、そのルールを破ったことが原因です。

</div>

> **この章で学ぶこと.**
>
> - `&`によって、コードが値を所有せずに見られる仕組み。
> - `&mut`によって、借用した値を変更できる仕組み、そして同時に存在できるのが1つだけである理由。
> - ルール：複数の読み手か、1人の書き手か。両方が同時に存在することはありません。
> - スライス（slice）とは何か、そしてテキストを受け取る引数に`&str`が適した型である理由。

## 借用：見るだけで、取らない

**参照**（reference）とは、ほかの誰かが所有している値にたどり着くために使える、アドレスのことです。参照は`&`で作ります。参照を作ることを**借用**と呼びます。図書館の本のように、使うことはできますが、返さなければなりません。自分のものにはなりません。

[第4](04-ownership.md)章の終わりにあった、ぎこちないプログラムと比べてみましょう。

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

**出力**

``` text
'Ada Lovelace' has 12 bytes
```

2つの小さな印が、すべてを担っています。呼び出しの`&name`は、`name`を関数に*貸し出します*。関数のシグネチャにある`s: &String`は、この引数が`String`への参照であることを表します。`length`が終わると`s`はスコープを抜けますが、`s`はテキストを所有していないので、何もドロップされません。呼び出しのあとも、`main`が`name`を所有していて、表示できます。

*借用*という言葉は正確です。所有者は、その間ずっと所有者のままです。

## 借用した値を変更する

> **まず予想しましょう.**
>
> この関数は、借用した文字列に感嘆符を足そうとします。コンパイルできるでしょうか。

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

**コンパイラのメッセージ**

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

普通の`&`参照は、読み取り専用です。変数が、`mut`と書かない限り変更できないのと同じです。借用した値を変更するには、**可変参照**（mutable
reference）、つまり`&mut`が必要です。変数、呼び出し、引数のすべてが、それを示さなければなりません。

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

**出力**

``` text
hi!!
```

`mut`が書かれる場所は3つあります。変数（`let mut s`）、呼び出し（`&mut s`）、引数（`&mut String`）です。これは意図的なものです。呼び出しを見るだけで、`s`が変わるかもしれないことが、コードを読む人にわかります。

## ルール：複数の読み手か、1人の書き手か

Rustの参照を安全にしているのが、このルールです。どの瞬間にも、持てるのは次のどちらかです。

- **いくつでも`&`参照**（読み手）、**または**
- **ちょうど1つの`&mut`参照**（書き手）

両方を同時に持つことは、決してできません。

掲示板と同じ考え方です。大勢が一緒に読むことはできます。でも、誰かが塗り直している間は、ほかの誰も、読んでも塗ってもいけません。ぐちゃぐちゃな状態を見てしまうからです。Rustはこのルールをプログラムのコンパイル時に検査するので、実行時には何のコストもかかりません。

わざと破ってみましょう。（考え方は、先に図 10で見られます。）

<figure>
<img src="figures/borrow-timeline.svg"
alt="図 10. vに対して、行ごとに何ができるか。参照firstが生きている間（例の2行目と3行目）、vは読めますが、変更できません。firstの最後の使用のあとは、vをふたたび自由に使えます。" />
<figcaption aria-hidden="true"><strong>図 10.</strong>
vに対して、行ごとに何ができるか。参照firstが生きている間（例の2行目と3行目）、vは読めますが、変更できません。firstの最後の使用のあとは、vをふたたび自由に使えます。</figcaption>
</figure>

> **まず予想しましょう.**
>
> `first`は`v`の最初の要素への参照です。そのあと`v`が変更され、そのあと`first`が表示されます。コンパイルできるでしょうか。できないと思うなら、コンパイラはどの行を責めるでしょうか。

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**コンパイラのメッセージ**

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

なぜこれが危険なのでしょう。`push`はより多くの領域が必要になるかもしれず、そのときは数値をすべて新しい場所に移して、古い場所を解放することがあります。すると`first`は、解放されたメモリを指すことになります。CやC++では、これがコンパイルでき、ときどきクラッシュします。Rustでは、ビルドできません。

このエラーは、3つの行で物語を語っています。読み手が作られた場所（3行目）、書き手が始めようとする場所（4行目）、そして読み手が**ふたたび使われる**場所（5行目）です。最後の行が重要です。借用は、作られた場所から**最後に使われる場所**まで続くもので、ブロックの終わりまでではありません。`println!`を`push`の上に移すと、プログラムはコンパイルできます。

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

**出力**

``` text
1
[1, 2, 3, 4]
```

書き手が同時に2人いても、同じルールに違反します。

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

**コンパイラのメッセージ**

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

> **覚えておきたいイメージ.**
>
> **それぞれの変数には権限がある、と考えましょう。**値を所有している`mut`の変数は、*読む*、*書く*、*所有する*権限を持っています。その変数への`&`参照が生きている間は、書く権限と、値を手放す（ムーブする、またはドロップする）権限を失います。`&mut`参照が生きている間は、その参照が終わるまで、すべてを失います。参照の最後の使用が過ぎると、権限は戻ってきます。
>
> この考え方は、ブラウン大学の研究から来ています。所有権を権限として教えた章を読んだ人は、元の章を読んだ人より、所有権のテストで高い点を取りました（Crichton,
> Gray, Krishnamurthi, 2023）。上の図でも、同じ考え方を使っています。

> **ほかの言語から来た方へ.**
>
> - **CとC++：**
>   Rustの参照は、ポインタやC++の参照に似ていますが、常に有効であり、上のルールをコンパイラが検査します。これによって防がれるバグは、イテレータの無効化、解放後の使用、データ競合です。
> - **Python、JavaScript、Java：**
>   これらの言語では、オブジェクトの変数はすべて、すでに参照です。そして、誰でも、いつでもオブジェクトを変更できます。Rustは、誰が何を変更してよいのかを明示させ、それを検査します。

## 参照は所有者より長く生きられない

もう1つ、保証があります。参照は、ドロップされたものを指してはなりません。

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

**コンパイラのメッセージ**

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

`x`は、内側の波かっこの中にしか存在しません。ブロックが終わると、`x`はドロップされます。すると`r`は、何もない場所を指すことになります。Rustは、このプログラムを拒否します。Cでは、これがコンパイルでき、でたらめな値を表示するか、クラッシュします。

## スライス：データをのぞく窓

**スライス**は、データの並びの一部分への参照です。先頭へのポインタと長さを持っていて、何も所有しません。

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

**出力**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]`は、「バイト0から、5の手前まで」という意味です。`hello`の型は`&str`で、*借用したテキストの一部分*です。`middle`の型は`&[i32]`で、*`i32`の配列の、借用した一部分*です。

スライスは、実際のバグを直してくれます。最初のスペースの**位置**を返すことで、最初の単語を見つける関数を見てみましょう。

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

**出力**

``` text
end = 5, but s is now ""
```

プログラムはコンパイルできますが、間違っています。`end`は`s`とつながりのない数値なので、`s`が空にされたあとも`5`のままです。これで`s`をスライスしようとすると、パニックになります。空の文字列の末尾を、`5`が越えているからです。`5`が`s`に属する数値だということを、コンパイラは知りようがありません。代わりに、スライスを返しましょう。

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

**コンパイラのメッセージ**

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

今度は、先ほどと同じルールがバグを見つけてくれます。`word`は`s`の読み手で、`clear`は書き手であり、しかも読み手はこのあとも使われます。黙って通り過ぎていたミスが、理由まで教えてくれるメッセージ付きの、コンパイルエラーになりました。

（この関数で、`&s[..i]`は「先頭から`i`まで」という意味です。戻り値の型`&str`には、引数との隠れたつながりがあります。結果は`s`から借用している、というつながりです。このような単純な場合には、コンパイラがこれを自分で補ってくれます。くわしくは[付録D](a4-next-steps.md)で説明します。）

### テキストの引数には`&str`を使う

`"hello"`のような文字列リテラルの型は`&str`です。これは、プログラム自体の中へのスライスです。完全な型は`&'static str`で、`'static`は、そのテキストがプログラムと同じだけ長く生きることを意味します。`&str`を受け取る関数は、リテラルも、`String`の一部も、`&`で借用した`String`全体も受け付けます。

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

**出力**

``` text
LITERAL
RUST
RU
```

ですから、読むだけの引数には、`&String`ではなく`&str`を、`&Vec<T>`ではなく`&[T]`を選びましょう。関数がより多くの場所で使えるようになり、そのためのコストはかかりません。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、`String`を、末尾に単語を足す関数に貸し出し、そのあと表示します。行を正しい順に並べましょう。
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

## 試してみましょう

> **試してみましょう.**
>
> 1.  `first`と`push`の例で、`v.push(4)`を`let first = &v[0];`の上に移しましょう。コンパイルできますか。それはなぜですか。
> 2.  同じ`String`への`&`参照を同時に2つ作り、両方を表示しましょう。これは動きます。ルールを破らないのはなぜですか。
> 3.  同じ値への`&`と`&mut`を1つずつ作り、両方を使いましょう。エラーを読みましょう。
> 4.  `numbers: &[i32]`という引数を持つ関数に、配列のスライスを渡しましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> `fn longest_word(text: &str) -> &str`を書きましょう。テキストの中で一番長い単語を返す関数です。単語を順に調べるには、`text.split_whitespace()`を使います。そして、リテラルと`String`の両方に対して呼び出しましょう。
>
> `fn make_loud(s: &mut String)`を書きましょう。テキストをその場で大文字にする関数です。（`*s = s.to_uppercase();`を使います。`*`は「`s`が指している値」を意味します。）

## 理解度チェック

> **理解度チェック.**
>
> 1.  `&`と`&mut`の違いは何ですか。
> 2.  借用のルールを1文で述べましょう。
> 3.  `let first = &v[0]; v.push(4); println!("{first}");`がエラーになるのはなぜですか。
> 4.  `"hello"`の型は何ですか。
> 5.  `fn count(text: &str)`が`fn count(text: &String)`よりよいのはなぜですか。
> 6.  *[第4](04-ownership.md)章から：*`a`が`String`のとき、`let b = a;`のあとで`a`を表示できないのはなぜですか。
> 7.  *[第3](03-functions-and-control-flow.md)章から：*最後の行が`x + 1;`の関数は、何を返しますか。
>
> [解答は巻末にあります。](answers.md#answers-05-borrowing)

> **まとめ.**
>
> - `&x`は、所有せずに借用します。`&mut x`は、変更する許可つきで借用します。
> - 読み手が複数か、書き手が1人か。両方が同時に存在することはありません。借用は、最後に使われるところまで続きます。
> - 参照は、指している値より長く生きることはできません。
> - スライス（`&str`、`&[T]`）は、データの並びを借用した窓です。
> - **覚えておきたいイメージ：**どの変数にも権限（読む、書く、所有する）があり、借用は、終わるまでそのうちのいくつかを取り上げます。
