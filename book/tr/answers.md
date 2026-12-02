# Cevaplar

<a id="answers-01-hello-cargo"></a>

## Bölüm 1: Merhaba, Cargo

1.  `rustc` tek dosya için derleyicidir. `cargo` derleme aracıdır: proje oluşturur, senin yerine
    `rustc`’yi çalıştırır, kütüphaneleri indirir ve testleri çalıştırır.
2.  `cargo check`.
3.  Bunun sıradan bir fonksiyon değil, bir makro olduğunu.
4.  `src/main.rs` dosyasının 7. satırı, 5. sütunu.
5.  Rust bir programı çalışmadan önce denetler; böylece bir hata sana daha sonra bir çökmeye değil,
    şimdi birkaç saniyeye mal olur. Hata varsa çalıştırılacak program yoktur.

<a id="answers-02-values-and-variables"></a>

## Bölüm 2: Değerler ve değişkenler

1.  `mut`, `let mut x = 1;` örneğindeki gibi.
2.  `mut`, bir değişkenin değerinin değişmesine izin verir; tür aynı kalır. Gölgeleme aynı adla yeni
    bir değişken oluşturur, bu yüzden tür değişebilir. Bir değeri başka bir biçime çevirmek için,
    örneğin metni sayıya, gölgeleme kullan.
3.  `x`, `f64` türündedir. `y`, `i32` türündedir.
4.  Hayır. `5` bir tam sayı, `2.5` bir kayan noktalı sayıdır ve Rust ikisini karıştırmaz. Sayıların
    da belirtilen türün de kayan noktalı olması için `let total: f64 = 5.0 + 2.5;` yaz.
5.  `cargo check`.
6.  Bir değeri hata ayıklama biçiminde yazdırır; bu biçim demetler, diziler ve başka birçok tür için
    çalışır.

**Satırları sıraya koy.** `width` ve `height`, `area`’dan önce gelir, çünkü `area` onları kullanır.
Geri kalan her şey `fn main() {` ile `}` arasında durur.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Çıktı**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Bölüm 3: Fonksiyonlar ve akış denetimi

1.  Derleyici `mismatched types` der: `i32` bekliyordu, `()` buldu. Noktalı virgülü kaldır; böylece
    `a * b` döndürülen ifade olur.
2.  `3`. Son satırda noktalı virgül yok, bu yüzden bloğun değeri odur.
3.  Hayır. `1..5` aralığı 5’ten önce durur. 5’i de katmak için `1..=5` kullan.
4.  Bir `if`’in koşulu `bool` olmalıdır. Rust sayıları doğru ya da yanlış saymaz; bu yüzden
    `if x = 5` gibi bir hata gözden kaçamaz.
5.  `x`’i gölgeler: ikinci `let` yeni bir değişken yapar ve eskisi gizlenir. Çalışır, çünkü
    gölgeleme yeni bir değişken oluşturur ve yeni değişkenin türü farklı olabilir.
6.  `let mut x = ...;` yaz.

**Satırları sıraya koy.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Çıktı**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Bölüm 4: Sahiplik

1.  Her değerin bir sahibi vardır. Aynı anda yalnızca bir sahip olabilir. Sahip kapsam dışına
    çıktığında değer yok edilir.
2.  Türü `Copy` ise `a`’yı hâlâ kullanabilirsin; tam sayı, kayan noktalı sayı, `bool` ya da `char`
    gibi. Öbekteki veriye sahipse, örneğin bir `String` ise kullanamazsın, çünkü `b`’ye taşındı.
3.  `.clone()` öbekteki veri dahil tam ve bağımsız bir kopya yapar. Taşıma yalnızca sahibi
    değiştirir, öbekteki hiçbir veriyi kopyalamaz.
4.  Sahibi kapsam dışına çıktığında; yani sahibin yaşadığı bloğu kapatan süslü parantezde.
    Taşındıysa yeni sahibin kapsamı belirler.
