<!-- i18n: source=35654892 status=draft -->

# Trait’ler ve jenerikler: ilk adım

<div class="lede">

Şimdiye kadar her fonksiyon belirli bir türle çalıştı. Çoğu zaman aynı kodun birçok tür için
çalışmasını istersin: karşılaştırılabilen şeylerden oluşan herhangi bir listenin en büyüğünü bulmak
ya da adını söyleyebilen her şeyi yazdırmak gibi. Rust bunu jenerikler ve trait’lerle yapar. Burada
yalnızca ilk, yumuşak adımı atıyoruz.

</div>

> **Neler öğreneceksin.**
>
> - Jenerik fonksiyon nedir ve `T` ne demektir.
> - Trait nedir ve kendi türlerin için nasıl uygulanır.
> - Trait sınırıyla “bunu yapabilen her tür” nasıl söylenir.
> - Her zaman kullanacağın trait’ler: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Derleyici *yaşam süresinden* söz ettiğinde ne demek istiyor ve şimdilik ne yapmalısın.

## Jenerikleri zaten kullandın

Geriye bak: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. Açılı parantezlerin içindeki kısım
bir *tür parametresidir (type parameter)*. `Vec<T>`, her `T` için çalışan tek bir tanımdır. Buna
**jenerik (generic)** tür denir.

Jenerik fonksiyonlar da yazabilirsin. Önce, listedeki en büyük sayıyı bulan ve yalnızca `i32` için
çalışan bir fonksiyonla başla:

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

**Çıktı**

``` text
9
```

Her tür için çalışsın diye `i32` yerine bir tür parametresi yaz, `T`:

> **Önce tahmin et.**
>
> `i32` yerine `T` yazdık, başka hiçbir şeyi değiştirmedik. Derlenir mi? Türü bilinmeyen iki değeri
> karşılaştırmanın nesi yanlış olabilir?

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

**Derleyici ne diyor**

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

`T` *herhangi* bir tür olabilir ve her tür `>` ile karşılaştırılamaz. “Herhangi bir şey” anlamına
gelen bir tür, ne yapabilmesi gerektiğini söyleyene kadar hiçbir şey yapamaz. Derleyicinin `help`
satırı nasıl yapılacağını tam olarak gösteriyor: **`T`’yi bir trait ile sınırla**.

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

**Çıktı**

``` text
9
1.5
zebra
```

Artık tek bir fonksiyon tam sayılar, kayan noktalı sayılar ve metinler için çalışıyor.
`T: PartialOrd`, “sıralı biçimde karşılaştırılabilen her `T` türü” diye okunur. Bu koşulun adı
**trait sınırıdır (trait bound)**.

## Trait’ler: ortak davranış

Bir **trait**, bir türün sahip olacağını vaat ettiği metotların listesidir. Bu bir vaattir: *bu
trait’i uygulayan her türün şu metotları vardır.* Java, C# ya da TypeScript’ten arayüzleri
(interface) biliyorsan, trait buna çok yakındır.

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

**Çıktı**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` metodun imzasını sıralar. `impl Speak for Dog { ... }` “`Dog` bu sözü tutuyor”
der ve gövdeyi verir. Bir tür birçok trait uygulayabilir.

Şimdi `Speak` uygulayan **herhangi** bir türü kabul eden bir fonksiyon yaz:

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

**Çıktı**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` ile `<T: Speak>` aynı anlama gelir. Birincisi daha kısadır, ikincisi daha esnektir.
Rust her birini, gerçekten kullandığın her tür için özelleştirilmiş makine koduna çevirir. Bu yüzden
çalışma zamanında bir arama yapılmaz ve hız, her tür için elle yazdığın bir fonksiyonla aynıdır.
Bedel derleme sırasında ödenir: derlenecek daha çok kod ve daha büyük bir program. (Rust’ın kararı
çalışma zamanında verme yolu da var. O, sonraya kalsın.)

Bir trait *varsayılan* bir metot da içerebilir. Türler onu olduğu gibi kullanabilir ya da
değiştirebilir:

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

**Çıktı**

``` text
Hello, Ada!
```

## Her gün kullanacağın trait’ler

Standart kütüphane birçok trait tanımlar. Birkaçı hemen her programda görünür.

| Trait        | Sana ne verir                                                  | Nasıl edinirsin                    |
|--------------|----------------------------------------------------------------|------------------------------------|
| `Debug`      | `{:?}` ile yazdırma                                            | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                     | `#[derive(Clone)]`                 |
| `Copy`       | Taşıma yerine kopyalama (küçük, yalnızca yığında duran türler) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` ve `!=`                                                   | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>` ve benzerleri                                         | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | `{}` ile yazdırma                                              | Elle yazarsın                      |

`derive`, derleyiciden uygulamayı senin için yazmasını ister. İşte türetilmiş birkaç trait’i olan
bir tür:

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

**Çıktı**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

`Point` bir `Copy` türü olduğu için `let b = a;` taşımak yerine kopyalar ([4](04-ownership.md).
bölümle karşılaştır).

`Display` türetilemez, çünkü türünün nasıl görünmesi gerektiğini yalnızca sen bilirsin. Onsuz
`println!("{}", p)` bir hatadır:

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

**Derleyici ne diyor**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

O hâlde onu yaz:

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

**Çıktı**

``` text
(1, 2)
(1, 2)
```

`fmt` metodunun kalıbı hep aynıdır: `f`’nin içine `write!` ile yazarsın. Bir de bonus var: `Display`
uygulayan her tür `.to_string()` metodunu bedavaya alır.

