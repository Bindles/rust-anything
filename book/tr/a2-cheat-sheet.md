<!-- i18n: source=768e7a61 status=draft -->

# Kopya kâğıdı

<div class="lede">

Kitaptaki her şey birkaç sayfada. Bir şeye bakmak için kullan. Bölümlerin yerini tutmaz.

</div>

## Değişkenler ve türler

| Ne istiyorsun                                   | Ne yazarsın                                              |
|-------------------------------------------------|----------------------------------------------------------|
| Değiştirilemez bir değişken                     | `let x = 5;`                                             |
| Değiştirilebilir bir değişken                   | `let mut x = 5;`                                         |
| Bir sabit                                       | `const MAX: u32 = 100;`                                  |
| Aynı adla yeni bir değişken (gölgeleme)         | `let x = x + 1;`                                         |
| Açıkça belirtilmiş bir tür                      | `let x: i64 = 5;`                                        |
| Sayılar arasında dönüştürme                     | `x as f64`                                               |
| Tam sayılar                                     | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Kayan noktalı sayılar                           | `f32 f64`                                                |
| Ötekiler                                        | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Bir demet ve parçaları                          | `let t = (1, "a");` `t.0` `t.1`                          |
| Üç öğeli bir dizi, beş sıfırdan oluşan bir dizi | `[1, 2, 3]`, `[0; 5]`                                    |

## Fonksiyonlar ve akış denetimi

| Ne istiyorsun                  | Ne yazarsın                                            |
|--------------------------------|--------------------------------------------------------|
| Bir fonksiyon                  | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Erken dönüş                    | `return x;`                                            |
| Koşul: if / else               | `if a > b { ... } else if a == b { ... } else { ... }` |
| Bir değer olarak if            | `let v = if ok { 1 } else { 2 };`                      |
| Sonsuza dek döngü, bir değerle | `let r = loop { break 5; };`                           |
| while döngüsü                  | `while n > 0 { n -= 1; }`                              |
| Bir aralık üzerinde for        | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| Bir liste üzerinde for         | `for x in &list { }`, `for x in &mut list { }`         |
| Geriye doğru                   | `for i in (0..5).rev() { }`                            |
| Bir yorum                      | `// text`                                              |

## Sahiplik ve ödünç alma

| Kural                       | Sözle                                                                                                                 |
|-----------------------------|-----------------------------------------------------------------------------------------------------------------------|
| Sahip                       | Her değerin tam olarak bir sahibi vardır.                                                                             |
| Taşıma                      | Sahip olunan bir değeri başka bir değişkene atamak ya da bir fonksiyona vermek onu taşır. Eski ad artık kullanılamaz. |
| Yok etme                    | Sahip kapsam dışına çıkınca değer yok edilir (drop).                                                                  |
| Kopya                       | Sayılar, `bool`, `char` ve bunlardan oluşan demetler taşınmaz, kopyalanır.                                            |
| Klon                        | `x.clone()` istendiğinde gerçek bir kopya yapar.                                                                      |
| Paylaşılan ödünç alma       | `&x`. Çok sayıda olabilir. Yalnızca okuma.                                                                            |
| Değiştirilebilir ödünç alma | `&mut x`. Yalnızca bir tane, ve yanında hiç `&` olamaz.                                                               |
| Ödünç almanın süresi        | Yapıldığı yerden son kullanımına kadar sürer.                                                                         |
| Sarkan referans yok         | Bir referans, işaret ettiği değerden uzun yaşayamaz.                                                                  |

| Parametre        | Anlamı                                                  |
|------------------|---------------------------------------------------------|
| `s: String`      | Sahipliği al.                                           |
| `s: &str`        | Metne bak. Yalnızca okuduğun metin için bunu tercih et. |
| `s: &mut String` | Değiştirmek için ödünç al.                              |
| `xs: &[i32]`     | Bir listeye ya da diziye bak.                           |

## struct’lar, enum’lar ve match

| Ne istiyorsun             | Ne yazarsın                                                               |
|---------------------------|---------------------------------------------------------------------------|
| Bir struct                | `struct P { x: i32, y: i32 }`                                             |
| Bir tane oluştur          | `let p = P { x: 1, y: 2 };`                                               |
| Bir metot                 | `impl P { fn len(&self) -> i32 { self.x } }`                              |
| Bir ilişkili fonksiyon    | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, `P::new()` diye çağrılır |
| Hata ayıklama için yazdır | `#[derive(Debug)]`, sonra `{:?}` ya da `{:#?}`                            |
| Bir enum                  | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`              |
| Desen eşleştirme          | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`        |
| match desenleri           | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                       |
| Yalnızca tek bir durum    | `if let Some(x) = opt { }`                                                |

## Option ve Result

