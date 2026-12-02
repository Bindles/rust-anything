<!-- i18n: source=c739cd00 status=draft -->

# Struct’lar ve metotlar

<div class="lede">

Sayılar ve metin çoğu program için yeterli değildir. Bir banka hesabının sahibi ve bakiyesi vardır.
Bir kitabın başlığı ve sayfa sayısı vardır. *Struct* (alanları adlı bir tür), ilgili değerleri tek
bir ad altında toplamana ve ona davranış vermene izin verir.

</div>

> **Neler öğreneceksin.**
>
> - Bir struct nasıl tanımlanır ve ondan değerler nasıl oluşturulur.
> - Bir struct hata ayıklama için nasıl yazdırılır.
> - `impl` ile metotlar ve ilişkili fonksiyonlar nasıl eklenir.
> - `&self`, `&mut self` ve `self` biçimlerinin sahiplik ve ödünç almayla nasıl bağlantılı olduğu.

## Veriyi bir struct’ta toplamak

**Struct**, senin tasarladığın bir türdür. **Alanlarını** (field) sıralarsın; her birinin bir adı ve
bir türü vardır.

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

**Çıktı**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Bir değer yapmak için struct’ın adını yazar ve her alana bir değer verirsin; sıra fark etmez. Bir
alana nokta ile ulaşırsın.

Bir alanı değiştirmek için değişkenin tamamı `mut` olmalıdır. Rust, tek tek alanları
değiştirilebilir diye işaretlemene izin vermez.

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

**Çıktı**

``` text
Dune (412 pages) finished: true
```

Bir değişkenin adı bir alanın adıyla aynıysa adı bir kez yazabilirsin. Buna *alan başlatma kısayolu*
(field init shorthand) denir:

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

**Çıktı**

``` text
(3, 4)
```

### Struct alanlarına sahiptir

Bir struct, içindeki değerlere *sahiptir*. Yukarıdaki `Book`, `title` metnine sahiptir. `Book` yok
edildiğinde `title` da onunla birlikte yok edilir. [4](04-ownership.md). bölümdeki bütün kurallar
geçerlidir: bir struct’ı taşımak içindeki her şeyi taşır ve bir struct yalnızca bunu istersen ve her
alanı `Copy` ise `Copy` olur.

## Bir struct’ı yazdırmak

`println!("{}", book)` yazmayı denersen derlenmez, çünkü Rust bir `Book`’un nasıl görünmesini
istediğini bilmez. Hata ayıklamak için struct’ın üstüne bir satır ekle: `#[derive(Debug)]`. Bu,
derleyiciden kodu senin yerine yazmasını ister. Sonra `{:?}` kullan; birçok satıra yayılmış bir
biçim için `{:#?}` kullan.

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

**Çıktı**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Metotlar

**Metot** (method), bir struct’a ait bir fonksiyondur. Metotları bir `impl` bloğunun içine yazarsın
(*implementation*, yani uygulama sözcüğünün kısaltması). Bir metodun ilk parametresi her zaman
`self`’tir; bu, metodun çağrıldığı değeri temsil eder.

> **Önce tahmin et.**
>
> Bu kodda `area` adlı bir metot var. Çalıştırmadan önce ne yazdıracağını bul. `self`’in yazılış
> biçimlerine bak: üç tane var. Sence her biri ne anlama geliyor?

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

**Çıktı**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Bir metodu nokta ile çağırırsın: `big.area()`. Rust `big`’i senin yerine `self` olarak verir.
`self`’in üç biçimi, sahiplik kurallarının yeni bir kılığıdır:

| Yazılışı    | Anlamı                                | Bölüm |
|-------------|---------------------------------------|-------|
| `&self`     | Değeri **okumak** için ödünç al.      | 5     |
| `&mut self` | Değeri **değiştirmek** için ödünç al. | 5     |
| `self`      | Değeri **al**. Çağıran onu kaybeder.  | 4     |

Çoğu metot `&self` kullanır. Metot değeri değiştiriyorsa `&mut self` kullan; `self`’i ise nadiren
kullan: örneğin bir metot bir değeri başka bir şeye dönüştürüyorsa.

## İlişkili fonksiyonlar

Bir `impl` bloğundaki, `self` **almayan** fonksiyon bir *ilişkili fonksiyondur* (associated
function). Onu türün adıyla ve `::` ile çağırırsın. Her zamanki örnek, bir değer oluşturan ve
çoğunlukla `new` adı verilen fonksiyondur. Birini zaten kullandın: `String::from`.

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

