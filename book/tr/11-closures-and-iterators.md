<!-- i18n: source=73d54996 status=draft -->

# Kapanışlar ve yineleyiciler

<div class="lede">

Sayaçlı döngüler ve `if`’ler işe yarar, ama birçok Rust programcısı daha kısa bir stili tercih eder:
bir listeye ne olacağını adım adım anlat, döngüyü Rust kursun. Bu stil iki fikre dayanır: kapanış
denen, adı olmayan küçük fonksiyonlar ve yineleyiciler.

</div>

> **Neler öğreneceksin.**
>
> - Kapanış nedir ve çevresindeki değişkenleri nasıl kullanabilir.
> - Yineleyici nedir ve `map`, `filter`, `sum` ile `collect` nasıl birbirine uyar.
> - Yineleyici kodu neden tembeldir.
> - `iter()`, `iter_mut()` ve `into_iter()` arasındaki fark.

## Kapanışlar

**Kapanış (closure)**, başka kodun ortasında yazılan, adı olmayan küçük bir fonksiyondur.
Parametreleri dikey çubukların `| |` arasına gider, ardından gövdesi gelir.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Çıktı**

``` text
5
42
```

Türleri atlayabilirsin, çünkü Rust onları kapanışın nasıl kullanıldığından çıkarır. Birden çok satır
için fonksiyonlarda olduğu gibi süslü parantez kullan.

Bir kapanış çevresindeki değişkenleri de **kullanabilir**. Sıradan bir fonksiyon kullanamaz.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Çıktı**

``` text
15
30
```

Kapanış `factor` değişkenini ödünç alarak *yakalar*, bu yüzden olağan kurallar geçerlidir: kapanış
var olduğu sürece `factor` değiştirilemez. Kapanışın sahipliği almasını istiyorsan çubuklardan önce
`move` sözcüğünü koy. Buna çoğunlukla iş parçacıkları (thread) başlatırken ihtiyaç duyacaksın, o
yüzden sonraya bırakıyoruz.

Kapanışlar çoğunlukla senden biraz davranış bekleyen başka fonksiyonlara verilir. En bilinenleri
sonraki başlıktaki yineleyici metotlarıdır.

## Yineleyiciler

**Yineleyici (iterator)**, sana öğeleri teker teker veren şeydir. Birini `for x in &v` içinde zaten
kullanıyorsun. `for` döngüsü, öğe kalmayana kadar yineleyiciden sıradaki öğeyi ister.

Yineleyicilerin işe yarar birçok metodu vardır. İşte Rust’ta en yaygın kalıp, bir *boru hattı
(pipeline)*: birkaç öğeyle başla, onları adım adım değiştir ve sonucu topla (Şekil 15).

<figure>
<img src="figures/iterator.svg"
alt="Şekil 15. Bir yineleyici boru hattı. Her adım küçük bir iş yapar. collect sonuçları isteyene kadar hiçbir şey çalışmaz." />
<figcaption aria-hidden="true"><strong>Şekil 15.</strong> Bir yineleyici boru hattı. Her adım küçük
bir iş yapar. collect sonuçları isteyene kadar hiçbir şey çalışmaz.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Çıktı**

``` text
[20, 40, 60]
```

Onu yukarıdan aşağı bir cümle gibi oku: *sayıları al, çift olanları tut, her birini on ile çarp, bir
listede topla.*

- `.iter()`, her öğeyi **ödünç alan** bir yineleyici başlatır (yani her `n` bir `&i32`’dir).
- `.filter(|n| ...)`, kapanışın `true` döndürdüğü öğeleri tutar. Burada `n` bir `&&i32`’dir. `*n`
  bir `&` işaretini kaldırır ve Rust `%` ile hâlâ bir `&i32` kullanabilir. Düz sayıyı almak için bir
  sonraki örnekte olduğu gibi `**n` yaz.
- `.map(|n| n * 10)`, her öğeyi başka bir şeye çevirir.
- `.collect()`, sonuçları yeni bir koleksiyonda toplar. `Vec<i32>` tür belirtimi ona hangi türü
  istediğini söyler.

