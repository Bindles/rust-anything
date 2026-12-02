<!-- i18n: source=ea6859c1 status=draft -->

# Hataları ele almak

<div class="lede">

Bir şeyler ters gider: bir dosya yoktur, kullanıcı sayı yerine “kırk” yazar, bir ağ çağrısı
başarısız olur. Rust bunları bir fonksiyonun türünün parçası sayar; böylece onları unutamazsın. Bu
bölüm bunun nasıl yapıldığını gösteriyor.

</div>

> **Neler öğreneceksin.**
>
> - Yazılım hatası (bir panik) ile beklenen bir başarısızlık (bir `Result`) arasındaki fark.
> - `Result<T, E>` nasıl çalışır ve `match` ile nasıl ele alınır.
> - `?` operatörü bir hatayı çağırana nasıl iletir.
> - `unwrap` ve `expect` ne zaman kabul edilebilir.

## İki tür başarısızlık

Rust başarısızlıkları iki gruba ayırır.

- **Yazılım hataları.** Program olmaması gereken bir durumdadır: sonu aşan bir indeks, orada olması
  gereken ama olmayan bir değer. Doğru tepki durmaktır, hem de yüksek sesle. Rust buna **panik
  (panic)** der.
- **Beklenen başarısızlıklar.** Bir dosya olmayabilir. Girdi bir sayı olmayabilir. Bunlar olağandır
  ve ne yapılacağına programın karar vermesi gerekir. Rust bunları bir **`Result`** olarak döndürür.

Panikle zaten karşılaştın: kısa bir listede `v[99]`. Elle de bir panik çıkarabilirsin:
`panic!("message")` ile ya da başarısız olmuş bir şey üzerinde `unwrap` çağırarak:

> **Önce tahmin et.**
>
> `"forty"` bir sayı değil. Sence `parse` ne yapar ve `unwrap` sonuca ne yapar?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Program ne diyor**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Panik, yeri ve sebebi yazdırır; program sıfırdan farklı bir çıkış koduyla biter. Bu bir yazılım
hatasıysa sorun değil. Kullanıcının yazarak sebep olabileceği bir şey için ise sorun; bir sonraki
başlığın önemi buradan geliyor.

## Result: başarı ya da başarısızlık, bir değer olarak

`parse` tahmin yürütmez. Standart kütüphaneden bir enum olan `Result`’ı döndürür:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` başarılı değeri tutar; türü `T`’dir. `Err(error)` hatayı tutar; türü `E`’dir. Bu,
[7](07-enums-and-match.md). bölümdeki `Option` ile aynı fikirdir; farkı, başarısızlığa bir sebebin
eklenmiş olmasıdır. İkisini de ele almak için `match` kullan:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Çıktı**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()`, `parse`’a hangi türü üreteceğini söyler. Küçük `::<i32>` işaretine *turbofish*
denir; Rust türü kendisi bulamadığında kullanılır.

## Kendi fonksiyonlarından Result döndürmek

Kendi fonksiyonun başarısız olabiliyorsa bir `Result` döndür. Burada hata sade bir `String`; ilk
program için bu yeter:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Çıktı**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

`Result<u32, String>` imzası her çağırana verilmiş bir sözdür: *ya bir yaş alırsın ya da neden
alamadığını açıklayan bir mesaj.* Çağıran, önce `Err` durumunu ele almadan yaşı kullanamaz.

## ? operatörü

Bir fonksiyon başarısız olabilecek birkaç şey çağırdığında, her birini `match` ile ele almak
gürültülü olur. `?` operatörü yaygın işi senin yerine yapar: değer `Ok` ise içindekini çıkarır ve
devam eder. `Err` ise **o hatayı hemen bulunduğu fonksiyondan döndürür** (Şekil 14).

<figure>
<img src="figures/result.svg"
alt="Şekil 14. Her biri başarısız olabilen üç adım. Her ? işaretinde program ya Ok hattında kalır ya da Err hattına geçer ve geri kalanı atlar." />
<figcaption aria-hidden="true"><strong>Şekil 14.</strong> Her biri başarısız olabilen üç adım. Her ?
işaretinde program ya Ok hattında kalır ya da Err hattına geçer ve geri kalanı atlar.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Çıktı**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

`part.trim().parse()?` satırı işin özüdür. Geçersiz bir sayıda `sum_numbers` o anda durur ve hatayı
çağırana verir. Ortada bir `match` yok ve hata yok sayılamaz. `?`, “yoksa hatayı döndür” demenin
kısa yoludur. Ayrıca hatayı fonksiyonun hata türüne çevirir; `Box<dyn Error>` türünün her standart
hatayı alabilmesinin nedeni de budur.

`?` yalnızca kendisi bir `Result` (ya da `Option`) döndüren bir fonksiyonun içinde kullanılabilir.
`main` varsayılan olarak hiçbir şey döndürmez; bu yüzden şu çalışmaz:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Derleyici ne diyor**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Derleyicinin tam mesajı da düzeltmeyi önerir: `main`’i bir `Result` döndürecek şekilde değiştir.
Yeni başlayanlar için olağan tür `Result<(), Box<dyn Error>>` olur. Şöyle oku: “başarıda hiçbir şey,
başarısızlıkta *herhangi bir hata*”. `Box<dyn Error>`, her hata türünü tutabilen bir kutudur;
böylece `?` hepsiyle çalışır.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Program ne diyor**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

`main` bir `Err` döndürdüğünde program onu yazdırır ve bir hata koduyla çıkar. Her şey yolunda
gittiğinde `main`, `Ok(())` ile biter: `()` “döndürülecek bir şey yok” demektir, `Ok` da onu sarar.
Bu kalıp, [13](13-project-wordfreq.md). bölümdeki projenin temelidir.

