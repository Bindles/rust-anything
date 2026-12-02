<!-- i18n: source=a09ed981 status=draft -->

# Koleksiyonlar: Vec, String ve HashMap

<div class="lede">

Dizilerin boyutu sabittir. Gerçek programlar ise büyüyen listelere, değişen metne ve ada göre
aramaya ihtiyaç duyar. Standart kütüphane bunun için üç koleksiyon verir; yeni başlayanın
ihtiyacının çoğunu bunlar karşılar.

</div>

> **Neler öğreneceksin.**
>
> - Büyüyebilen bir liste olan `Vec<T>` nasıl kullanılır.
> - `String` gerçekte nasıl çalışır ve ona neden bir sayıyla indeks veremezsin.
> - Bir şeyi anahtarıyla aramak için `HashMap<K, V>` nasıl kullanılır.
> - Sahiplik ve ödünç alma, koleksiyonların içindeki değerlere nasıl uygulanır.

## Vec: büyüyen bir liste

Bir `Vec<T>` (“vektör” diye oku), tek bir `T` türünden istediğin kadar değeri art arda tutar.
Değerler öbekte (heap) yaşar; bu yüzden liste program çalışırken büyüyebilir.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Çıktı**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` boş bir liste yapar, `push` sona ekler. `vec![...]` makrosu başlangıç değerleri olan
bir liste yapar. Bir öğeyi `scores[0]` ile okursun; sayma sıfırdan başlar.

### İndeks yanlış olduğunda

> **Önce tahmin et.**
>
> Orada olmayan bir öğeyi istersen ne olur? Örneğin üç öğelik bir listede `v[99]`.

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Program ne diyor**

``` text
index out of bounds: the len is 3 but the index is 99
```

Program bir *panikle* durur. Bu, güvenli bir başarısızlık biçimidir: C’de olabileceği gibi senin
olmayan belleği okumak yerine programı bir mesajla bitirir. Eksik bir öğe yazılım hatası değil de
olağansa, bir `Option` döndüren `get`’i kullan:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Çıktı**

``` text
no item at 99
Some(2)
```

### Bir Vec’i gezmek

`for` kullan. Okumak için listeyi `&` ile, her öğeyi değiştirmek için `&mut` ile ödünç al. Ödünç
almadan `for x in v` yazarsan döngü listeyi **alır**, çünkü `for` gezdiği şeyi taşır.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Çıktı**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

İkinci döngüde `x` bir `&mut i32` değeridir: öğeye bir referans. `*x *= 10` içindeki `*`, “`x`’in
işaret ettiği şey” demektir. Sayının kendisini değiştirmek için ona ihtiyacın var.

[5](05-borrowing.md). bölümdeki kuralla burada da karşılaştın. Bir döngü `v`’yi okurken ona `push`
yapamazsın. Döngü bir `&` referansı tutar, bu yüzden yazan beklemelidir.

### Bir Vec nasıl büyür

Bir `Vec` yedek yer tutar; böylece çoğu `push` yeni bellek istemez. *Uzunluğu (length)*, tuttuğu öğe
sayısıdır. *Kapasitesi (capacity)*, yeri olan öğe sayısıdır. Dolduğunda daha büyük, genellikle iki
kat büyük bir blok ister ve öğeleri oraya taşır. Bunu ölçtük (Şekil 13). Bunu yönetmen gerekmez.
Yine de bilmeye değer, çünkü [5](05-borrowing.md). bölümdeki `push`’un neden bir referansı geçersiz
kılabildiğini açıklar.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Çıktı**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Şekil 13. 100 değer eklenirken bir Vec&lt;i32&gt; değerinin kapasitesi. Kesin sayılar bir uygulama ayrıntısıdır ve Rust’ın başka sürümlerinde değişebilir." />
<figcaption aria-hidden="true"><strong>Şekil 13.</strong> 100 değer eklenirken bir
<code>Vec&lt;i32&gt;</code> değerinin kapasitesi. Kesin sayılar bir uygulama ayrıntısıdır ve Rust’ın
başka sürümlerinde değişebilir.</figcaption>
</figure>

## String: büyüyen metin

Bir `String`, geçerli metin olduğu bilinen bir bayt `Vec`’idir. Bu yüzden ikisi birbirine benzer
davranır. Bir tane yaparsın, ona eklersin ve metinleri birleştirirsin:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Çıktı**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

`a + "-" + &b` ifadesine bak. `+`, `a`’yı değer olarak alır; yani `a` taşınır ve bir daha
kullanılamaz. Sağ taraf ödünç alınmış metindir. `format!` makrosu kolay yoldur: `println!` gibi
çalışır, yeni bir `String` verir ve hiçbir şeyi taşımaz.

### Bir String’e neden indeks veremezsin

Başka bir dilde muhtemelen `s[0]` denemişsindir. Rust hayır der.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Derleyici ne diyor**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

Sebep Unicode’dur. Metin UTF-8 olarak saklanır; burada bir karakter bir ila dört bayt tutabilir. 0.
bayt bir karakterin yarısı olabilir. `"héllo"` metninin baytlarını ve karakterlerini say:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Çıktı**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` **baytları** sayar. `é` iki bayt tutar. Karakterleri gezmek için `.chars()` kullan (iki
parça olarak yazılmış aksanlı bir harf iki sayılır). Aralıkla dilimlemeyi (`&s[0..2]`) yalnızca bayt
konumlarından eminsen yap. Bir karakteri ortadan kesen dilim panik yapar. Burada katı olmak, bir
sürü metin hatasını önler.