5.  `String` fonksiyonun içine taşınır. `name` artık `main` içinde kullanılamaz ve metin, geri
    döndürülmezse, `takes` bittiğinde yok edilir.
6.  `()`, yani “hiçbir şey”. Noktalı virgül son satırı bir deyime çevirir.

**Satırları sıraya koy.** `a`, klonlanmadan önce var olmalı; `b` de `push`’tan önce var olmalı (ve
`mut` olmalı).

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Çıktı**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Bölüm 5: Referanslar ve ödünç alma

1.  `&` salt okunur bir ödünç almadır ve birçok tane olabilir. `&mut` değeri değiştirmene izin verir
    ve aynı anda yalnızca bir tane olabilir; aynı anda yaşayan bir `&` de olamaz.
2.  Herhangi bir anda çok sayıda okuyan (`&`) ya da tek bir yazan (`&mut`) olabilir; ikisi asla bir
    arada olmaz.
3.  `first` okuyandır, `push` yazandır ve `first`, yazan başladıktan sonra kullanılır. `push` veriyi
    taşıyabilir; bu da `first` değişkenini serbest bırakılmış belleği gösterir halde bırakırdı.
4.  `&str`, yani programın içinde yaşayan bir metne referans.
5.  `&str` parametresi metin değişmezlerini, metin dilimlerini ve (`&` ile ödünç alınmış) bütün
    `String`’leri kabul eder. `&String` parametresi yalnızca bir `String` kabul eder.
6.  `String`, `a`’dan `b`’ye taşındı. Artık sahip `b`’dir ve `a` geçerli değildir.
7.  `()`, çünkü noktalı virgül onu bir deyim yapar. Fonksiyon başka bir şey vaat ettiyse bu bir tür
    hatasıdır.

**Satırları sıraya koy.** Önce fonksiyon gelir. `main`’in içinde `text`, `&mut` ile ödünç verilmeden
önce `mut` ile tanımlanmalı.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Çıktı**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Bölüm 6: Struct'lar ve metotlar

1.  Bir metodun ilk parametresi (bir biçimde) `self`’tir ve nokta ile çağrılır: `r.area()` gibi. Bir
    ilişkili fonksiyonda `self` yoktur ve `::` ile çağrılır: `Rectangle::new(3, 4)` gibi.
2.  `&self` okumak için ödünç alır, `&mut self` değiştirmek için ödünç alır, `self` ise sahipliği
    alır; bu yüzden çağıran değeri sonradan kullanamaz.
3.  `#[derive(Debug)]`.
4.  Hayır. Değişkenin tamamı ya `mut` olur ya da olmaz.
5.  `grow` değiştirilebilir bir referansa ihtiyaç duyar, bu da `let mut big` gerektirir. Düz bir
    `let`, değişkeni salt okunur yapar.
6.  Fonksiyonun içine taşınır ve, struct `Copy` olmadıkça ya da fonksiyon onu geri vermedikçe,
    değişkenin artık kullanılamaz.

**Satırları sıraya koy.** Önce struct, sonra onun `impl` bloğu, sonra `main` gelir.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Çıktı**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Bölüm 7: Enum'lar, Option ve match

1.  Olası her değerin bir kolu olmalıdır, yoksa kod derlenmez. İşe yarar, çünkü sonradan bir varyant
    eklediğinde derleyici, güncellenmesi gereken her `match`’i gösterir.
2.  `Some(5)`, içinde 5 sayısı olan bir kutudur. `None` boş bir kutudur. İkisinin de türü
    `Option<i32>` olur.
3.  Bunlar farklı türlerdir. `Option` boş olabilir ve Rust, içindeki sayıyı kullanabilmeden önce bu
    durumda ne yapacağına karar vermeni ister.
4.  Yalnızca tek bir desenle ilgilendiğinde ve gerisini yok saymak istediğinde.
5.  “Geri kalan her şey”. Her değerle eşleşir ve onu bir ada bağlamaz.
6.  `&self` değeri okumak için ödünç alır. `&mut self` değeri değiştirmek için ödünç alır.
7.  Bir tane; ve aynı anda hiçbir `&` referansı yaşayamaz.

