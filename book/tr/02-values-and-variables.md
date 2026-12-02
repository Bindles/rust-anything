<!-- i18n: source=45a1d5c2 status=draft -->

# Değerler ve değişkenler

<div class="lede">

Bir program çoğunlukla dolaşan değerlerden oluşur: sayılar, metinler, evet ya da hayır cevapları. Bu
bölüm Rust’ın onları nasıl sakladığını, değişkenlerin sen söylemedikçe neden değişemediğini ve temel
türlerin neler olduğunu gösterir.

</div>

> **Neler öğreneceksin.**
>
> - `let` bir değişkeni nasıl oluşturur ve değişken neden varsayılan olarak değiştirilemez.
> - `mut`, gölgeleme ve `const` ne işe yarar.
> - Temel türler: tam sayılar, kayan noktalı sayılar, `bool`, `char`, demetler ve diziler.
> - Değerler `{}` ve `{:?}` ile nasıl yazdırılır.

## Değişkenler varsayılan olarak değiştirilemez

Bir değişkeni (variable) `let` ile oluşturursun. Bir değer aldıktan sonra o değeri korur.

> **Önce tahmin et.**
>
> Bu program derlenir mi? Derlenmezse derleyicinin neyden şikâyet edeceğini düşünüyorsun?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Derlenmez. Derleyicinin söylediği, önemli satırlara kısaltılmış hâliyle şöyle:

**Derleyici ne diyor**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Değiştirilemez* (immutable), “sonradan değiştirilemez” demektir. Rust’ta bir değişken, `mut`
anahtar sözcüğünü eklemediğin sürece değiştirilemezdir. Derleyici düzeltmeyi bile gösteriyor:
`let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Çıktı**

``` text
x is 5
x is 6
```

Bir dil neden değişiklik için senden izin istesin? Çünkü çoğu değişkenin hiç değişmesi gerekmez ve
kod okurken değişmeyen bir değişken, izlemen gereken bir şeyin eksik olması demektir. Koddaki bir
`mut` sana şunu söyler: *buna dikkat et.*

## Değerleri yazdırmak

`println!` içinde `{x}` gördün. Süslü parantezler içindeki bir değişken adı, o değişkenin değeriyle
değiştirilir. Süslü parantezleri boş da bırakabilir, değerleri metnin ardından sıralayabilirsin.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Çıktı**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}`, “ondalık noktadan sonra iki basamak” demektir. `{:>6}` altı karakter genişliğindeki bir
alanda sağa yaslar, `{:<6}` sola yaslar, `{:^6}` ortalar. Bunları ezberlemene gerek yok.
Gerektiğinde bakarsın.

Demetler ve diziler gibi düz metin biçimi olmayan değerler için `{:?}` kullan. `?`, “hata ayıklama
biçimi” (debug format) demektir: programcılar için tasarlanmış bir gösterim.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Çıktı**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Gölgeleme: aynı adlı yeni bir değişken

Zaten var olan bir adla `let` kullanarak yeni bir değişken oluşturabilirsin. Yeni olan eskisini
*gölgeler* (shadow): o satırdan itibaren ad, yeni değişkeni belirtir.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Çıktı**

``` text
3
```

İlk `spaces` bir metindir. İkinci `spaces` bir sayıdır. Gölgeleme, güzel bir adı korurken türü
değiştirmene izin verir. `mut` bunu yapamaz, çünkü `mut` ile işaretli bir değişken ömür boyu türünü
korur.

> **Dikkat.**
>
> `let x = 6;` ile `x = 6;` aynı şey değildir. Birincisi **yeni** bir değişken yapar. İkincisi
> eskisini **değiştirir** ve yalnızca `mut` ile çalışır.

## Sabitler

Bir `const`, bütün program için sabitlenmiş bir değerdir. Geleneğe göre adı büyük harflerle yazılır
ve bir türü olmak zorundadır.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Çıktı**

``` text
3600
```

Anlamı olan bir sayı için sabit kullan; böylece kimse `3600` sayısının nereden geldiğini merak etmek
zorunda kalmaz.

## Türler

Her değerin bir *türü* (type) vardır: değerin ne çeşit bir şey olduğunu söyler. Rust türü çoğu zaman
senin yerine bulur (*tür çıkarımı*, type inference); istersen iki nokta ile kendin de yazabilirsin:
`let x: i32 = 5;`.

**Tam sayılar** (integer) ondalığı olmayan sayılardır. Ad boyutu söyler: `i8`, `i16`, `i32`, `i64`,
`i128` işaretlidir (negatif olabilir). `u8`, `u16`, `u32`, `u64`, `u128` işaretsizdir (sıfır ve
üstü). Türü başka bir şey belirlemiyorsa tam sayı `i32` olur.

**Kayan noktalı sayılar** (float) ondalık noktası olan sayılardır: `f32` ve `f64`. Varsayılan tür
`f64`’tür.

**`bool`** mantıksal değerdir (boolean): `true` ya da `false`.

**`char`** tek tırnak içinde yazılan tek bir karakterdir: `'a'`, `'7'`, `'é'`, `'🦀'`. Bir `char`
dört bayttır, bu yüzden herhangi bir Unicode karakterini tutabilir.

Boyutlar gerçektir, onları ölçtük (Şekil 5). Bir `char` dört bayt, bir `bool` bir bayttır. `String`
ve `&str` türlerine dikkat et: çoğu tek sayıdan daha fazla yer kaplar, çünkü karakterlerinin nerede
olduğunu ve kaç tane olduğunu da hatırlarlar (`String` kapasitesini de tutar). Buna
[4](04-ownership.md). bölümde bakacağız.