## HashMap: anahtarla arama

Bir karma tablo (hash map), yani `HashMap<K, V>`, çiftler saklar: `K` türünden bir anahtar ve `V`
türünden bir değer. Bir değeri anahtarıyla istersin ve hızlıca bulunur. Başka dillerin sözlük, map
ya da nesne dediği şeydir.

`HashMap`, Rust’ın her programa kendiliğinden getirdiği adlar listesinde (prelude) yok; bu yüzden
`use` ile içeri al:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Çıktı**

``` text
Some(36)
None
2
Some(37)
```

Anahtar olmayabileceği için `get` bir `Option` döndürür. Var olan bir anahtarı eklemek, değerini
değiştirir. Buradaki anahtarlar sahip olunan `String`’ler olduğu için `insert` onları alır: sahip
artık karma tablodur.

### entry ile saymak

Çok yaygın bir iş şudur: “Bu anahtarın sayacına bir ekle; anahtar yeniyse sıfırdan başla.” `entry`
metodu bunu tek satırda yapar:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Çıktı**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Anahtar satırı parça parça oku. `counts.entry(word)` anahtarı arar. `.or_insert(0)` anahtar yeniyse
bir `0` koyar ve her iki durumda da değere değiştirilebilir bir referans verir. Sonra `*` ve `+= 1`
bir ekler.

> **Dikkat.**
>
> Bir `HashMap`’in **sabit bir sırası yoktur**. Döngüyle yazdırırsan sıra çalıştırmalar arasında
> değişebilir. Sıra önemliyse, örnekte olduğu gibi öğeleri önce bir `Vec`’e topla ve sırala.

> **Başka bir dilden mi geliyorsun?.**
>
> - **Python:** `Vec` bir `list`’tir, `HashMap` bir `dict`’tir. Python’un `dict`’i ekleme sırasını
>   hatırlar, Rust’ın `HashMap`’i hatırlamaz. Sıralanmış `Vec`, `sorted(d.items())` gibidir.
> - **JavaScript:** `Vec` bir `Array`’dir, `HashMap` bir `Map`’tir. Rust listeleri yalnızca tek bir
>   tür tutar.
> - **Java ve C#:** `Vec<T>`, `ArrayList<T>`/`List<T>` demektir; `HashMap<K, V>` ise
>   `HashMap`/`Dictionary` demektir.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program bir listeden 50’nin üstündeki puanları tutar ve kaç tane olduğunu yazdırır. Satırları
> sıraya koy.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Dene

> **Dene.**
>
> 1.  `scores`’un son öğesini çıkaran bir satır ekle: `let last = scores.pop();`. `last` hangi
>     türde?
> 2.  Sayma örneğinde bir metindeki sözcükleri değil, bir sözcüğün **harflerini** say. `.chars()`
>     kullan.
> 3.  Bir `String` üzerinde `let c = s.chars().nth(0);` dene. Ne döndürüyor?
> 4.  `v.push(4)` satırını `for x in &v` döngüsünün içine koy ve hatayı oku.

## Kendin yap

> **Kendin yap.**
>
> Addan telefon numarasına bir karma tablo saklayan, üç kayıt ekleyen ve sonra biri var, biri yok
> iki adı arayan bir program yaz. Olmayan için `match` ile `not found` yazdır.
>
> Ek görev: en uzun sözcüğü, liste boşsa `None` döndüren
> `fn longest(words: &[String]) -> Option<&String>` fonksiyonunu yaz.

## Kendini sına

> **Kendini sına.**
>
> 1.  `Vec::get(i)` ne döndürür ve `v[i]` ifadesinden farkı nedir?
> 2.  `for x in v` neden döngüden sonra `v`’yi kullanmanı engeller ve `v`’yi korumak için ne
>     yazarsın?
> 3.  Rust neden `my_string[0]` ifadesine izin vermez?
> 4.  `*counts.entry(word).or_insert(0) += 1;` ne yapar?
> 5.  Bir `HashMap`’i yazdırmadan önce neden sıralamalısın?
> 6.  *[7](07-enums-and-match.md). bölümden:* `Option<T>` türünün iki varyantı nedir?
> 7.  *[5](05-borrowing.md). bölümden:* Bir `Vec`’in bir öğesine referans tutarken ona neden `push`
>     yapamazsın?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-08-collections)

> **Özet.**
>
> - `Vec<T>` büyüyebilen bir listedir. Eksik bir öğe olağansa `get` kullan.
> - `String`, UTF-8 olarak saklanan, büyüyebilen metindir. Ona sayıyla indeks veremezsin ama
>   `chars()` ile karakterlerini gezebilirsin.
> - `HashMap<K, V>` değerleri anahtarla arar. Saymanın ya da gruplamanın yolu
>   `entry(...).or_insert(...)` kalıbıdır.
> - Koleksiyonlar öğelerinin sahibidir. Öğeleri almadan okumak ya da değiştirmek için ödünç al (`&`,
>   `&mut`).
