<!-- i18n: source=ab0214e4 status=draft -->

# Proje: bir sözcük sayacı

<div class="lede">

Artık gerçek bir araç yazacak kadar Rust biliyorsun. Bu bölümde `wordfreq` programını yazıyoruz: bir
metin dosyasını okuyan ve en sık geçen sözcükleri yazdıran bir komut satırı programı. Onu küçük
adımlarla kuruyor, test ediyor ve kitaptaki neredeyse her fikri kullanıyoruz.

</div>

> **Neler öğreneceksin.**
>
> - Bir program küçük, test edilebilir parçalara nasıl planlanır.
> - `HashMap`, `Vec`, kapanışlar, `Result` ve `?` tek bir programda nasıl birleştirilir.
> - Komut satırı argümanları, dosyalar ve standart girdi nasıl okunur.
> - Mantık, girdi ve çıktıdan ayrı olarak nasıl test edilir.

## Ne yapıyoruz

**Terminal**

``` bash
wordfreq story.txt 3
```

**Çıktı**

``` text
   8  the
   4  fox
   3  was
```

İlk argüman bir dosyadır, ikincisi kaç sözcük gösterileceği. Dosya vermezsen program standart
girdiden okur; böylece bir boru hattında (pipeline) da çalışır. Sayı vermezsen beş sözcük gösterir.

Tek satır kod yazmadan önce işi parçalara böl. Programcılıktaki en önemli alışkanlık budur:

1.  **Bir metindeki sözcükleri say.** Bunun için dosya gerekmez, bu yüzden test etmesi kolaydır.
2.  **Sayımlardan en üsttekileri seç.**
3.  **Metni al**, bir dosyadan ya da standart girdiden.
4.  **Sonucu yazdır** ve hataları bildir.

İlk iki parça saf mantıktır: metin girer, veri çıkar. Ötekiler dış dünyaya dokunur. Mantığı hiç
dosya olmadan test edebilelim diye onları ayrı tutuyoruz.

## Adım 1: sözcükleri say

Bir proje başlat:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

`src/main.rs` dosyasını aç. Metni alan ve her sözcüğü sayısına eşleyen bir karma tablo (hash map)
döndüren bir fonksiyona ihtiyacımız var. Neye sözcük diyeceğiz? Basit tutalım: boşluklardan böl, iki
uçtaki noktalama işaretlerini at ve büyük/küçük harf farkını yok say. Böylece `The`, `the,` ve
`THE!` hepsi `the` olur.

> **Önce tahmin et.**
>
> Kodu okumadan önce düşün: [8](08-collections.md). bölümdeki koleksiyonlardan hangisi “her şeyin
> kaç kez geçtiğini say” işine uygun? Aynı iş için onun hangi metodunu kullanmıştık?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Çıktı**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Döngünün gövdesini bir hikâye gibi oku:

- `raw`, `"HAT."` gibi bir metin parçasıdır. `text`’ten ödünç alınmış bir `&str` değeridir, yani
  henüz hiçbir şey kopyalanmadı.
- `trim_matches(...)` karakterleri iki uçtan siler. `|c: char| !c.is_alphanumeric()` kapanışı, harf
  ya da rakam olmayan her karakter için, örneğin noktalama işaretleri için `true` döndürür
  ([11](11-closures-and-iterators.md). bölüm).
- `.to_lowercase()` yeni, sahip olunan bir `String` oluşturur. Ona sahip olmamız gerek, çünkü karma
  tablo onu saklayacak.
- `if word.is_empty() { continue; }` yalnızca noktalamadan oluşan bir “sözcüğü”, örneğin `...`
  atlar.
- `*counts.entry(word).or_insert(0) += 1;`, [8](08-collections.md). bölümdeki sayma satırıdır.
  Burada `word` karma tabloya **taşınır**. Bu satırdan sonra artık bizim değildir
  ([4](04-ownership.md). bölüm).

Fonksiyonun `String` değil `&str` aldığına dikkat et. Metni yalnızca okur, bu yüzden ödünç alır
([5](05-borrowing.md). bölüm). Çağıranlar bir metin değişmezi, `&` ile ödünç alınmış bir `String` ya
da onun bir parçasını verebilir.

## Adım 2: en üsttekileri seç

Bir `HashMap`’in sırası yoktur, bu yüzden onu çiftlerden oluşan bir `Vec`’e çevirip onu sıralıyoruz.
En büyük sayının önce gelmesini istiyoruz; sayılar eşitse sözcükler A’dan Z’ye sıralansın, ki çıktı
her zaman aynı olsun.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Çıktı**