> **Başka bir dilden mi geliyorsun?.**
>
> - **Java, C#, TypeScript:** trait bir arayüze benzer. Farklar: bir tür trait’i ayrı bir `impl`
>   bloğuyla alır ve standart kütüphanedeki bir tür için kendi trait’ini uygulayabilirsin.
> - **Python:** trait bir protokole ya da soyut taban sınıfa (abstract base class) benzer. `Display`
>   karşılığı `__str__`, `Debug` karşılığı `__repr__`, `PartialEq` karşılığı `__eq__`.
> - **C++:** jenerikler şablonlara (template) benzer, tek bir farkla: trait sınırı fonksiyon
>   yazılırken denetlenir, her kullanımda değil; bu yüzden hata mesajları kısadır. (C++20
>   concept’leri benzer bir şey yapar.)
> - **Go:** arayüze benzer, ama bir tür hangi trait’leri uyguladığını açıkça söyler.

## Yaşam sürelerine ilk bakış

Yakında *yaşam süreleri (lifetime)* hakkında bir hatayla karşılaşacaksın. Bunu acele içindeyken
değil, burada sakin bir açıklamayla görmek daha iyi.

> **Sonrası için.**
>
> Yaşam süreleri daha büyük bir konudur ve bu kitabın bu sayfadan fazlasına ihtiyacı yok. Yeni
> başlayan biri olarak onları nadiren yazacaksın.

İşte iki metinden uzun olanı döndüren bir fonksiyon:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Derleyici ne diyor**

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

Fonksiyon bir referans döndürüyor. Bir referans, yeterince uzun yaşayan bir şeye işaret etmelidir
([5](05-borrowing.md). bölüm). Derleyicinin bilmesi gerekir: cevap `a`’dan mı ödünç alınıyor,
`b`’den mi? Bunu ona, `'a` diye yazılan bir **yaşam süresi adıyla** söylersin. Anlamı şu: “sonuç,
geldiği girdilerden daha uzun yaşamaz.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Çıktı**

``` text
hello
```

Yaşam süresi, bir referansın ne kadar süre geçerli kaldığıdır; `'a` yalnızca onun adıdır. Bir
imzada, içeri giren referansları dışarı çıkan referansla bağlayan bir etikettir. Hiçbir şeyin ne
kadar yaşadığını değiştirmez. Yalnızca derleyiciye aralarındaki ilişkiyi söyler, böylece derleyici
kodunu denetleyebilir. Derleyici bir etiket istediğinde, yukarıdaki gibi önerdiği etiketi ekle. Bir
fonksiyonun girdileri arasında tam olarak bir referans varsa (ya da `&self` alan bir metotsa)
derleyici etiketi senin yerine doldurur. [5](05-borrowing.md). bölümdeki
`first_word(s: &str) -> &str` fonksiyonunun etiketsiz derlenmesinin nedeni budur.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program `Area` adında bir trait tanımlar, onu `Square` için uygular ve bir alan yazdırır.
> Satırları sıraya koy.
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

## Dene

> **Dene.**
>
> 1.  `Speak` uygulayan üçüncü bir tür ekle ve ona `announce` fonksiyonunu çağır.
> 2.  `Robot`’a `#[derive(Debug)]` ekle ve `{:?}` ile yazdır.
> 3.  `Point`’i `a == b` yanlış olacak biçimde değiştir, sonra `PartialOrd` türet ve `a < b` dene.
> 4.  `longest` fonksiyonunda `<'a>` kısmını sil ve hatayı yeniden oku. `help:` şimdi ne diyor?

## Kendin yap

> **Kendin yap.**
>
> `fn area(&self) -> f64` ve `fn name(&self) -> String` metotları olan `Shape` adında bir trait yaz.
> Onu `Circle { radius: f64 }` ve `Rect { w: f64, h: f64 }` için uygula. `circle: 78.5` gibi bir
> metin döndüren jenerik bir fonksiyon yaz: `fn describe<T: Shape>(shape: &T) -> String`.

## Kendini sına

> **Kendini sına.**
>
> 1.  `fn largest<T: PartialOrd>` içindeki `T` neyi temsil eder? `: PartialOrd` ne ekler?
> 2.  Trait nedir, tek cümleyle?
> 3.  `Debug` ile `Display` arasındaki fark nedir? Hangisini türetebilirsin?
> 4.  `#[derive(Clone, Copy)]` bir struct’ta neyi değiştirir?
> 5.  `'a` gibi bir yaşam süresi derleyiciye ne söyler?
> 6.  *[7](07-enums-and-match.md). bölümden:* `Option<T>` nedir?
> 7.  *[4](04-ownership.md). bölümden:* Taşıma ile kopyalama arasındaki fark nedir?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-10-traits-and-generics)

> **Özet.**
>
> - Jenerik bir fonksiyon ya da tür, birçok türle çalışmak için `T` gibi bir tür parametresi
>   kullanır.
> - Trait, bir türün sahip olacağını vaat ettiği metotlar kümesidir. `impl Trait for Type` vaadi
>   tutar.
> - Trait sınırı (`T: Speak` ya da `&impl Speak`), jenerik bir türün neyi yapabilmesi gerektiğini
>   söyler.
> - `derive` yaygın trait’leri senin için yazar. `Display`’i kendin yazarsın.
> - `'a` gibi bir yaşam süresi etiketi, içeri giren referansları dışarı çıkanla bağlar.
