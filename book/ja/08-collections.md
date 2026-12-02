<!-- i18n: source=a09ed981 status=draft -->

# コレクション：Vec、String、HashMap

<div class="lede">

配列の大きさは固定です。実際のプログラムには、伸びていくリストや、変わっていくテキスト、名前で引く検索が必要です。標準ライブラリには、そのための3つのコレクションがあり、初心者に必要なことのほとんどをまかなえます。

</div>

> **この章で学ぶこと.**
>
> - 伸び縮みするリスト`Vec<T>`の使い方。
> - `String`が実際にはどう動くのか、そしてなぜ数でインデックス指定できないのか。
> - キーで検索する`HashMap<K, V>`の使い方。
> - コレクションの中の値に、所有権と借用がどう当てはまるか。

## Vec：伸びるリスト

`Vec<T>`（「ベクタ」と読みます）は、1つの型`T`の値をいくつでも、一列に並べて持ちます。値はヒープ（heap）にあるので、プログラムの実行中にリストを伸ばせます。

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

**出力**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()`は空のリストを作り、`push`は末尾に追加します。`vec![...]`マクロは、最初から値の入ったリストを作ります。要素は`scores[0]`のように、0から数えて読みます。

### インデックスが間違っているとき

> **まず予想しましょう.**
>
> 3つの要素のリストに`v[99]`のように、存在しない要素を求めると、どうなるでしょうか。

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**プログラムのメッセージ**

``` text
index out of bounds: the len is 3 but the index is 99
```

プログラムは*パニック*（panic）で止まります。これは安全な失敗のしかたです。Cでは起こりうるような、自分のものではないメモリを読んでしまうことはなく、メッセージを出してプログラムを終わらせます。要素がないのがバグではなく普通のことなら、`Option`を返す`get`を使いましょう。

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

**出力**

``` text
no item at 99
Some(2)
```

### Vecを順に処理する

`for`を使います。読むだけなら`&`でリストを借用し、各要素を変更するなら`&mut`で借用します。借用せずに`for x in v`と書くと、`for`は順に処理する対象をムーブするので、ループがリストを**奪います**。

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

**出力**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

2つ目のループでは、`x`は`&mut i32`、つまり要素への参照です。`*x *= 10`の`*`は「`x`が指しているもの」という意味です。数そのものを変更するには、これが必要です。

ここでも、[第5](05-borrowing.md)章で出会った規則が出てきます。ループが`v`を読んでいるあいだに、`v`へ`push`することはできません。ループは`&`参照を持っているので、書き込む側は待たなければならないのです。

### Vecはどう伸びるか

`Vec`は余裕を持ったメモリを確保しているので、ほとんどの`push`では新しいメモリが要りません。*長さ*（length）は、入っている要素の数です。*容量*（capacity）は、入れられる余裕のある数です。いっぱいになると、より大きなブロック（たいてい2倍の大きさ）を求め、要素をそこへ移します。実際に測ってみました（図
13）。この管理を自分でする必要はありません。ただ、知っておく価値はあります。[第5](05-borrowing.md)章の`push`が参照を無効にしうる理由が、これで説明できるからです。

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

**出力**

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
alt="図 13. 100個の値をpushしていったときのVec&lt;i32&gt;の容量。正確な数値は実装の詳細であり、Rustのほかのバージョンでは変わることがあります。" />
<figcaption aria-hidden="true"><strong>図 13.</strong>
100個の値を<code>push</code>していったときの<code>Vec&lt;i32&gt;</code>の容量。正確な数値は実装の詳細であり、Rustのほかのバージョンでは変わることがあります。</figcaption>
</figure>

## String：伸びるテキスト

`String`は、有効なテキストであることが保証されたバイトの`Vec`です。だから、両者は似た動き方をします。作って、追加して、文字列をつなげます。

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

**出力**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

`a + "-" + &b`を見てください。`+`は`a`を値として受け取るので、`a`はムーブされ、もう使えません。右辺は借用したテキストです。`format!`マクロなら手軽です。`println!`と同じように使え、新しい`String`を返し、何もムーブしません。

### なぜStringにインデックス指定できないのか

ほかの言語で`s[0]`と書いたことがあるでしょう。Rustはそれを許しません。

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**コンパイラのメッセージ**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

理由はUnicodeです。テキストはUTF-8で保存され、1文字が1〜4バイトを使います。0番目のバイトは、ある文字の半分かもしれません。`"héllo"`のバイト数と文字数を数えてみましょう。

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

**出力**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()`が数えるのは**バイト**です。`é`は2バイトです。文字を順に処理するには`.chars()`を使います（アクセント付きの文字を2つの部分に分けて書いたものは、2文字と数えます）。範囲でスライスする（`&s[0..2]`）のは、バイトの位置が確かなときだけにしてください。文字を真ん中で切るスライスはパニックします。ここで厳しくしておくことで、テキストにまつわるバグがひとまとめに防がれます。