**Satırları sıraya koy.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Çıktı**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Bölüm 8: Koleksiyonlar: Vec, String ve HashMap

1.  `v.get(i)` bir `Option` döndürür: `Some(&item)` ya da `None`. `v[i]` öğeyi döndürür; `i`
    aralığın dışındaysa panik yapar.
2.  Bir `Vec` üzerinde değer olarak yapılan `for` döngüsü onu alır (bir taşıma). Onun yerine ödünç
    almak için `for x in &v` yaz.
3.  Metin UTF-8’dir ve bir karakter birkaç bayt kullanabilir; bu yüzden tek bir indeks bir karakter
    anlamına gelmez. Bunun yerine `.chars()` kullan; eminsen bir bayt aralığı kullan.
4.  `word` için sayaca bir ekler; sözcük yeniyse sıfırdan başlar.
5.  Bir `HashMap`’in sabit bir sırası yoktur; bu yüzden çıktı çalıştırmalar arasında değişebilir.
6.  `Some(value)` ve `None`.
7.  `push`, öğeleri daha büyük bir bellek bloğuna taşıyabilir; böylece referans serbest bırakılmış
    belleği gösterebilir. Rust okuyan/yazan kuralını derleme zamanında uygular.

**Satırları sıraya koy.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Çıktı**

``` text
2
```

<a id="answers-09-errors"></a>

## Bölüm 9: Hataları ele almak

1.  Panik yazılım hataları içindir ve programı bitirir: bir `Vec`’in sonunu aşan bir indeks.
    `Result` ise çağıranın ele alması gereken beklenen başarısızlıklar içindir: sayı olmayan bir
    metni çözümlemek.
2.  Başarı için `Ok(T)`, başarısızlık için `Err(E)`.
3.  `Err` üzerinde, o hatayı hemen bulunduğu fonksiyondan döndürür. `Ok` üzerinde, içindeki değeri
    sana verir ve fonksiyon devam eder.
4.  `?` operatörünün hatayı döndüreceği bir yer olmalıdır. `main` varsayılan olarak `()` döndürür ve
    `()` bir hatayı tutamaz. Onu bir `Result` döndürecek şekilde değiştir.
5.  Sorun olmayan: bir testte, hızlı bir denemede ya da geçerli olduğunu bildiğin bir değişmez
    değerde. Sorun olan: kullanıcı girdisinde, dosya içeriğinde ya da ağ verisinde.
6.  `Option` “bir değer ya da hiçbir şey” der (`Some` / `None`). `Result` “bir değer ya da neyin
    ters gittiğini açıklayan bir hata” der (`Ok` / `Err`).
7.  `None`. `get` metodu bir `Option` döndürür ve 99. indekste öğe yoktur.

**Satırları sıraya koy.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Çıktı**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Bölüm 10: Trait'ler ve jenerikler: ilk adım

1.  `T` herhangi bir türü temsil eder. `: PartialOrd` onu `<` ve `>` ile karşılaştırılabilen
    türlerle sınırlar; fonksiyonun bunlardan ikisini karşılaştırabilmesini sağlayan da budur.
2.  Bir türün sağlamayı vaat ettiği metotların adlandırılmış listesi; böylece kod “bunlara sahip her
    tür” için yazılabilir.
3.  `Debug`, programcılar için olan biçimi (`{:?}`) yazdırır ve onu türetebilirsin. `Display`,
    kullanıcılar için olan biçimi (`{}`) yazdırır ve onu kendin yazmak zorundasın.
4.  Struct, atamada ve fonksiyonlara geçirilirken taşınmak yerine kopyalanır; böylece eski değişken
    kullanılabilir kalır. Alanlarının hepsinin de `Copy` olması gerekir.
5.  Döndürülen referansın hangi girdilerden ödünç aldığını söyler; böylece derleyici sonucun
    onlardan uzun yaşamadığını denetleyebilir. Hiçbir şeyin ne kadar yaşadığını değiştirmez.