## Bir Option’ı Result’a çevirmek

Bazen elinde bir `Option` vardır ve sebebi olan bir hata istersin. `ok_or` bunu yapar:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Çıktı**

``` text
Ok("hello")
Err("the text is empty")
```

## Girdi okumak

Gerçek bir program metnini kullanıcıdan alır. Bu program bir satır okur ve onu sayıya çevirmeye
çalışır. Bunu kitabın içinde çalıştıramazsın, çünkü seni bekler; ama kendin `cargo run` ile
çalıştırabilirsin:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line` de bir `Result` döndürür, çünkü okuma başarısız olabilir. Burada, kendi mesajımızla
çöken `expect`’i kullanıyoruz. Küçük bir program için bu kabul edilebilir. İnsanların güvendiği bir
araç `?` kullanırdı. `read_line(&mut input)` satırı `String`’imizi bir `&mut` olarak ödünç verir ve
`read_line` yazılan metni ona ekler (yine [5](05-borrowing.md). bölüm).

## unwrap ne zaman sorun değil?

`unwrap()` ve `expect("why this cannot fail")` bir hatayı paniğe çevirir. Şu durumlarda kullan:

- **örneklerde ve hızlı denemelerde**, çökmenin sorun olmadığı yerlerde,
- **testlerde**, çünkü bir testin başarısız olması panikle olur,
- **başarısızlığın imkânsız olduğunu bildiğinde**, örneğin az önce kendi yazdığın bir değişmez
  değeri çözümlerken: `"42".parse::<i32>().unwrap()`.

`expect` kullanırsan, çağrının *neden çalışması gerektiğini* yaz. Başarısız olduğunda yazarın neye
inandığını öğrenirsin:

``` text
the list should not be empty
```

Bir kullanıcının, bir dosyanın ya da ağın yanlış yapabileceği hiçbir şey için bunları kullanma.
Onlar için bir `Result` döndür ve `?` kullan.

> **Başka bir dilden mi geliyorsun?.**
>
> - **JavaScript, Python, Java, C#:** İstisnalar çağrı yığını boyunca yukarı fırlar; Python’da,
>   JavaScript’te ve C#’ta fonksiyon imzası seni uyarmaz. (Java’nın denetlenen istisnaları uyarır,
>   ama yalnızca bir kısmı.) Rust’ta başarısızlık ihtimali dönüş türündedir ve `?`, onu yukarı
>   iletmenin görünür, tek karakterlik yoludur.
> - **Go:** `Result` ve `?`, `val, err := ...; if err != nil { return err }` ile aynı fikirdir;
>   yalnızca denetim türün içine yerleştirilmiştir.
> - **C:** Kimsenin denetlemediği `-1` dönüş kodları artık yok. Yok sayılan bir `Result` derleyici
>   uyarısı verir.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu fonksiyon metinden bir sayı okur ve onu ikiyle çarpar; olmazsa çözümleme hatasını döndürür.
> Satırları sıraya koy.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Dene

> **Dene.**
>
> 1.  `parse_age` fonksiyonuna ikinci bir kural ekle: 1’den küçük bir yaş da hatadır.
> 2.  `sum_numbers` içine bir `i32` için fazla büyük bir sayı ekle, örneğin `99999999999`, ve hatayı
>     oku. `InvalidDigit` ile aynı türden mi?
> 3.  `sum_numbers` içinde `?` yerine `.unwrap()` yaz ve fonksiyonu `"1, x"` ile çağır. Ne
>     değişiyor?
> 4.  `main` fonksiyonunun `Result<(), Box<dyn Error>>` döndürmesini sağla ve çağrılardan birinde
>     `?` kullan.

## Kendin yap

> **Kendin yap.**
>
> `b` sıfır olduğunda hata döndüren bir `fn divide(a: f64, b: f64) -> Result<f64, String>` yaz.
> Birkaç çiftle çağır ve her cevabı ya da mesajı yazdır.
>
> Sonra boş bir dilim için hata, aksi hâlde ortalamayı döndüren
> `fn average(numbers: &[f64]) -> Result<f64, String>` fonksiyonunu yaz. İpucu:
> `numbers.iter().sum::<f64>()`.

## Kendini sına

> **Kendini sına.**
>
> 1.  Panik ile `Result` arasındaki fark nedir? Her birine bir örnek ver.
> 2.  `Result<T, E>` türünün iki varyantı nedir?
> 3.  `?` bir `Err` üzerinde ne yapar? Bir `Ok` üzerinde?
> 4.  `?` neden hiçbir şey döndürmeyen bir `main` içinde derlenmez?
> 5.  `unwrap`’ın sorun olmadığı bir yer ve sorun olduğu bir yer söyle.
> 6.  *[7](07-enums-and-match.md). bölümden:* `Option` ile `Result` arasındaki fark nedir?
> 7.  *[8](08-collections.md). bölümden:* Kısa bir listede `v.get(99)` ne döndürür?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-09-errors)

> **Özet.**
>
> - Panik yazılım hataları içindir. Beklediğin başarısızlıklar için `Result<T, E>` vardır.
> - `match`, `Ok` ile `Err`’i ele alır. `?`, bir `Err`’i çağırana iletir ve bir `Ok`’u açar.
> - `?` kullanan bir fonksiyon kendisi de bir `Result` döndürmelidir. `main` için
>   `Result<(), Box<dyn Error>>` kullan.
> - `unwrap` ve `expect` panik yapar. Onları testlere, denemelere ve imkânsız durumlara sakla.
