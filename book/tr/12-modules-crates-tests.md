<!-- i18n: source=611137c1 status=draft -->

# Modüller, crate’ler ve testler

<div class="lede">

Tek dosyalı ve elli fonksiyonlu bir programı okumak zordur. Bu bölüm kodu modüllere ve dosyalara
nasıl böleceğini, başkalarının kütüphanelerini nasıl kullanacağını ve kodu korkmadan değiştirebilmen
için testleri nasıl yazacağını gösterir.

</div>

> **Neler öğreneceksin.**
>
> - `mod`, `pub` ve `use` kodu nasıl düzenler.
> - Bir program birkaç dosyaya nasıl bölünür.
> - `cargo add` ile bir kütüphane (bir *crate*) nasıl eklenir.
> - `cargo test` ile testler nasıl yazılır ve çalıştırılır.

## Duyacağın sözcükler

- Bir **paket (package)**, `cargo new` komutunun yaptığı şeydir: içinde `Cargo.toml` olan bir
  klasör.
- Bir **crate**, bir derleme birimidir (Rust’ın derlediği en küçük bütün): ya bir program
  (`src/main.rs` dosyasından başlayan *çalıştırılabilir crate*, binary crate) ya da bir kütüphane
  (`src/lib.rs` dosyasından başlayan *kütüphane crate’i*, library crate). Bir paket bir ya da daha
  çok crate içerir.
- Bir **modül (module)**, bir crate içindeki adlı kod grubudur.

## Modüller

Bir modül ilişkili öğeleri gruplar ve bunlardan hangilerinin dışarıdan görüneceğine karar verir.
Birini `mod` ile yazarsın:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Çıktı**

``` text
planted beans
carrot
```

Modüller bir ağaç oluşturur (Şekil 16). Ağaçta, bir yoldaki klasörler gibi `::` ile ilerlersin.

<figure>
<img src="figures/module-tree.svg"
alt="Şekil 16. Bir crate, modüllerden oluşan bir ağaçtır. Crate’in kendisi köktür. crate::kitchen::cook gibi bir yol, ağaçta aşağı yürüyerek bir fonksiyonun adını verir." />
<figcaption aria-hidden="true"><strong>Şekil 16.</strong> Bir crate, modüllerden oluşan bir ağaçtır.
Crate’in kendisi köktür. crate::kitchen::cook gibi bir yol, ağaçta aşağı yürüyerek bir fonksiyonun
adını verir.</figcaption>
</figure>

### Öğeler varsayılan olarak özeldir

> **Önce tahmin et.**
>
> `plant`, `pub` olmadan yazılmış. `main`, `garden` modülünün dışında ve onu çağırıyor. Derlenir mi?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Derleyici ne diyor**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Bir modülün içindeki öğeler özeldir: dışarıdaki kod onlara erişemez. Birini paylaşmak için `pub`
ekle. Bu iyi bir varsayılandır. Bir modül yardımcılarını gizli tutabilir ve programın geri kalanına
yalnızca küçük, düzenli bir fonksiyon kümesi gösterebilir.

### use ile daha kısa adlar

Uzun yollar yazmak yorucu olur. `use` bir adı kapsama getirir:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Çıktı**

``` text
27
16
```

`std::collections::HashMap` için `use` anahtar sözcüğünü zaten kullandın. Bir modülün içinde
`super::` “üstümdeki modül”, `crate::` ise “bu crate’in kökü” demektir.

## Dosyalara bölmek

Bir modül büyüyünce ona kendi dosyasını ver. Kodu `src/garden.rs` içine koy, `src/main.rs` içinde
ise süslü parantez yerine noktalı virgülle `mod garden;` yaz. Dosyayı Rust senin için yükler.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      şu satır var:  mod garden;
    └── garden.rs    garden modülünün kodu burada
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

Kod, `mod garden { ... }` içindeyken neyse tıpatıp odur; yalnızca taşındı. Süslü parantezler dosyaya
dönüşür ve `garden::plant` hâlâ çalışır.

## Bir kütüphane kullanmak