``` text
   3  b
   2  a
```

Yeni fonksiyon `top_n`. Parçalarına bakalım.

- `counts: HashMap<...>` karma tabloyu **değer olarak** alır. Bu fonksiyon tablonun son kullanıcısı
  olduğu için sahipliği alır ve `into_iter()` çiftleri kopyalamadan dışarı taşır.
- `.sort_by(|a, b| ...)` bir kapanışla sıralar. `b.1.cmp(&a.1)` sayıları karşılaştırır; `b` başta
  olduğu için sıra tersine döner ve en büyük sayı önce gelir. `.then(...)` yalnızca sayılar eşit
  olduğunda devreye girer; o zaman sözcükleri karşılaştırır, `a` önce, `b` sonra.
- `truncate(n)` listeyi en fazla `n` öğeye kısaltır. Daha azı varsa hiçbir şey yapmaz.

Çiftler `(String, usize)` demetleridir. `.0` sözcük, `.1` sayıdır ([2](02-values-and-variables.md).
bölüm).

## Adım 3: mantığı test et

İki fonksiyon da saftır, bu da test yazmayı kolaylaştırır. En alta bir test modülü ekliyoruz
([12](12-modules-crates-tests.md). bölüm). Her test bir fonksiyonu küçük bir girdiyle çağırır ve
cevabı denetler.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Çıktı**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Hepsi yeşil. Ortadaki test en ilginç olanıdır: unutması kolay bir durumu, yalnızca noktalamadan
oluşan bir girdiyi denetler. Sonradan bir hata bulduğunda önce böyle bir test ekle.

## Adım 4: dosyalar, argümanlar ve hatalar

Şimdi dış dünya. Komut satırı argümanlarını okumamız, metni bir dosyadan ya da standart girdiden
almamız ve sorunları kibarca bildirmemiz gerekiyor. Bunların her biri başarısız olabilir; bu yüzden
`main`’den bir `Result` döndürüyor ve `?` kullanıyoruz ([9](09-errors.md). bölüm).

`main`’i şununla değiştir:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Yavaş yavaş oku. Bildiğin birçok şeyi kullanıyor.

- `env::args()` komut satırındaki sözcükler üzerinde bir yineleyici verir. İlki programın kendi
  adıdır, bu yüzden `.skip(1)` onu atar. `args.next()` bir sonrakini `Option<String>` olarak alır:
  kullanıcı yazdıysa `Some`, yazmadıysa `None`.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` isteğe bağlı sayıyı okur. Kullanıcı
  sayı olmayan bir şey yazdıysa `?` hatayı `main`’den döndürür. Hiçbir şey yazmadıysa varsayılan
  5’tir.
- `match path { ... }` metnin nereden geleceğini seçer. `fs::read_to_string(path)?` bütün bir
  dosyayı bir `String`’e okur ve `?` eksik dosyayı ele alır. Dosya verilmezse
  `io::read_to_string(io::stdin())?` boruyla gelen her şeyi okur.
- `for` döngüsü her çifti yazdırır. `{count:>4}` sayıyı dört sütunda sağa hizalar.
- `Ok(())` şunu der: her şey çalıştı ve döndürülecek bir şey yok.

En üste `use` satırlarını ekle; işte programın tamamı:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

`///` yorumları *belge yorumlarıdır* (doc comment): altlarındaki öğeyi anlatır ve araçlar onları
belgeye çevirebilir.

## Adım 5: dene

Proje klasöründe `story.txt` adında küçük bir metin dosyası yap:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Şimdi onu sayıyla, sayısız ve bir boru üzerinden çalıştır:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Çıktı**

``` text
   8  the
   4  fox
   3  was
```