## HashMap：キーで検索する

`HashMap<K, V>`は、型`K`のキーと型`V`の値の組を保存します。キーで値を求めると、すばやく見つかります。ほかの言語で辞書やマップ、オブジェクトと呼ばれているものです。

プレリュードには入っていないので、`use`で取り込みます。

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

**出力**

``` text
Some(36)
None
2
Some(37)
```

キーが存在しないこともあるので、`get`は`Option`を返します。すでにあるキーを挿入すると、値が置き換わります。ここでのキーは所有権を持つ`String`なので、`insert`はそれを受け取ります。マップが所有者になるのです。

### entryで数える

「このキーのカウントに1を足す。新しいキーなら0から始める」という作業は、とてもよくあります。`entry`メソッドなら、1行でできます。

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

**出力**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

肝心の行を、区切って読みましょう。`counts.entry(word)`はキーを探します。`.or_insert(0)`は、キーが新しければ`0`を入れ、どちらの場合でも、値への可変参照を返します。そこへ`*`と`+= 1`で1を足します。

> **注意.**
>
> `HashMap`には**決まった順序がありません**。ループで出力すると、実行のたびに順序が変わることがあります。順序が大切なときは、この例のように、先に要素を`Vec`に集めて並べ替えましょう。

> **ほかの言語から来た方へ.**
>
> - **Python：**
>   `Vec`は`list`、`HashMap`は`dict`に当たります。Pythonの`dict`は挿入順を覚えていますが、Rustの`HashMap`は覚えていません。並べ替えた`Vec`は、`sorted(d.items())`に似ています。
> - **JavaScript：**
>   `Vec`は`Array`、`HashMap`は`Map`に当たります。Rustのリストは、1つの型しか持てません。
> - **JavaとC#：**
>   `Vec<T>`は`ArrayList<T>`／`List<T>`、`HashMap<K, V>`は`HashMap`／`Dictionary`に当たります。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、リストから50より大きい点数だけを残し、その個数を出力します。行を正しい順に並べましょう。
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

## 試してみましょう

> **試してみましょう.**
>
> 1.  `scores`の最後の要素を取り出す行を足してみましょう：`let last = scores.pop();`。`last`の型は何ですか。
> 2.  数え上げの例で、単語ではなく、1つの単語の**文字**を数えてみましょう。`.chars()`を使います。
> 3.  `String`に`let c = s.chars().nth(0);`を試してみましょう。何が返りますか。
> 4.  `for x in &v`のループの中に`v.push(4)`を入れて、エラーを読んでみましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> 名前から電話番号を引くマップを持ち、3件を追加してから、2つの名前（存在するものと存在しないもの）を検索するプログラムを書きましょう。存在しない名前には、`match`を使って`not found`と出力します。
>
> 発展課題：`fn longest(words: &[String]) -> Option<&String>`を書きましょう。いちばん長い単語を返し、リストが空なら`None`を返します。

## 理解度チェック

> **理解度チェック.**
>
> 1.  `Vec::get(i)`は何を返しますか。`v[i]`とはどう違いますか。
> 2.  `for x in v`のあとで`v`が使えなくなるのはなぜですか。`v`を残すには、どう書きますか。
> 3.  Rustが`my_string[0]`を許さないのはなぜですか。
> 4.  `*counts.entry(word).or_insert(0) += 1;`は何をしますか。
> 5.  `HashMap`を出力する前に並べ替えたほうがよいのはなぜですか。
> 6.  *[第7](07-enums-and-match.md)章より：* `Option<T>`の2つのバリアントは何ですか。
> 7.  *[第5](05-borrowing.md)章より：*
>     `Vec`の要素への参照を持っているあいだ、その`Vec`に`push`できないのはなぜですか。
>
> [解答は巻末にあります。](answers.md#answers-08-collections)

> **まとめ.**
>
> - `Vec<T>`は伸びるリストです。要素がないのが普通のことなら、`get`を使います。
> - `String`は、UTF-8で保存された、伸びるテキストです。数でインデックス指定はできませんが、`chars()`で順に処理できます。
> - `HashMap<K, V>`は、キーで値を検索します。数えたりグループ分けしたりするには、`entry(...).or_insert(...)`を使います。
> - コレクションは、要素を所有します。要素を奪わずに読んだり変更したりするには、借用（`&`、`&mut`）します。