Rust kütüphanelerine crate denir ve [crates.io](https://crates.io) üzerinde paylaşılır. Birini
`cargo add` ile eklersin. Örnek olarak, ek yineleyici metotları sunan bir kütüphane olan `itertools`
kütüphanesini alalım.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo, `Cargo.toml` dosyasını senin için düzenler:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Sen okurken sürüm numarası daha yeni olabilir, sorun değil. Şimdi onu `src/main.rs` içinde kullan:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Çıktı**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo crate’i ve onun bağlı olduğu crate’i indirdi, ikisini de derledi ve programını çalıştırdı. İlk
derleme daha uzun sürer, sonrakiler yapılmış işi yeniden kullanır. Cargo ayrıca `Cargo.lock` adlı
bir dosya yazdı. Bu dosya kullandığı tam sürümleri kaydeder, böylece derlemen yarın da aynı olur.

> **Dikkat.**
>
> Bir crate başkasının kodudur ve seninkiyle aynı haklarla çalışır. Yaygın kullanılan ve bakımı
> yapılan crate’leri tercih et, belgelerini [docs.rs](https://docs.rs) üzerinde oku ve bağımlılık
> listeni kısa tut.

## Testler

Test, başka kodun çalıştığını denetleyen bir fonksiyondur. Rust’ta test desteği yerleşiktir, ek bir
kütüphane gerekmez. Bir fonksiyonu `#[test]` ile işaretlersin ve karşılaştırmak için
`assert_eq!(left, right)` kullanırsın. Bir test sonuna kadar çalışırsa geçer, panik yaparsa kalır.

Testleri aynı dosyanın altındaki bir modüle koymak olağandır. Modül `#[cfg(test)]` ile işaretlenir,
böylece yalnızca test ettiğinde derlenir:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` üstteki modülün her şeyini testlerin içine getirir. Onları şununla çalıştır:

**Terminal**

``` bash
cargo test
```

**Çıktı**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test`, derleme ve testlerin nerede olduğu hakkında birkaç satır daha yazdırır. Önemli
olanlar bunlar.) Şimdi birini bilerek boz. İkinci testin beklenen değerini `-6` yap:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Derleyici ne diyor**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

İyi bir hata mesajı sana testin adını, hangi satırda olduğunu ve iki değeri de söyler. Başarısız bir
testin ötekileri durdurmadığına dikkat et. Sayıyı düzelt, yeniden çalıştır; satır yeşile döner.

> **İpucu.**
>
> Bir hata bulduğunda bir test yaz: önce hata yüzünden başarısız olan bir test yaz, sonra geçene
> kadar kodu düzelt. Hata sessizce geri dönemez. Kitabın ilerisindeki en büyük örnek
> [13](13-project-wordfreq.md). bölümdür; orada testler bize kodu değiştirme güveni verir.

Bir şeyin ters gittiğini de `#[should_panic]` ile test edebilirsin. Testler ayrıca bir `Result`
döndürebilir, böylece içlerinde `?` kullanabilirsin. Şimdilik `assert_eq!` ve `assert!` ihtiyaçların
çoğunu karşılar.

> **Başka bir dilden mi geliyorsun?.**
>
> - **JavaScript:** `cargo test`, yerleşik Jest ya da Vitest gibidir. **Python:** `pytest` gibidir;
>   test kodun yanında durur.
> - **Java:** `mod tests`, aynı dosyadaki bir JUnit sınıfı gibidir. **Go:** `go test` ile aynı
>   fikir.
> - **npm, pip, Maven:** `Cargo.toml` karşılığı `package.json`, `Cargo.lock` karşılığı
>   `package-lock.json`.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu programda herkese açık bir fonksiyonu olan bir modül var ve `main` onu bir `use` aracılığıyla
> çağırıyor. Satırları sıraya koy.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Dene

> **Dene.**
>
> 1.  `garden::vegetables` önündeki `pub` sözcüğünü kaldır ve hatayı oku.
> 2.  (Modül örneğinin içinde) `cube` için bir `#[test]` ekle ve `cargo test` çalıştır.
> 3.  Yeni bir projede `cargo add fastrand` çalıştır ve `Cargo.toml` dosyasında neyin değiştiğine
>     bak.
> 4.  Başarısız olmasını beklediğin bir test yaz ve hata mesajının tamamını oku.

## Kendin yap

> **Kendin yap.**
>
> `temperature` adında bir modülü olan bir proje oluştur. Modülde, [2](02-values-and-variables.md).
> bölümdeki `c_to_f` ve `f_to_c` adında iki herkese açık fonksiyon olsun. Modülü kendi dosyasına
> taşı. `c_to_f(100.0) == 212.0` olduğunu ve oraya gidip geri dönmenin aynı değeri verdiğini (kayan
> noktalı sayılarda tam olan bir değer için, örneğin `0.0`) denetleyen bir test modülü ekle.

## Kendini sına

> **Kendini sına.**
>
> 1.  Paket, crate ve modül arasındaki fark nedir?
> 2.  Bir modüldeki öğeler varsayılan olarak herkese açık mı, özel mi? Bunu nasıl değiştirirsin?
> 3.  `use` ne yapar?
> 4.  Projene kütüphane ekleyen komut hangisi?
> 5.  `#[cfg(test)]` ne yapar?
> 6.  *[10](10-traits-and-generics.md). bölümden:* Trait sınırı nedir?
> 7.  *[11](11-closures-and-iterators.md). bölümden:* `.collect()` ne yapar?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-12-modules-crates-tests)

> **Özet.**
>
> - Bir paket crate’leri içerir. Bir crate, modüllerden oluşan bir ağaçtır. Yollar `::` kullanır.
> - `pub` yazana kadar öğeler özeldir. `use` yolları kısaltır.
> - `mod name;` bir modülü `name.rs` dosyasından yükler.
> - `cargo add` bir kütüphane ekler. `Cargo.lock` tam sürümleri sabitler.
> - `#[test]` ve `assert_eq!` bir test yazar. `cargo test` hepsini çalıştırır.
