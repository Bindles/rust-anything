<!-- i18n: source=73d54996 status=draft -->

# クロージャとイテレータ

<div class="lede">

カウンターを使ったループと`if`でも、プログラムは書けます。けれども多くのRustプログラマーは、もっと短い書き方を好みます。リストに何をしたいかを順番に書き表し、ループはRustに任せるのです。この書き方には、2つの考え方が登場します。クロージャと呼ばれる名前のない小さな関数と、イテレータです。

</div>

> **この章で学ぶこと.**
>
> - クロージャ（closure）とは何か、まわりの変数をどう使えるのか。
> - イテレータ（iterator）とは何か、`map`、`filter`、`sum`、`collect`がどう組み合わさるのか。
> - イテレータのコードが遅延評価されるのはなぜか。
> - `iter()`、`iter_mut()`、`into_iter()`の違い。

## クロージャ

**クロージャ**は、ほかのコードの途中に書く、名前のない小さな関数です。引数は縦線`| |`の間に書き、そのあとに本体が続きます。

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**出力**

``` text
5
42
```

型は省略できます。クロージャの使われ方から、Rustが型を割り出してくれるからです。複数行にしたいときは、関数と同じように波かっこを使います。

クロージャは、**まわりの変数を使う**こともできます。普通の関数にはできません。

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**出力**

``` text
15
30
```

クロージャは`factor`を借用して*キャプチャ*します。そのため、いつもの規則が当てはまります。クロージャが存在するあいだは、`factor`を変更できません。クロージャに所有権を持たせたいときは、縦線の前に`move`という語を置きます。これが必要になるのはおもにスレッドを始めるときなので、あとの章に回します。

クロージャは、ちょっとしたふるまいをあなたに求める別の関数に渡して使うのが普通です。いちばんよく知られているのが、次の節で見るイテレータのメソッドです。

## イテレータ

**イテレータ**は、要素を1つずつ渡してくれるものです。`for x in &v`の中で、すでに使っています。`for`ループは、要素がなくなるまで、イテレータに次の要素を求め続けます。

イテレータには便利なメソッドがたくさんあります。ここで示すのは、Rustでもっともよくあるパターンの*パイプライン*です。いくつかの要素から始めて、段階的に変えていき、結果を集めます（図
15）。

<figure>
<img src="figures/iterator.svg"
alt="図 15. イテレータのパイプライン。各ステップは小さな仕事を1つだけします。collectが結果を求めるまで、何も実行されません。" />
<figcaption aria-hidden="true"><strong>図 15.</strong>
イテレータのパイプライン。各ステップは小さな仕事を1つだけします。collectが結果を求めるまで、何も実行されません。</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**出力**

``` text
[20, 40, 60]
```

上から1つの文として読んでみましょう。*数を取り出し、偶数だけを残し、それぞれを10倍して、リストに集める。*

- `.iter()`は、各要素を**借用する**イテレータを始めます（そのため、それぞれの`n`は`&i32`です）。
- `.filter(|n| ...)`は、クロージャが`true`を返した要素だけを残します。ここでの`n`は`&&i32`です。`*n`で`&`が1つ外れ、`&i32`のままでも`%`が使えます。生の数値を取り出したいときは、次の例のように`**n`と書きます。
- `.map(|n| n * 10)`は、各要素を別のものに変えます。
- `.collect()`は、結果を新しいコレクションに集めます。型注釈の`Vec<i32>`が、どの種類かを教えています。

