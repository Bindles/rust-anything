<!-- i18n: source=5a18260a status=draft -->

# Enum’lar, Option ve match

<div class="lede">

Bir struct “bir değerin *şu, şu ve şu* olduğunu” söyler. Bir enum ise “bir değerin *şu ya da bu ya
da öbürü* olduğunu” söyler. `match` ile birlikte enum’lar, başka dillerin `null`’a, bayraklara ve
yorumlara bıraktığı işi Rust’ta açıkça söylemenin yoludur.

</div>

> **Neler öğreneceksin.**
>
> - İçinde veri olan ve olmayan bir enum nasıl tanımlanır.
> - `match` bir eylemi nasıl seçer ve neden her durumu kapsaması gerekir.
> - `Option` nedir ve Rust `null`’dan nasıl kaçınır.
> - `if let` tek bir durumu nasıl ele alır.

## Çeşitler arasında seçim yapmak

Bazı değerler birkaç ayrı çeşitten biri olarak gelir. Bir trafik ışığı kırmızı, sarı ya da yeşildir.
Bir madeni para penny, nickel, dime ya da quarter’dır. Bir **enum** (*enumeration*, yani sıralama
sözcüğünün kısaltması; birkaç seçenekten biri olan tür) çeşitleri sıralar. Her çeşide **varyant
(variant)** denir.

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

**Çıktı**

``` text
stop
slow down
go
```

Bir varyantı enum’un adı ve `::` ile yazarsın, örneğin `Light::Red`. `Light` türünden bir değer bu
üçünden tam olarak biridir; ne ikisidir ne de başka bir şeydir.

## match

`match`, bir değeri **desenlerle (pattern)** yukarıdan aşağı karşılaştırır. Uyan ilk desenin kodu
çalışır (Şekil 11). Her satıra *kol (arm)* denir: bir desen, `=>` ve bir ifade. `match` de bir
ifadedir, yani bir değer verir.

<figure>
<img src="figures/match.svg"
alt="Şekil 11. match nasıl seçer. Değeri yukarıdan aşağı her desenle sınar ve uyan ilk desen kazanır. Bir durum eksikse kod derlenmez." />
<figcaption aria-hidden="true"><strong>Şekil 11.</strong> match nasıl seçer. Değeri yukarıdan aşağı
her desenle sınar ve uyan ilk desen kazanır. Bir durum eksikse kod derlenmez.</figcaption>
</figure>

### match her durumu kapsamalı

> **Önce tahmin et.**
>
> Bu `match`’te `Dime` için bir kol yok. Derleyicinin ne yapacağını sanıyorsun?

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

**Derleyici ne diyor**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

Derleyici programı reddeder. Bir `match` **eksiksiz (exhaustive)** olmalıdır: olası her değer için
bir kol gerekir. Bu bir armağandır. Sonradan bir enum’a yeni bir varyant eklediğinde derleyici,
programda artık bir boşluğu olan her `match`’i sana gösterir (`_` koluyla bitmiyorsa; o kol sorunu
gizler). Birini unutman mümkün değil.

“Geri kalan her şey” demek için `_` desenini kullan:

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

**Çıktı**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Burada birkaç yeni desen var: `1 | 2 | 3` “1 ya da 2 ya da 3” demektir, `4..=10` bir aralıktır,
`x if x % 2 == 0` ise değeri `x`’e bağlar ve bir koşul ekler (buna *koruma koşulu (guard)* denir).
`_` her şeyle eşleşir.

## Veri taşıyan varyantlar

Asıl güç, bir varyantın değerler tutabilmesidir. Her varyant farklı şeyler tutabilir.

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

**Çıktı**

``` text
saying: hello
moving by 3,-1
bye
```

`Command::Say(text)` kolunda desen veriyi *paketten çıkarır* ve ona bir ad verir. Metne yalnızca
değer gerçekten bir `Say` olduğunda ulaşabilirsin. Birçok dilde bunun için bir sınıf hiyerarşisi ya
da “çeşit” diye bir alanı ve yalnızca bazı çeşitlerde anlamlı olan başka alanları olan bir struct
kullanırdın. Burada derleyici, yanlış olanı asla okumamanı sağlar.

Enum’ların da, tıpkı struct’lar gibi, bir `impl` bloğunda metotları olabilir.

## Option: null’ın sonu