| Elinde ne var                                  | Ne yazarsın                                           |
|------------------------------------------------|-------------------------------------------------------|
| Eksik olabilecek bir değer                     | `Option<T>`: `Some(x)` ya da `None`                   |
| Eksikse varsayılan                             | `opt.unwrap_or(0)`                                    |
| Başarısız olabilen bir sonuç                   | `Result<T, E>`: `Ok(x)` ya da `Err(e)`                |
| Hatayı yukarı ilet                             | `let x = thing()?;` (fonksiyon `Result` döndürmeli)   |
| Metni çözümle                                  | `"42".parse::<i32>()`                                 |
| Option’dan Result’a                            | `opt.ok_or("missing")`                                |
| Bir çökme (yalnızca testler ve denemeler için) | `.unwrap()`, `.expect("why")`                         |
| Başarısız olabilen bir `main`                  | `fn main() -> Result<(), Box<dyn std::error::Error>>` |

## Koleksiyonlar

| Ne istiyorsun       | Ne yazarsın                                                                  |
|---------------------|------------------------------------------------------------------------------|
| Bir liste           | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Güvenli öğe erişimi | `v.get(i)`, `Option<&T>` döndürür                                            |
| Uzunluk, son öğe    | `v.len()`, `v.pop()`                                                         |
| Metin               | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Metin oluştur       | `format!("{a}-{b}")`                                                         |
| Metnin karakterleri | `s.chars()` (asla `s[0]` değil)                                              |
| Bir karma tablo     | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Arama               | `m.get(&k)`, `Option<&V>` döndürür                                           |
| Karma tabloyla say  | `*m.entry(k).or_insert(0) += 1;`                                             |
| Sırala              | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Yineleyiciler ve kapanışlar

| Ne istiyorsun                                                   | Ne yazarsın                                                         |
|-----------------------------------------------------------------|---------------------------------------------------------------------|
| Bir kapanış                                                     | `\|x\| x * 2`                                                         |
| Ödünç alarak / değiştirilebilir ödünç alarak / değer olarak gez | `.iter()` / `.iter_mut()` / `.into_iter()`                          |
| Dönüştür                                                        | `.map(\|x\| x * 2)`                                                   |
| Bazılarını tut                                                  | `.filter(\|x\| **x > 3)` (`.iter()` üzerinde, referansa bir referans) |
| Topla                                                           | `.collect::<Vec<_>>()`                                              |
| Topla, say                                                      | `.sum::<i32>()`, `.count()`                                         |
| İlk eşleşme                                                     | `.find(\|x\| ...)`, `Option` döndürür                                 |
| Herhangi biri / hepsi                                           | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                    |
| Sıra ve öğe                                                     | `.enumerate()`                                                      |
| İki liste birlikte                                              | `a.iter().zip(b.iter())`                                            |

## Trait’ler ve jenerikler

| Ne istiyorsun                | Ne yazarsın                                                |
|------------------------------|------------------------------------------------------------|
| Jenerik bir fonksiyon        | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Bir trait                    | `trait Speak { fn speak(&self) -> String; }`               |
| Onu uygula                   | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Böyle her türü kabul et      | `fn f(x: &impl Speak)` ya da `fn f<T: Speak>(x: &T)`       |
| derive ile yaygın trait’ler  | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Kullanıcıya yönelik yazdırma | `impl std::fmt::Display for T { ... }`                     |
| Bir yaşam süresi etiketi     | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Yazdırma

| Biçim                               | Ne yazdırır                                          |
|-------------------------------------|------------------------------------------------------|
| `{}`                                | Düz metin (`Display` gerekir)                        |
| `{:?}` / `{:#?}`                    | Hata ayıklama biçimi / satırlara yayılmış hâli       |
| `{x}`                               | `x` değişkeni, satır içinde yazılmış                 |
| `{:.2}`                             | İki ondalık basamak                                  |
| `{:>6}` `{:<6}` `{:^6}`             | Altı sütunda sağa, sola, ortaya hizalı               |
| `{:04}`                             | Dört basamağa sıfırla doldurulmuş                    |
| `println!` / `print!` / `eprintln!` | Satır sonuyla / satır sonu olmadan / standart hataya |

## Modüller ve Cargo

| Ne istiyorsun                      | Ne yazarsın ya da çalıştırırsın                |
|------------------------------------|------------------------------------------------|
| Bir modül                          | `mod garden { pub fn plant() {} }`             |
| Bir dosyada modül                  | `mod garden;` ve kod `src/garden.rs` içinde    |
| Daha kısa adlar                    | `use garden::plant;`                           |
| Yeni bir proje                     | `cargo new name`                               |
| Hızlı denetle / çalıştır / test et | `cargo check` / `cargo run` / `cargo test`     |
| Programına argüman geçir           | `cargo run -- arg1 arg2`                       |
| Yayın derlemesi                    | `cargo build --release`                        |
| Bir kütüphane ekle                 | `cargo add name`                               |
| Biçimlendir / lint                 | `cargo fmt` / `cargo clippy`                   |
| Bir hatayı açıkla                  | `rustc --explain E0382`                        |
| Bir test                           | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