ほかにも、いつも使うメソッドがあります。

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**出力**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum`はすべてを足します。`count`は数えます。`find`は最初に一致したものを返しますが、見つからないかもしれないので`Option`で返します。`any`と`all`は、はい・いいえで答える問いに答えます。`enumerate`は各要素に位置を組み合わせ、`zip`は2つのリストを並べて同時にたどります。`take(2)`は2つ取ったところで止まります。

### イテレータは遅延評価される

`map`や`filter`のようなメソッドは、呼び出した時点では何も仕事をしません。*計画*を組み立てるだけです。仕事が行われるのは、`collect`や`sum`、`for`ループのように、結果を求めるものが現れたときだけです。

> **まず予想しましょう.**
>
> このプログラムは、中に`println!`を入れたイテレータを作り、「before
> collect」を表示してから、collectします。行はどんな順番で表示されるでしょうか。

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**出力**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

`collect`が呼ばれるまで、要素は1つも処理されませんでした。遅延評価は便利です。パイプラインはデータを1回なぞるだけで、ステップの間に一時的なリストも作りません。そのためリリースビルドでは、たいてい手で書いたループとほぼ同じ速さで動きます。

## イテレータを始める3つの方法

イテレータが要素をどう扱うかは、所有権に関わります。よく使う始め方は3つあります。

| メソッド                                | 渡されるもの                 | そのあとのリスト |
|-----------------------------------------|------------------------------|------------------|
| `.iter()`                               | `&T`：各要素の借用           | そのまま使える   |
| `.iter_mut()`                           | `&mut T`：各要素の可変な借用 | そのまま使える   |
| 所有している`Vec`に対する`.into_iter()` | `T`：要素そのもの            | **使い切られる** |

（*借用した*リストに対する`.into_iter()`は、`for x in &v`のように`&T`を渡し、リストには手を付けません。）特別な理由がなければ`.iter()`を使いましょう。`into_iter()`は、要素を取り出したいとき、たとえば`String`を新しいリストにムーブしたいときのためのものです。そのあと、元のリストはなくなります。これは[第4](04-ownership.md)章で学んだムーブと同じことです。

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**コンパイラのメッセージ**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

コンパイラは、*moved due to this method
call*（このメソッド呼び出しによってムーブされた）という注記で、原因の名前まで挙げています。直し方は、`.iter()`と`.map(|n| n.to_uppercase())`を使うことです。これなら各名前を借りるだけで済みます。

## クロージャで並べ替える

並べ替えは、クロージャを使うのにぴったりの場面です。

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**出力**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key`は、クロージャが計算した値を基準に並べ替えます。キーが等しい要素は、もとの順序を保ちます（そのため`kiwi`は`pear`の前に残ります）。`sort_by`は比べる2つの要素を渡してくれて、`b.cmp(a)`は順序を逆にします。

> **ほかの言語から来た方へ.**
>
> - **Python：**
>   `filter(...).map(...)`は、ジェネレーターのパイプラインやリスト内包表記に似ています。`[n * 10 for n in numbers if n % 2 == 0]`のようなものです。
> - **JavaScript：**
>   `.iter().filter().map().collect()`は`array.filter().map()`にあたります。違いは、Rustでは遅延評価されて、一時的な配列を作らないことです。
> - **Java：** `Stream` APIにあたります。**C#：** LINQにあたります。**C++：** rangesにあたります。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、各数を2乗して合計を表示します。行を正しい順に並べましょう。
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  最初のパイプラインのフィルターを、3より大きい数を残すように変えてみましょう。
> 2.  単語のリストを、`.map(|w| w.len())`で長さのリストに変えてみましょう。
> 3.  リストに対して`.iter().max()`と`.iter().min()`を使ってみましょう。どんな型を返しますか。それはなぜですか。
> 4.  前の章で書いた`for`ループを、イテレータのパイプラインに書き直してみましょう。

## 作ってみましょう

> **作ってみましょう.**
>
> `let text = "the quick brown fox jumps over the lazy dog";`が与えられたとき、次を表示するプログラムを書きましょう。
>
> 1.  3文字より長い単語がいくつあるか。
> 2.  `.split_whitespace().max_by_key(|w| w.len())`を使って、いちばん長い単語。
> 3.  単語を大文字にした`Vec<String>`。

## 理解度チェック

> **理解度チェック.**
>
> 1.  `|a, b| a + b`は何を意味しますか。
> 2.  関数にはできないのに、クロージャが外側で定義された変数を使えるのはなぜですか。
> 3.  イテレータが*遅延評価される*とは、どういう意味ですか。仕事が行われるのはいつですか。
> 4.  `Vec<String>`に対する`.iter()`と`.into_iter()`の違いは何ですか。
> 5.  `.collect()`は何を知る必要がありますか。それをどうやって伝えますか。
> 6.  *[第9](09-errors.md)章より：* `Err`に対して`?`は何をしますか。
> 7.  *[第8](08-collections.md)章より：* `get`は何を返しますか。
>
> [解答は巻末にあります。](answers.md#answers-11-closures-and-iterators)

> **まとめ.**
>
> - クロージャは、名前のない小さな関数です：`|x| x * 2`。まわりの変数を使えます。
> - イテレータのパイプラインは、`.iter()`で始まり、`map`や`filter`で要素を変え、`collect`や`sum`などで終わります。
> - イテレータは遅延評価されます。1回なぞるだけで、一時的なリストを作らず、リリースビルドではたいてい手書きのループと同じ速さです。
> - `.iter()`は借用し、`.iter_mut()`は可変で借用し、`.into_iter()`は要素を取り出してリストを使い切ります。
