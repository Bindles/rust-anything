<!-- i18n: source=b9eac050 status=draft -->

# Derleyici hataları için saha rehberi

<div class="lede">

Derleyici hatalarını her gün göreceksin ve onlar Rust’ın en hızlı öğretmenidir. Bu sayfa bir hatanın
nasıl okunacağını gösterir, yeni başlayanların en sık karşılaştığı hataları sade bir dille ve her
zamanki düzeltmeyle listeler.

</div>

## Her hata için beş adım

1.  **Başlığı oku.** İlk satırdır ve `error[E....]` ile başlar. Köşeli parantez içindeki kod,
    örneğin `E0382`, hatanın adıdır. Onu arayabilir ya da örneklerle uzun bir açıklama için
    `rustc --explain E0382` çalıştırabilirsin.
2.  **Yeri bul.** `-->` ile başlayan satır dosyayı, satırı ve sütunu verir.
3.  **Kodun altındaki etiketleri oku.** Rust, kısa notlarla işaretler (`^^^` ve `---`) çizer.
    Birlikte bir hikâye anlatırlar: bir şeyin nerede başladığını, nerede değiştiğini, nerede
    kullanıldığını.
4.  **`help:` ve `note:` satırlarını ara.** Düzeltme çoğu zaman senin için yazılmıştır. Kopyalamadan
    önce oku. Bu bir öneridir ve bazen doğru tasarım değildir.
5.  **İlk hatayı düzelt, sonra yeniden çalıştır.** Sonraki hatalar çoğu zaman ilkinin yüzündendir.
    Onu düzeltmek ötekilerden beşini ortadan kaldırabilir.

Her küçük değişiklikten sonra `cargo check` çalıştır. Derleyiciye ne düşündüğünü sormanın en hızlı
yolu budur.

## En sık karşılaşacağın hatalar

| Kod     | Başlık, sade dille                                                                                     | Her zamanki düzeltme                                                                                                                                  | Bölüm                                                                  |
|---------|--------------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Bir değeri taşındıktan sonra kullandın.                                                                | Taşımak yerine ödünç al (`&x`), ya da gerçekten ikinci bir kopyaya ihtiyacın varsa `.clone()` kullan.                                                 | [4](04-ownership.md)                                                   |
| `E0502` | Bir şey okunurken onu değiştirmeye çalıştın.                                                           | Önce okuyanla işini bitir ya da satırların sırasını değiştir.                                                                                         | [5](05-borrowing.md)                                                   |
| `E0499` | Aynı şeye aynı anda iki `&mut`.                                                                        | Aynı anda yalnızca birini kullan. İkincisini başlatmadan önce ilkini bitir.                                                                           | [5](05-borrowing.md)                                                   |
| `E0596` | Bir `&` referansı üzerinden ya da `mut` olmayan bir değişken üzerinden bir şeyi değiştirmeye çalıştın. | `let mut x` yaz ya da imzada `&mut` al ve `&mut x` ver.                                                                                               | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | `mut` olmayan bir değişkene değer atadın.                                                              | `let mut x` yaz.                                                                                                                                      | [2](02-values-and-variables.md)                                        |
| `E0308` | Tür uyuşmazlığı: bir tür bekliyordu, başka bir tür buldu.                                              | Dönüştür (`as`, `.to_string()`, `.parse()`) ya da türü düzelt. Bir fonksiyonun sonunda yanlışlıkla bırakılmış bir noktalı virgül olup olmadığına bak. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Bir referans, işaret ettiği şeyden daha uzun yaşıyor.                                                  | Sahibi daha uzun yaşat ya da sahip olunan bir değer döndür.                                                                                           | [5](05-borrowing.md)                                                   |
| `E0004` | Bir `match` her durumu kapsamıyor.                                                                     | Eksik kolu ekle ya da `_ =>` yaz.                                                                                                                     | [7](07-enums-and-match.md)                                             |
| `E0277` | Bir türde kodun ihtiyaç duyduğu yetenek yok (trait eksik).                                             | Sınırı ekle, trait’i türet (`derive`) ya da başka bir tür kullan. `?` için: bir `Result` döndür.                                                      | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Yaşam süresi belirtimi eksik.                                                                          | Derleyicinin önerdiği `'a` etiketini ekle.                                                                                                            | [10](10-traits-and-generics.md)                                        |
| `E0603` | Özel bir şeyi kullandın.                                                                               | Ona `pub` ekle.                                                                                                                                       | [12](12-modules-crates-tests.md)                                       |

Dört hata daha sık çıkar ve nedenleri basittir. İşte onlar, her birine yol açan kodla.

### E0425: değer bulunamıyor

Yanlış yazılmış bir ad. Derleyici ne demek istediğini bile tahmin eder.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Derleyici ne diyor**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: bu adda bir metot yok

Türün sahip olmadığı bir metot çağırdın. Yazımı kontrol et ve türün neler sunduğuna belgelerde bak.
Örneğin tam sayıların `abs` ve `pow` metotları vardır, ama `length` yoktur.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Derleyici ne diyor**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: bildirilmemiş tür kullanıldı

İçe aktarılmamış bir ad kullandın. Derleyicinin önerdiği `use` satırını ekle.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Derleyici ne diyor**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: tür belirtimi gerekli

Rust bir türü koddan çıkaramadı. Ona bir tür belirtimiyle ya da turbofish ile söyle.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Derleyici ne diyor**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Bu programda listeye hiç öğe eklenmiyor, bu yüzden Rust türünü bilemez.
`let items: Vec<i32> = Vec::new();` yaz ya da bir öğe ekle.

## Zaman kazandıran birkaç alışkanlık

- **Tahmin yürüterek derleyiciyle kavga etme.** Hatanın hangi fikirle ilgili olduğunu sor. Neredeyse
  hepsi şunlardan biridir: *taşındıktan sonra kullanıldı* ([4](04-ownership.md). bölüm), *iki kez
  ödünç alındı* ya da *değiştirilirken ödünç alındı* ([5](05-borrowing.md). bölüm).
- **Çiz.** Değişkenleri kutular olarak yaz ve her referans için bir ok çiz. [4](04-ownership.md).
  bölümdeki resim hataların çoğunu açıklar.
- **Örneği küçült.** Hata tek başına kalana dek kodu sil. Sorunun biçimi netleşir ve yardım
  istemenin en iyi yolu budur.
- **`help:` satırına güven, ama kontrol et.** Derleyicinin dediği yere `.clone()` ya da `mut`
  eklemek çoğu zaman doğrudur, bazen de bir tasarım sorununu gizler.
- **Hatayı yarın yeniden oku.** Pazartesi anlamsız gelen bir hata, cuma günü sade Türkçe gibi
  okunabilir.
