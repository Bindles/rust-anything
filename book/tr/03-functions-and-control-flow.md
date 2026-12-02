<!-- i18n: source=71eff349 status=draft -->

# Fonksiyonlar ve akış denetimi

<div class="lede">

Artık değer saklayabiliyorsun. Bu bölüm onlarla bir şeyler yapmakla ilgili: adımları fonksiyonlarda
toplamak, `if` ile karar vermek ve döngülerle işi tekrarlamak. Ayrıca yeni başlayanların çoğunu
şaşırtan bir fikri de öğretir: Rust’ta hemen her şey bir ifadedir.

</div>

> **Neler öğreneceksin.**
>
> - Parametreleri ve dönüş değeri olan bir fonksiyon nasıl yazılır.
> - Deyim ile ifade arasındaki fark.
> - `if`, `loop`, `while` ve `for`.
> - Başıboş bir noktalı virgül bir fonksiyonu neden bozabilir.

## Fonksiyonlar

Daha önce bir fonksiyon yazmıştın: `main`. İşte ikincisi.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Çıktı**

``` text
2 + 3 = 5
```

İlk satırı parçalara ayırıp oku:

- `fn add`, “`add` adında bir fonksiyon” demektir.
- `(a: i32, b: i32)` *parametreleri* sıralar. Her birinin bir adı ve bir türü var. Rust burada
  türleri yazmanı her zaman ister.
- `-> i32`, fonksiyonun bir `i32` *döndürdüğünü* söyler.
- Gövde `a + b` ifadesidir. `return` yok, noktalı virgül de yok. Bu bilerek böyle ve sonraki başlık
  nedenini açıklıyor.

Hiçbir şey döndürmeyen bir fonksiyonda `->` bulunmaz. Bunu `main`’de gördün.

## Deyimler ve ifadeler

Rust’ta iki çeşit satır vardır.

- Bir **deyim** (statement) bir şey yapar ve değer vermez. `let x = 5;` bir deyimdir.
- Bir **ifade** (expression) bir değer hesaplar. `a + b` bir ifadedir. `5` de öyle. `add(2, 3)` gibi
  bir çağrı da.

Bir `{ ... }` bloğu da bir ifadedir. Değeri, **o satırda noktalı virgül yoksa**, son satırının
değeridir.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Çıktı**

``` text
y is 4
```

İç blok `x` değişkenini oluşturur. Son satırında, yani `x + 1` ifadesinde noktalı virgül yoktur, bu
yüzden bloğun değeri `4` olur. Bu değer `y` içine gider. Bir fonksiyon gövdesi de bir bloktur; yani
noktalı virgülsüz son ifade, fonksiyonun döndürdüğü değerdir. Yukarıda `a + b` bu yüzden çalıştı.

### Noktalı virgül tuzağı

Noktalı virgül eklemek bir ifadeyi deyime çevirir ve deyimin değeri yoktur.

> **Önce tahmin et.**
>
> `add_one` fonksiyonunun bu sürümünde `x + 1` ifadesinden sonra bir noktalı virgül var. Derlenir
> mi? Derleyici ne diyecek?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Derleyici ne diyor**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

Fonksiyon bir `i32` vaat etti ve `()` döndürdü; `()`, Rust’ın “hiçbir şey” için kullandığı addır.
Derleyici noktalı virgülü gösteriyor ve kaldırmanı söylüyor. Bu, yeni başlayanların en sık yaptığı
hatalardan biridir ve artık onu görünce tanıyorsun.

Bir fonksiyondan `return` ile de erken çıkabilirsin. Ortada durmak istediğinde kullan:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Çıktı**

``` text
negative
zero
positive
```

`&'static str` türünü şimdilik boşver: kodda tırnak arasına yazılan metnin türüdür. Onunla sonraki
iki bölümde düzgünce tanışacaksın.

## if ile karar vermek

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Çıktı**

``` text
mild
```

Birçok dilden farklı iki kural var:

1.  Koşulun etrafında parantez gerekmez.
2.  Koşul bir `bool` olmak zorundadır. Rust bir sayıyı doğru ya da yanlış saymaz.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Derleyici ne diyor**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

`if` bir ifade olduğu için değer verebilir. Her dalın türü aynı olmalıdır:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Çıktı**

``` text
7 is odd
```

`%` işareti bölmeden kalanı verir. Değer veren bir `if`, başka dillerdeki üçlü `? :` işlecinin işini
görür. Sıradan bir `if`’ten başka bir şey değildir.

## İşi tekrarlamak

Rust’ta üç döngü var.