**Çıktı**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

İstediğin kadar `impl` bloğu olabilir. İlgili fonksiyonları gruplamak için kullanışlıdırlar.

> **Başka bir dilden mi geliyorsun?.**
>
> - **Python:** `&self`, `self` gibidir; ama Rust, bir metodun onu okuduğunu, değiştirdiğini ya da
>   tükettiğini işaretler. `__init__` yoktur: bir struct alanlarıyla yapılır ve `new` yalnızca bir
>   gelenektir.
> - **JavaScript ve Java:** Rust’ta sınıf ve kalıtım yoktur. Bir struct veri tutar, `impl` ona metot
>   ekler. Türler arasında davranış paylaşmak için [10](10-traits-and-generics.md). bölümde
>   *trait*’leri (bir türün sahip olacağını vaat ettiği metotlar) kullanacaksın.
> - **C ve C++:** Bir struct, bir C struct’ına benzer ve `impl` üye fonksiyonlara benzer. Gizli bir
>   işaretçi yoktur: `&self` açıktır.

## Demet struct’lar

Bir struct’ın adsız alanları da olabilir. Bütün için bir ad yararlı, ama parçalar için adlar yararlı
değilse bu işe yarar.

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

**Çıktı**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` ile düz bir `f64` farklı türlerdir; bu yüzden bir mesafe beklenen yere çıplak bir sayı
veremezsin.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program `increment` metodu olan bir `Counter` tanımlar, sonra onu kullanır. Satırları sıraya
> koy.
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

## Dene

> **Dene.**
>
> 1.  `Book`’a `#[derive(Debug)]` ekle ve `{:#?}` ile yazdır.
> 2.  `Book`’a, 500 sayfanın üstünde `true` döndüren `fn is_long(&self) -> bool` metodunu ekle.
> 3.  `grow`’un `&mut self` yerine `&self` almasını sağla ve hatayı oku.
> 4.  `Book`’a `finished` alanını `true` yapan `fn finish(&mut self)` metodunu ekle.

## Kendin yap

> **Kendin yap.**
>
> `owner: String` ve `balance: i64` alanlarıyla bir `BankAccount` struct’ı yaz.
>
> - `BankAccount::new(owner: &str) -> BankAccount`, bakiyeyi `0` olarak başlatır.
>   (`owner.to_string()` kullan.)
> - `deposit(&mut self, amount: i64)` bakiyeye ekler.
> - `withdraw(&mut self, amount: i64) -> bool` bakiyeden çıkarır ve yalnızca yeterli para varsa
>   `true` döndürür. Aksi hâlde hiçbir şeyi değiştirmez ve `false` döndürür.
> - `describe(&self) -> String`, `Ada: 80` gibi bir metin döndürür. (`format!("{}: {}", ...)`
>   kullan; `println!` gibi çalışır ama bir `String` döndürür.)
>
> Bir hesap oluştur, birkaç para yatır, bir başarısız çekim dene ve sonuçları yazdır.

## Kendini sına

> **Kendini sına.**
>
> 1.  Bir metot ile bir ilişkili fonksiyon arasındaki fark nedir?
> 2.  İlk parametrenin üç biçimi nedir ve her biri sahiplik açısından ne anlama gelir?
> 3.  `{:?}` çalışsın diye bir struct’ın üstüne ne eklersin?
> 4.  Bir struct’ın yalnızca tek bir alanını değiştirilebilir yapabilir misin?
> 5.  *[5](05-borrowing.md). bölümden:* `big` düz `let` ile yapıldıysa `big.grow(5)` çağrısını neden
>     yapamazsın?
> 6.  *[4](04-ownership.md). bölümden:* Bir fonksiyon `book: Book` parametresini değer olarak
>     alıyorsa, senin değişkenine ne olur?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-06-structs-and-methods)

> **Özet.**
>
> - Bir struct, adlı alanları tek bir türde toplar. İçindekilere sahiptir.
> - `#[derive(Debug)]`, onu `{:?}` ve `{:#?}` ile yazdırmanı sağlar.
> - Metotlar `impl` bloklarında yaşar. `&self` okur, `&mut self` değiştirir, `self` tüketir.
> - `new` gibi `self` almayan fonksiyonlar `::` ile çağrılır.