Birçok dilde özel bir değer vardır: `null`, `None` ya da `nil`. Herhangi bir değişken bunu gizlice
tutuyor olabilir. Yanlışlıkla kullanılması, çökmelerin ünlü bir kaynağıdır. Rust’ta `null` yoktur.
Bunun yerine standart kütüphane “bir değer olabilir, olmayabilir” fikri için bir enum tanımlar:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T`, herhangi bir türün yerini tutar. Bir `Option<i32>` değeri ya içinde bir sayı olan bir kutudur
(`Some(5)`) ya da boş bir kutudur (`None`) (Şekil 12). Önüne `Option::` yazman gerekmez: `Some` ve
`None` her yerde kullanılabilir.

<figure>
<img src="figures/option.svg"
alt="Şekil 12. Option, boş olabilen bir kutudur. Rust, içine bakmadan önce iki durumu da ele almanı ister." />
<figcaption aria-hidden="true"><strong>Şekil 12.</strong> Option, boş olabilen bir kutudur. Rust,
içine bakmadan önce iki durumu da ele almanı ister.</figcaption>
</figure>

Cevap bulamayabilecek bir fonksiyon bir `Option` döndürür:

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

**Çıktı**

``` text
found 4
no even number
```

`match` eksiksiz olduğu için çağıran `None`’ı **mutlaka** ele almalıdır. Üstelik bir `Option<i32>`
değerini sanki bir `i32` değeriymiş gibi kullanamazsın:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Derleyici ne diyor**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Bütün hile bu. “Eksik olabilir” durumu türün bir parçasıdır; bu yüzden değer kullanılabilir olmadan
önce onunla ilgilenmek zorundasın. Rust’ta bir `String` asla null olamaz. Bir şey yok olabiliyorsa
türü `Option<String>` der ve derleyici seni buna zorlar.

> **Başka bir dilden mi geliyorsun?.**
>
> - **JavaScript, Python, Java, C#:** Orada herhangi bir nesne değişkeni `null` ya da `None`
>   olabilir ve bunu çöktüğünde öğrenirsin. Rust’ta yalnızca bir `Option` boş olabilir ve derleyici
>   her kullanımı denetler.
> - **C ve C++:** `Option<&T>` türünü, ya geçerli ya da null olan bir işaretçi gibi düşün; derleyici
>   de null denetimini zorunlu kılar.

## Option için kısayollar

Her `Option` için tam bir `match` yazmak uzar. Üç kısayol çoğu durumu karşılar.

**`if let`**, tek bir desen için kod çalıştırır ve gerisini yok sayar:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Çıktı**

``` text
hello, Ada
```

**`unwrap_or`**, kutu boşsa bir varsayılan değer verir:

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

**Çıktı**

``` text
best = 90
best = 0
```

**`unwrap` ve `expect`** değeri dışarı alır, kutu boşsa da **programı çökertir**. Hızlı denemelerde
ya da değerin orada olduğundan emin olduğunda sorun değil. Dış dünyadan gelen değerler için
kullanma. Bunun yerine neyi kullanacağını [9](09-errors.md). bölüm gösterir.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program `Red` için `stop`, başka her şey için `go` yazdırır. Satırları sıraya koy.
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

## Dene

> **Dene.**
>
> 1.  İlk örneğe `Light::Flashing` varyantını ekle ve hatayı oku. Hangi satırı gösteriyor?
> 2.  `Command` örneğine bir `Shout(String)` varyantı ekle ve derleyicinin kaç yeri güncellemeni
>     zorunlu kıldığına bak.
> 3.  `n` değerini yazdırmak için `if let Some(n) = first_even(&[2, 4])` kullan.
> 4.  `first_even(&[1, 3])` sonucunda `.unwrap()` dene ve panik mesajını oku.

## Kendin yap

> **Kendin yap.**
>
> `Circle(f64)` (yarıçap), `Rect { w: f64, h: f64 }` ve `Square(f64)` varyantlarıyla bir `Shape`
> enum’u yaz. `match` kullanan bir `area(&self) -> f64` metodu ekle. Daire için
> `std::f64::consts::PI * r * r` kullan.
>
> Sonra en büyük alanı döndüren, liste boşsa `None` döndüren
> `fn largest_area(shapes: &[Shape]) -> Option<f64>` fonksiyonunu yaz.

## Kendini sına

> **Kendini sına.**
>
> 1.  `match` ifadesinin *eksiksiz* olması ne demek? Bu neden işe yarar?
> 2.  `Some(5)` ile `None` arasındaki fark nedir?
> 3.  Bir `Option<i32>` değerini neden bir `i32` değerine ekleyemezsin?
> 4.  Hangi durumda `match` yerine `if let` seçersin?
> 5.  Bir desende `_` ne anlama gelir?
> 6.  *[6](06-structs-and-methods.md). bölümden:* `&self` ile `&mut self` arasındaki fark nedir?
> 7.  *[5](05-borrowing.md). bölümden:* Bir değere aynı anda kaç tane `&mut` referans yaşayabilir?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-07-enums-and-match)

> **Özet.**
>
> - Enum, birkaç varyanttan biri olan bir değerdir; bir varyant veri taşıyabilir.
> - `match` bir değeri desenlerle karşılaştırır ve her durumu kapsamak zorundadır.
> - `Option<T>`, `Some(value)` ya da `None` olur. Rust’ta `null` yoktur.
> - `if let` tek bir durumu ele alır. `unwrap_or` varsayılan bir değer verir. `unwrap`, `None`
>   olduğunda çöker.