**`loop`**, sen `break` diyene kadar sonsuza dek tekrarlar. `break`’e bir değer verebilirsin;
böylece döngü de bir ifade olur.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Çıktı**

``` text
result is 40
```

`count += 1`, `count = count + 1` yazmanın kısa yoludur.

**`while`**, bir koşul doğru olduğu sürece tekrarlar.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Çıktı**

``` text
3...
2...
1...
liftoff
```

**`for`**, bir şeyin öğelerini tek tek dolaşır. En çok kullanacağın döngü budur.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Çıktı**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` bir *aralıktır* (range): 1’den başlar ve 4’ten **önce** durur. `1..=3` son sayıyı da içine
alır. `.rev()` geriye doğru gider. `for name in names` örneğindeki gibi öğelerin kendileri üzerinde
döngü kurduğunda, yanlış çıkabilecek bir indeks yoktur.

`continue` bu turun kalanını atlar ve bir sonrakine geçer. `break` döngüden çıkar.

## Hepsini bir araya getirmek

Bu program her sayı için ya sayının kendisini ya da 3’e veya 5’e bölünüyorsa bir sözcük yazdırır.
Bir fonksiyon, bir döngü ve bir `if` zinciri kullanır.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Çıktı**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

Fonksiyon bir `String` döndürür: çalışma zamanında üretilebilen, sahip olunan (owned) bir metin
parçası. (`String::from("fizz")` ile tırnak içindeki bir değişmez değerden bir `String` yapılır.)
İki çeşit metin olmasının nedenini [4](04-ownership.md). bölümde açıklayacağız. Şimdilik `if`’in her
dalının bir `String` döndürdüğüne ve hiçbirinin noktalı virgülle bitmediğine dikkat et.

## Yorumlar

`//` işaretinden sonraki her şey derleyici tarafından yok sayılır. Yorumları kodun ne yaptığını
değil, **neden** öyle yaptığını söylemek için kullan.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Çıktı**

``` text
90
```

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu satırlar `3`, `2`, `1` ve ardından `go!` yazdıran bir program oluşturur. Onları doğru sıraya
> koy.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Dene

> **Dene.**
>
> 1.  fizzbuzz programında döngüyü `1..=30` olarak değiştir.
> 2.  `label` fonksiyonu 7’ye bölünen sayılar için `"bang"` de döndürsün.
> 3.  `label`’ın son ifadesinden sonra bir noktalı virgül koy ve hatayı oku.
> 4.  2’den 10’a kadar çift sayıları yazdıran bir `for` döngüsü yaz. `.step_by(2)` kullan:
>     `for i in (2..=10).step_by(2)`.

## Kendin yap

> **Kendin yap.**
>
> Bir `fn is_leap(year: u32) -> bool` fonksiyonu yaz. Bir yıl 4’e bölünüyorsa artık yıldır; 100’e
> bölünen yıllar hariç, ama onlar da 400’e bölünüyorsa artık yıldır. Sonra 1896’dan 1912’ye kadar
> her yılın artık yıl olup olmadığını yazdır.
>
> İpucu: koşulları `&&` (ve), `||` (veya) ve `!` (değil) ile birleştirebilirsin.

## Kendini sına

> **Kendini sına.**
>
> 1.  Bir fonksiyon `a * b;` ile, yani noktalı virgülle bitiyor ve `-> i32` var. Derleyici ne der,
>     düzeltme nedir?
> 2.  Bu bloğun değeri nedir? `{ let a = 2; a + 1 }`
> 3.  `for i in 1..5` döngüsü 5’i de kapsar mı?
> 4.  Rust `if 1 { ... }` ifadesini neden reddeder?
> 5.  *[2](02-values-and-variables.md). bölümden:* `let x = 5;` ardından `let x = "five";` ne yapar
>     ve neden çalışır?
> 6.  *[2](02-values-and-variables.md). bölümden:* Değiştirebileceğin bir değişkeni nasıl yaparsın?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-03-functions-and-control-flow)

> **Özet.**
>
> - Bir fonksiyon türü belirtilmiş parametreleri ve `->` ile bir dönüş türünü sıralar. Noktalı
>   virgülsüz son ifade, fonksiyonun değeridir.
> - Noktalı virgül bir ifadeyi, değeri olmayan bir deyime çevirir.
> - `if` koşulları `bool` olmalıdır ve `if`’in kendisi bir değer verebilir.
> - `loop`, `while` ve `for` işi tekrarlar. Genellikle seçilen, bir aralık üzerinde `for`’dur.