<figure>
<img src="figures/type-sizes.svg"
alt="Şekil 5. Bayt cinsinden yaygın türlerin boyutu, std::mem::size_of ile ölçüldü. Turuncuyla gösterilen metin türleri çoğu sayıdan büyüktür, çünkü bir işaretçi ve bir uzunluk taşırlar." />
<figcaption aria-hidden="true"><strong>Şekil 5.</strong> Bayt cinsinden yaygın türlerin boyutu,
<code>std::mem::size_of</code> ile ölçüldü. Turuncuyla gösterilen metin türleri çoğu sayıdan
büyüktür, çünkü bir işaretçi ve bir uzunluk taşırlar.</figcaption>
</figure>

### Türler birbirine karışmaz

Rust bir sayı türünü sessizce başka birine dönüştürmez. Bir `i32` ile bir `i64` toplamak hatadır.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Derleyici ne diyor**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(Derleyici `i32 + i64` hakkında ikinci, benzer bir mesaj daha yazdırır. İlkini oku.) Dönüştürmek
için bunu `as` ile söylersin:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Çıktı**

``` text
15
44
3
```

Son iki satıra bak. `as` bilgi kaybedebilir. `300` sayısı `u8`’e sığmaz, bu yüzden sonuç başa
sararak `44` olur. `3.99`, `3` olur: ondalıklar kesilir. Dönüşümü bilerek yap ve nelerden
vazgeçtiğini bil.

> **Başka bir dilden mi geliyorsun?.**
>
> - **JavaScript:** Orada tek bir `number` türü var. Rust’ta birçok tür var ve seçimi sen yaparsın.
>   JavaScript’in `x | 0` hilesi bir sayıyı 32 bite sıkıştırır, ama değer yine sıradan bir `number`
>   kalır ve hileyi her hesaptan sonra tekrarlaman gerekir. Bir Rust `i32` her zaman 32 bittir.
> - **Python:** Orada tam sayılar hiç taşmaz. Rust’ta bir `i32`’nin sabit bir aralığı vardır. Hata
>   ayıklama derlemesinde (debug build) bu aralığı aşmak programı panikle durdurur. `--release` ile
>   yapılan yayın derlemesinde (release build) ise sessizce başa sarar, bu yüzden önemli olduğunda
>   aralığı kendin denetle.
> - **C ve C++:** Rust’ta sayı türleri arasında otomatik dönüşüm yoktur. Rust, bir değişkeni değer
>   almadan önce okumana da izin vermez.

## Demetler ve diziler

Bir **demet** (tuple), farklı türlerden birkaç değeri bir araya getirir. Boyutu sabittir. Bir
parçaya nokta ve sıra numarasıyla ulaşırsın; sayma sıfırdan başlar.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Çıktı**

``` text
Ada is 36
Ada / 36
```

`let (name, age, _) = person;` satırı demeti üç parçaya *açar*. `_`, “buna ihtiyacım yok” demektir.

Bir **dizi** (array) **aynı** türden birkaç değer tutar ve boyutu da sabittir. Bir öğeye köşeli
parantezle, yine sıfırdan başlayarak ulaşırsın.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Çıktı**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]`, “beş tane 0” demektir. Diziler büyüyemez. Büyüyen bir listeye ihtiyacın olduğunda
[8](08-collections.md). bölümde `Vec` kullanacaksın.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu satırlar `area = 12` yazdıran bir program oluşturur. Onları doğru sıraya koy.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Dene

> **Dene.**
>
> 1.  İlk örnekte `x`’i `mut` yap, sonra `x`’i üç kez değiştir.
> 2.  `x`’i gölgele: birincisi bir sayı, ikincisi `"five"` metni olsun. İkisini de yazdır.
> 3.  `let n: u8 = 256;` dene ve hatayı oku.
> 4.  `{:.2}` yerine `{:.0}` ve `{:.5}` yaz. `3.14159` ne olur?

## Kendin yap

> **Kendin yap.**
>
> Celsius cinsinden bir sıcaklığı Fahrenheit’a çeviren bir program yaz. `f = c * 9.0 / 5.0 + 32.0`
> formülünü kullan. İki sayı için de değişken kullanarak `100 C = 212 F` yazdır.
>
> İpucu: `f64` kullan ve sayıları ondalık noktayla yaz (`9` değil, `9.0`), çünkü Rust tam sayıları
> ve kayan noktalı sayıları karıştırmaz.

## Kendini sına

> **Kendini sına.**
>
> 1.  Bir değişkeni değiştirmene hangi anahtar sözcük izin verir?
> 2.  `mut` ile gölgeleme arasındaki fark nedir? Gölgelemeyi ne zaman kullanırsın?
> 3.  `let x = 2.5;` satırındaki `x`’in türü nedir? `let y = 7;` satırındaki `y`’nin türü nedir?
> 4.  `let total: i32 = 5 + 2.5;` derlenir mi? Neden?
> 5.  *[1](01-hello-cargo.md). bölümden:* Program üretmeden kodunu denetleyen komut hangisi?
> 6.  `println!` içinde `{:?}` ne yapar?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-02-values-and-variables)

> **Özet.**
>
> - `let` bir değişken yapar. `mut` eklemedikçe değiştirilemez.
> - Gölgeleme, eski bir adla yeni bir değişken yapar ve türü değiştirebilir.
> - Tam sayılar (`i32`, `u8`…), kayan noktalı sayılar (`f64`), `bool`, `char`, demetler ve diziler
>   temel türlerdir.
> - Rust sayı türlerini kendi kendine asla karıştırmaz. `as` kullan ve neyi kaybettiğini bil.
> - `{}` düz metin yazdırır. `{:?}` hata ayıklama biçimini yazdırır.
