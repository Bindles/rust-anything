<!-- i18n: source=c739cd00 status=draft -->

# 構造体とメソッド

<div class="lede">

ほとんどのプログラムでは、数値とテキストだけでは足りません。銀行口座には、持ち主と残高があります。本には、タイトルとページ数があります。*構造体*（struct）を使うと、関連する値を1つの名前のもとにまとめ、振る舞いを持たせることができます。

</div>

> **この章で学ぶこと.**
>
> - 構造体を定義し、その値を作る方法。
> - デバッグのために、構造体を表示する方法。
> - `impl`で、メソッド（method）と関連関数（associated function）を足す方法。
> - `&self`、`&mut self`、`self`が、所有権と借用にどうつながるか。

## 構造体にデータをまとめる

**構造体**は、自分で設計する型です。**フィールド**（field）を、それぞれ名前と型をつけて並べます。

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**出力**

``` text
The Rust Programming Language has 560 pages
finished? false
```

値を作るには、構造体の名前を書き、すべてのフィールドに値を与えます。順番は自由です。フィールドには、ドットでアクセスします。

フィールドを変更するには、変数全体が`mut`でなければなりません。Rustでは、個々のフィールドだけを変更可能にすることはできません。

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**出力**

``` text
Dune (412 pages) finished: true
```

変数がフィールドと同じ名前のときは、名前を1回だけ書けます。これを、*フィールド初期化の省略記法*（field
init shorthand）と呼びます。

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**出力**

``` text
(3, 4)
```

### 構造体は、自分のフィールドを所有する

構造体は、その中にある値を*所有*します。上の`Book`は、`title`の文字列を所有しています。`Book`がドロップされると、`title`も一緒にドロップされます。[第4](04-ownership.md)章のルールは、すべてそのまま当てはまります。構造体をムーブすると、中身もすべてムーブされます。そして構造体が`Copy`になるのは、あなたがそう頼み、しかもすべてのフィールドが`Copy`のときだけです。

## 構造体を表示する

`println!("{}", book)`を試すと、コンパイルできません。`Book`をどんな見た目にしたいのか、Rustにはわからないからです。デバッグ用には、構造体の上に1行、`#[derive(Debug)]`を足します。これは、コードを書く仕事をコンパイラに頼むための指示です。そのうえで`{:?}`を使います。複数の行に広げた形で見たいときは、`{:#?}`を使います。

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**出力**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## メソッド

**メソッド**は、構造体に属する関数です。メソッドは、`impl`ブロック（*implementation*、つまり実装の略）の中に書きます。メソッドの最初の引数は常に`self`で、メソッドを呼び出した対象の値を表します。

> **まず予想しましょう.**
>
> このコードには、`area`というメソッドがあります。実行する前に、何が表示されるか考えましょう。`self`の書き方が3通りあります。それぞれ、どんな意味だと思いますか。

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**出力**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

メソッドは、ドットで呼び出します。`big.area()`のようにです。Rustが、`big`を`self`として渡してくれます。`self`の3つの形は、所有権のルールを別の形で表したものです。

| 書き方      | 意味                                               | 章  |
|-------------|----------------------------------------------------|-----|
| `&self`     | 値を**読む**ために借用します。                     | 5   |
| `&mut self` | 値を**変更する**ために借用します。                 | 5   |
| `self`      | 値を**受け取ります**。呼び出し元は、値を失います。 | 4   |

ほとんどのメソッドは、`&self`を使います。メソッドが値を変更するときは、`&mut self`を使います。`self`を使うことはまれで、たとえば、メソッドが値を別のものに変えるときです。

## 関連関数

`impl`ブロックの中にある、`self`を**持たない**関数は、*関連関数*です。型の名前と`::`を使って呼び出します。典型的な例は、値を作る関数で、たいてい`new`という名前がつきます。すでに1つ使っています。`String::from`です。

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**出力**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

`impl`ブロックは、いくつでも持てます。関連する関数をまとめるのに便利です。

> **ほかの言語から来た方へ.**
>
> - **Python：**
>   `&self`は`self`に似ていますが、Rustでは、メソッドがそれを読むのか、変更するのか、消費するのかを明示します。`__init__`はありません。構造体はフィールドを与えて作り、`new`は慣例にすぎません。
> - **JavaScriptとJava：**
>   Rustには、クラスも継承もありません。構造体がデータを持ち、`impl`がメソッドを足します。型の間で振る舞いを共有するには、[第10](10-traits-and-generics.md)章で*トレイト*（trait）を使います。
> - **CとC++：**
>   構造体はCの構造体に似ていて、`impl`はメンバー関数に似ています。隠れたポインタはなく、`&self`は明示されます。

## タプル構造体

構造体には、名前のないフィールドを持たせることもできます。全体には名前があると便利だけれど、部品の名前は要らない、というときに役立ちます。

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**出力**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters`と普通の`f64`は別の型なので、距離が期待されている場所に、ただの数値をそのまま渡すことはできません。

## 行を正しい順に並べましょう

> **行を正しい順に並べましょう.**
>
> このプログラムは、`increment`というメソッドを持つ`Counter`を定義し、それを使います。行を正しい順に並べましょう。
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## 試してみましょう

> **試してみましょう.**
>
> 1.  `Book`に`#[derive(Debug)]`を足して、`{:#?}`で表示しましょう。
> 2.  `Book`に、`fn is_long(&self) -> bool`というメソッドを足しましょう。500ページを超えると`true`を返します。
> 3.  `grow`が`&mut self`ではなく`&self`を取るように変えて、エラーを読みましょう。
> 4.  `Book`に、`fn finish(&mut self)`を足しましょう。`finished`を`true`にします。

## 作ってみましょう

> **作ってみましょう.**
>
> `owner: String`と`balance: i64`を持つ`BankAccount`構造体を作りましょう。
>
> - `BankAccount::new(owner: &str) -> BankAccount`は、残高`0`で始めます。（`owner.to_string()`を使います。）
> - `deposit(&mut self, amount: i64)`は、残高に足します。
> - `withdraw(&mut self, amount: i64) -> bool`は、残高から引き、お金が足りるときに限って`true`を返します。足りないときは、何も変更せずに`false`を返します。
> - `describe(&self) -> String`は、`Ada: 80`のようなテキストを返します。（`format!("{}: {}", ...)`を使います。`println!`と同じように使えますが、`String`を返します。）
>
> 口座を1つ作り、何回か入金し、1回は失敗する引き出しを行い、結果を表示しましょう。

## 理解度チェック

> **理解度チェック.**
>
> 1.  メソッドと関連関数の違いは何ですか。
> 2.  最初の引数の3つの形は何で、それぞれ所有権にとってどんな意味がありますか。
> 3.  `{:?}`が使えるようにするには、構造体の上に何を足しますか。
> 4.  構造体の1つのフィールドだけを、変更可能にできますか。
> 5.  *[第5](05-borrowing.md)章から：*`big`が普通の`let`で作られているとき、`big.grow(5)`を呼べないのはなぜですか。
> 6.  *[第4](04-ownership.md)章から：*関数が`book: Book`を値で受け取るとき、あなたの変数はどうなりますか。
>
> [解答は巻末にあります。](answers.md#answers-06-structs-and-methods)

> **まとめ.**
>
> - 構造体は、名前のついたフィールドを1つの型にまとめます。中にあるものを所有します。
> - `#[derive(Debug)]`で、`{:?}`と`{:#?}`を使って表示できるようになります。
> - メソッドは`impl`ブロックの中にあります。`&self`は読み、`&mut self`は変更し、`self`は消費します。
> - `new`のように`self`を持たない関数は、`::`で呼び出します。