Her zaman kullanacağın başka metotlar:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Çıktı**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` hepsini toplar. `count` sayar. `find` ilk eşleşmeyi verir; hiç eşleşme olmayabileceği için bir
`Option` olarak. `any` ve `all` evet-hayır sorularını cevaplar. `enumerate` her öğeyi konumuyla
eşler, `zip` iki listede yan yana yürür. `take(2)` iki öğeden sonra durur.

### Yineleyiciler tembeldir

`map` ve `filter` gibi metotlar, çağırdığında hiçbir iş yapmaz. Bir *plan* kurarlar. İş yalnızca bir
şey sonuç istediğinde olur: `collect`, `sum` ya da bir `for` döngüsü gibi.

> **Önce tahmin et.**
>
> Bu program içinde bir `println!` olan bir yineleyici yapar, sonra “before collect” yazdırır, sonra
> toplar. Satırlar hangi sırayla çıkar?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Çıktı**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

`collect` çağrılana kadar hiçbir öğe ziyaret edilmedi. Tembellik iyidir: bir boru hattı veri
üzerinde tek geçiş yapar ve adımlar arasında geçici liste oluşturmaz. Bu yüzden yayın derlemesinde
genellikle elle yazacağın döngü kadar hızlı çalışır.

## Yineleyici başlatmanın üç yolu

Bir yineleyicinin öğelere nasıl davrandığı, sahiplik açısından önemlidir. Yaygın üç başlangıç var:

| Metot                                          | Sana ne verir                                                    | Sonra liste |
|------------------------------------------------|------------------------------------------------------------------|-------------|
| `.iter()`                                      | `&T`: her öğenin ödünç alınmış hâli                              | Hâlâ senin  |
| `.iter_mut()`                                  | `&mut T`: her öğenin değiştirilebilir biçimde ödünç alınmış hâli | Hâlâ senin  |
| Sahip olunan bir `Vec` üzerinde `.into_iter()` | `T`: öğenin kendisi                                              | **Tükenir** |

(`for x in &v` içindeki gibi, *ödünç alınmış* bir liste üzerinde `.into_iter()`, `&T` verir ve
listeye dokunmaz.) Bir nedenin yoksa `.iter()` kullan. `into_iter()`, öğeleri dışarı almak istediğin
zaman içindir; örneğin `String`’leri yeni bir listeye taşımak için. Ondan sonra eski liste gitmiştir
ve bu, [4](04-ownership.md). bölümde öğrendiğin taşımanın aynısıdır:

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Derleyici ne diyor**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

Derleyici suçlunun adını bile veriyor: *moved due to this method call* notu. Çözüm, her adı yalnızca
ödünç alan `.iter()` ve `.map(|n| n.to_uppercase())` kullanmaktır.

## Kapanışla sıralama

Sıralama, kapanış kullanmak için iyi bir yerdir:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Çıktı**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key`, kapanışın hesapladığı bir değere göre sıralar. Eşit anahtarlar önceki sıralarını
korur (yani `kiwi`, `pear`’dan önce kalır). `sort_by` sana karşılaştırman için iki öğe verir ve
`b.cmp(a)` sırayı tersine çevirir.

> **Başka bir dilden mi geliyorsun?.**
>
> - **Python:** `filter(...).map(...)`, bir üreteç (generator) boru hattına ya da liste üreteciyle
>   (list comprehension) yazılan koda benzer: `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()`, `array.filter().map()` demektir. Fark:
>   Rust’ta tembeldir ve geçici dizi oluşturmaz.
> - **Java:** `Stream` API’sidir. **C#:** LINQ’tir. **C++:** ranges’tir.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program her sayının karesini alır ve toplamı yazdırır. Satırları sıraya koy.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Dene

> **Dene.**
>
> 1.  İlk boru hattındaki filtreyi, 3’ten büyük sayıları tutacak biçimde değiştir.
> 2.  Bir sözcük listesini, `.map(|w| w.len())` ile uzunluklarının listesine çevir.
> 3.  Bir liste üzerinde `.iter().max()` ve `.iter().min()` kullan. Hangi türü döndürüyorlar? Neden?
> 4.  Önceki bir bölümden bir `for` döngüsünü yineleyici boru hattı olarak yeniden yaz.

## Kendin yap

> **Kendin yap.**
>
> `let text = "the quick brown fox jumps over the lazy dog";` verildiğinde şunları yazdıran bir
> program yaz:
>
> 1.  kaç sözcüğün 3’ten fazla harfi olduğunu,
> 2.  en uzun sözcüğü, `.split_whitespace().max_by_key(|w| w.len())` kullanarak,
> 3.  sözcüklerin büyük harfli hâllerinden oluşan bir `Vec<String>`.

## Kendini sına

> **Kendini sına.**
>
> 1.  `|a, b| a + b` ne anlama gelir?
> 2.  Bir fonksiyon kullanamazken, bir kapanış neden kendi dışında tanımlanmış bir değişkeni
>     kullanabilir?
> 3.  Yineleyiciler için *tembel* ne demek? İş ne zaman yapılır?
> 4.  `Vec<String>` için `.iter()` ile `.into_iter()` arasındaki fark nedir?
> 5.  `.collect()` neyi bilmek zorundadır ve ona bunu nasıl söylersin?
> 6.  *[9](09-errors.md). bölümden:* `?` bir `Err` üzerinde ne yapar?
> 7.  *[8](08-collections.md). bölümden:* `get` ne döndürür?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-11-closures-and-iterators)

> **Özet.**
>
> - Kapanış, adı olmayan küçük bir fonksiyondur: `|x| x * 2`. Çevresindeki değişkenleri
>   kullanabilir.
> - Yineleyici boru hattı `.iter()` ile başlar, öğeleri `map` ve `filter` ile değiştirir, `collect`,
>   `sum` ya da benzeriyle biter.
> - Yineleyiciler tembeldir: tek geçiş, geçici liste yok ve yayın derlemesinde genellikle elle
>   yazılmış bir döngü kadar hızlı.
> - `.iter()` ödünç alır, `.iter_mut()` değiştirilebilir biçimde ödünç alır, `.into_iter()` öğeleri
>   alır ve listeyi tüketir.