(`--`, `cargo`’ya, ardından gelenin `cargo`’ya değil *senin* programına ait olduğunu söyler.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Çıktı**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Çıktı**

``` text
   2  be
   2  to
   1  not
   1  or
```

Eşit olanlar A’dan Z’ye sıralanır; bu yüzden `be` sözcüğü `to` sözcüğünden önce, `not` sözcüğü `or`
sözcüğünden önce gelir. Test ettiğimiz davranış budur.

Şimdi bir hatanın nasıl göründüğüne bak: hatalı bir sayı ve eksik bir dosya için.

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Çıktı**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

İkisi de temiz biçimde, bir mesajla ve sıfırdan farklı bir çıkış koduyla başarısız olur; hiçbir şey
panik yapmaz. Mesajlar pek dostça değil. Bu, kendi başına yapabileceğin iyi bir ilk geliştirme
(aşağıdaki *Kendin yap* bölümüne bak).

## Son rötuşlar

İki araç kodunu herkesinki gibi gösterir. Bir projeyi paylaşmadan önce onları çalıştır:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` kodunu standart biçimde düzenler. `cargo clippy` bir linter’dır: kodunu okur ve çoğu
zaman bir açıklamayla iyileştirmeler önerir. Bu bölümdeki program ikisinden de tek bir mesaj almadan
geçer.

Başkalarıyla paylaşmak için daha hızlı bir program istediğinde yayın derlemesi yap:

**Terminal**

``` bash
cargo build --release
```

Sonuç `target/release/wordfreq` içindedir. O tek dosyayı, Rust kurulu olmayan, aynı türden başka bir
bilgisayara (aynı işletim sistemi ve CPU) kopyalayabilirsin.

## Kullandıklarına geri bak

Bu küçük program kitabın büyük bir bölümünü kullandı:

| Fikir                                 | Nerede geçti                                                    | Bölüm |
|---------------------------------------|-----------------------------------------------------------------|-------|
| Fonksiyonlar, `if`, `for`, `continue` | `count_words`                                                   | 3     |
| `&str` ile ödünç alma                 | `text` parametresi                                              | 5     |
| Sahiplik ve taşıma                    | `word` karma tabloya taşındı, `counts` ise `top_n` fonksiyonuna | 4     |
| Demetler                              | `(String, usize)`                                               | 2     |
| `HashMap`, `Vec`, `String`            | veri                                                            | 8     |
| `Option` ve `match`                   | argümanlar                                                      | 7     |
| `Result`, `?`, `Box<dyn Error>`       | `main`                                                          | 9     |
| Kapanışlar, sıralama                  | `trim_matches`, `sort_by`                                       | 11    |
| `mod tests`, `assert_eq!`             | testler                                                         | 12    |

## Kendin yap

> **Kendin yap.**
>
> Birini ya da birkaçını seç ve her birinden sonra testleri çalıştırarak teker teker yap.
>
> 1.  **Daha dostça bir hata.** Dosya açılamazsa ham hata yerine `could not read 'missing.txt'`
>     yazdır. (İpucu: `fs::read_to_string(&path)` üzerinde `match` kullan; `eprintln!` ile standart
>     hataya yazdırdıktan sonra `std::process::exit(1)` çağır.)
> 2.  **En kısa uzunluk.** Üçüncü bir argüman ekle, en kısa sözcük uzunluğu, ve daha kısa sözcükleri
>     yok say. Önce bir test yaz.
> 3.  **Yüzde göster.** Her sözcük için, bütün sözcüklerin yüzde kaçı olduğunu da yazdır. Toplamı
>     bulman gerekir.
> 4.  **En uzun sözcükler.** `longest_words(counts, n)` fonksiyonunu ve onun için bir test ekle.
> 5.  **Bir struct.** Demetlerin yerine `#[derive(Debug, PartialEq)]` ile
>     `struct WordCount { word: String, count: usize }` kullan. Testleri güncelle.

## Kendini sına

> **Kendini sına.**
>
> 1.  `count_words`, `main`’e göre neden test etmek için iyi bir fonksiyondur?
> 2.  `count_words` neden `String` değil de `&str` alır?
> 3.  `sort_by` kapanışındaki `.then(...)` ne yapar?
> 4.  `main`’in sonundaki `Ok(())` ne demek?
> 5.  Kullanıcı var olmayan bir dosya verirse ne olur? Bunu hangi satır belirler?
> 6.  *[5](05-borrowing.md). bölümden:* Bir fonksiyonun bir değeri ödünç alması ne demek?
> 7.  *[4](04-ownership.md). bölümden:* `*counts.entry(word).or_insert(0) += 1;` satırından sonra
>     `word` değişkenini hâlâ kullanabilir misin? Neden ya da neden değil?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-13-project-wordfreq)

> **Özet.**
>
> - Programı saf mantığa (test etmesi kolay) ve girdi/çıktıya (ince tutulur) böl.
> - Küçük adımlarla planla ve her birinden sonra kodu çalıştır.
> - `main`, `Result<(), Box<dyn Error>>` döndürebilir; böylece `?` dosyalar ve sayılar için de
>   çalışır.
> - Testler mantığı korur. `cargo fmt` ve `cargo clippy` kodu derli toplu tutar.
> - Artık Rust’ın çekirdeğini biliyorsun. Ekler sana bir saha rehberi, bir kopya kâğıdı, bir sözlük
>   ve sonraki adımları verir.