6.  İki varyantı olan jenerik bir enum: `Some(T)` ve `None`.
7.  Taşıma sahibi değiştirir ve eski değişkeni kullanılamaz bırakır. Kopyalama, küçük, yalnızca
    yığında duran bir değeri çoğaltır ve ikisi de kullanılabilir kalır.

**Satırları sıraya koy.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Çıktı**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Bölüm 11: Kapanışlar ve yineleyiciler

1.  İki parametresi `a` ve `b` olan, toplamlarını döndüren bir kapanış.
2.  Bir kapanış, değişkenleri yapıldığı yerden yakalar; çoğunlukla onları ödünç alarak. Bir
    fonksiyonun böyle bir çevresi yoktur.
3.  `map` ve `filter` gibi metotlar yalnızca bir plan kurar. İş, bir şey sonuç istediğinde olur:
    `collect`, `sum` ya da bir `for` döngüsü gibi.
4.  `.iter()` her `String`’i ödünç alır (`&String`) ve listeye dokunmaz. `.into_iter()` her
    `String`’i listeden çıkarır ve listeyi tüketir.
5.  Hangi koleksiyonu kuracağını bilmesi gerekir. Ona bunu bir tür belirtimiyle
    (`let v: Vec<i32> = ...`) ya da turbofish ile (`.collect::<Vec<i32>>()`) söylersin.
6.  O hatayı hemen, içinde bulunduğu fonksiyondan döndürür.
7.  Bir `Option`: indeks ya da anahtar varsa `Some(&item)`, yoksa `None`.

**Satırları sıraya koy.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Çıktı**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Bölüm 12: Modüller, crate'ler ve testler

1.  Paket, Cargo’nun derlediği şeydir: içinde `Cargo.toml` olan bir klasör. Crate, onun içindeki tek
    bir program ya da kütüphanedir. Modül, bir crate içindeki adlı kod grubudur.
2.  Özel. Bir öğeyi modülün dışında görünür yapmak için önüne `pub` ekle.
3.  Bir adı kapsama getirir; böylece tam yol yerine kısa bir ad kullanabilirsin.
4.  `cargo add <name>`.
5.  Yalnızca testleri çalıştırdığında derlenen kodu işaretler; böylece test yardımcıları normal
    programına girmez.
6.  `T: PartialOrd` gibi, jenerik bir türün neyi yapabilmesi gerektiğini söyleyen koşul.
7.  Yineleyici boru hattını çalıştırır ve öğeleri `Vec` gibi yeni bir koleksiyonda toplar.

**Satırları sıraya koy.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Çıktı**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Bölüm 13: Proje: bir sözcük sayacı

1.  Metin alır ve bir değer döndürür; dosya ya da girdi yoktur. Bu yüzden bir test onu küçük bir
    metinle çağırıp sonucu karşılaştırabilir. `main` dosya okur ve yazdırır, bunu denetlemek daha
    zordur.
2.  Metni yalnızca okur. `&str` ödünç alır; böylece çağıran sahipliği korur ve bir metin değişmezi,
    bir `String` ya da bir dilim verebilir.
3.  Eşitliği bozar. İki öğe sayıya göre eşit çıkarsa `then` onları bunun yerine sözcüğe göre
    karşılaştırır.
4.  Her şey çalıştı ve döndürülecek değer yok. `Ok` başarı varyantıdır, `()` ise “hiçbir şey”
    demektir.
5.  `fs::read_to_string(path)?` bir `Err` döndürür ve `?` bu hatayı `main`’den döndürür; böylece
    program hatayı yazdırır ve başarısızlık koduyla çıkar.
6.  Değere sahip olmadan onu kullanabilmesi demektir. Sahip değeri elinde tutar, ödünç alma
    fonksiyon döndüğünde biter.
7.  Hayır. `word` karma tabloya taşındı, artık ona tablo sahip. `String`, `Copy` değildir.
