<!-- i18n: source=e6fe90b8 status=draft -->

# Referanslar ve ödünç alma

<div class="lede">

Önceki bölüm bir sorunla bitti: bir fonksiyona değer vermek, onu kaybetmek demek. Çözüm, fonksiyonun
değeri bunun yerine *ödünç almasına* izin vermek. Ödünç almanın tek bir basit kuralı var ve
göreceğin ödünç alma hatalarının çoğu o kuralı bozmaktan gelir.

</div>

> **Neler öğreneceksin.**
>
> - `&` işareti, kodun bir değere sahip olmadan ona bakmasını nasıl sağlar.
> - `&mut` referansı, kodun ödünç alınmış bir değeri değiştirmesini nasıl sağlar ve aynı anda neden
>   yalnızca bir tane olabilir.
> - Kural: çok sayıda okuyan ya da tek bir yazan; ikisi asla bir arada olmaz.
> - Dilim (slice) nedir ve metin parametreleri için doğru tür neden `&str`.

## Ödünç almak: bak, alma

**Referans** (reference), başkasının sahip olduğu bir değere ulaşmak için izleyebileceğin bir
adrestir. Bir tanesini `&` ile yaparsın. Referans yapmaya **ödünç alma** (borrowing) denir:
kütüphaneden alınan bir kitap gibi onu kullanabilirsin ve geri vermen gerekir. Ona sahip değilsin.

Bu programı [4](04-ownership.md). bölümün sonundaki hantal olanla karşılaştır:

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Çıktı**

``` text
'Ada Lovelace' has 12 bytes
```

Bütün işi iki küçük işaret yapar. Çağrıdaki `&name`, `name`’i fonksiyona *ödünç verir*. İmzadaki
`s: &String`, parametrenin bir `String` referansı olduğunu söyler. `length` bitince `s` kapsam
dışına çıkar, ama metne sahip olmadığı için hiçbir şey yok edilmez. Çağrıdan sonra `main` hâlâ
`name`’e sahiptir ve onu yazdırabilir.

*Ödünç almak* sözcüğü tam yerindedir. Sahip, baştan sona sahip olarak kalır.

## Ödünç alınmış bir değeri değiştirmek

> **Önce tahmin et.**
>
> Bu fonksiyon, ödünç alınmış metne bir ünlem işareti eklemeye çalışıyor. Derlenir mi?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**Derleyici ne diyor**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

Düz bir `&` referansı salt okunurdur; tıpkı bir değişkenin, `mut` yazmadıkça değiştirilememesi gibi.
Ödünç alınmış bir değeri değiştirmek için **değiştirilebilir referansa** (mutable reference)
ihtiyacın var; bu, `&mut` ile yazılır. Değişken, çağrı ve parametrenin üçü de bunu söylemelidir:

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Çıktı**

``` text
hi!!
```

Üç yer `mut` der: değişken (`let mut s`), çağrı (`&mut s`) ve parametre (`&mut String`). Bu bilerek
böyle. Kodu okuyan biri, yalnızca çağrıya bakarak `s`’nin değişebileceğini görebilir.

## Kural: çok sayıda okuyan ya da tek bir yazan

Rust’ın referanslarını güvenli kılan kural şu. Herhangi bir anda şunlardan yalnızca biri olabilir:

- **istediğin sayıda `&` referansı** (okuyanlar) **ya da**
- **tam olarak bir `&mut` referansı** (yazan),

ikisi birden asla olamaz.

Bu, bir ilan tahtasıyla aynı fikirdir. Birçok kişi onu birlikte okuyabilir. Biri tahtayı yeniden
boyarken kimse onu okumamalı ya da boyamamalı, çünkü karmaşa görürdü. Rust bu kuralı program
derlenirken denetler; bu yüzden çalışma zamanında hiçbir şeye mal olmaz.

Şimdi kuralı bozalım. (Önce fikri Şekil 10 gösteriyor.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Şekil 10. v ile satır satır neler yapabilirsin. first referansı yaşarken (kodun ikinci ve üçüncü satırları), v okunabilir ama değiştirilemez. first değişkeninin son kullanımından sonra v yine tamamen kullanılabilir." />
<figcaption aria-hidden="true"><strong>Şekil 10.</strong> v ile satır satır neler yapabilirsin.
first referansı yaşarken (kodun ikinci ve üçüncü satırları), v okunabilir ama değiştirilemez. first
değişkeninin son kullanımından sonra v yine tamamen kullanılabilir.</figcaption>
</figure>

> **Önce tahmin et.**
>
> `first`, `v`’nin ilk öğesine bir referanstır. Sonra `v` değişir, sonra `first` yazdırılır.
> Derlenir mi? Derlenmeyeceğini düşünüyorsan, derleyici hangi satırı suçlar?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Derleyici ne diyor**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Bu neden tehlikeli? `push` daha fazla yere ihtiyaç duyabilir; bu durumda bütün sayıları bellekte
yeni bir yere taşıyıp eski yeri serbest bırakabilir. O zaman `first`, serbest bırakılmış belleği
gösterirdi. C ya da C++’ta bu derlenir ve bazen çöker. Rust’ta program derlenemez.

Hata yine üç satırla bir hikâye anlatır: okuyanın nerede oluşturulduğu (3. satır), yazanın nerede
başlamaya çalıştığı (4. satır) ve okuyanın nerede **yeniden kullanıldığı** (5. satır). Önemli olan
son satırdır. Ödünç alma, yapıldığı yerden **son kullanıma** kadar sürer; bloğun sonuna kadar değil.
`println!` satırını `push`’un üstüne taşı, program derlenir:

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Çıktı**

``` text
1
[1, 2, 3, 4]
```

Aynı anda iki yazan da aynı kuralı bozar:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**Derleyici ne diyor**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **Aklında kalacak resim.**
>
> **Her değişkenin izinleri olduğunu düşün.** Değerin sahibi olan ve `mut` ile işaretlenmiş bir
> değişkenin üç izni vardır: *okuma*, *yazma* ve *sahip olma*. Ona bir `&` referansı yaşadığı sürece
> yazma iznini ve değeri elden çıkarma (taşıma ya da yok etme) iznini kaybeder. Bir `&mut` referansı
> yaşadığı sürece, o referans işini bitirene kadar bütün izinlerini kaybeder. Referansın son
> kullanımı geçince izinler geri gelir.
>
> Bu düşünme biçimi Brown Üniversitesi’ndeki bir araştırmadan geliyor. Orada, sahipliği izinler
> olarak öğreten bir bölümü okuyanlar, bir sahiplik testinde özgün bölümü okuyanlardan daha yüksek
> puan aldı (Crichton, Gray ve Krishnamurthi, 2023). Yukarıdaki şekilde de aynı yaklaşımı
> kullanıyoruz.

> **Başka bir dilden mi geliyorsun?.**
>
> - **C ve C++:** Rust referansı bir işaretçiye ya da C++ referansına benzer; ancak her zaman
>   geçerlidir ve derleyici yukarıdaki kuralı denetler. Önlediği hatalar: yineleyicinin geçersiz
>   kalması (iterator invalidation), serbest bırakıldıktan sonra kullanma (use after free) ve veri
>   yarışları (data race).
> - **Python, JavaScript, Java:** Orada her nesne değişkeni zaten bir referanstır ve nesneyi herkes
>   her an değiştirebilir. Rust, kimin neyi değiştirebileceğini söylemeni ister ve bunu denetler.

## Bir referans sahibinden daha uzun yaşayamaz

Bir güvence daha var. Bir referans, yok edilmiş bir şeye asla işaret edemez.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**Derleyici ne diyor**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` yalnızca iç süslü parantezlerin içinde yaşar. Blok bitince `x` yok edilir. O zaman `r` hiçbir
şeyi göstermezdi. Rust bu programı reddeder. C’de derlenir ve anlamsız veri yazdırır ya da çöker.

## Dilimler: veriye açılan bir pencere

**Dilim** (slice), ardışık verinin bir parçasına referanstır. Başlangıca bir işaretçi ve bir uzunluk
tutar, hiçbir şeye sahip değildir.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Çıktı**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]`, “0’dan 5’e kadar olan baytlar, 5 dahil değil” demektir. `hello` değişkeninin türü
`&str`: *ödünç alınmış bir metin parçası*. `middle` değişkeninin türü `&[i32]`: *bir `i32` dizisinin
ödünç alınmış bir parçası*.

Dilimler gerçek bir hatayı çözer. İşte ilk sözcüğü, ilk boşluğun **konumunu** döndürerek bulan bir
fonksiyon:

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Çıktı**

``` text
end = 5, but s is now ""
```

Program derlenir ve yanlıştır. `end`, `s` ile hiçbir bağı olmayan bir sayıdır; bu yüzden `s`
temizlendikten sonra da `5` kalır. Onu `s`’yi dilimlemek için kullanmak panik yaptırırdı, çünkü `5`,
boş bir metnin sonunun ötesindedir. Derleyici `5`’in `s`’ye ait olduğunu bilemez. Bunun yerine bir
dilim döndür:

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**Derleyici ne diyor**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Şimdi daha önce gördüğün kural hatayı yakalar. `word`, `s`’yi okuyandır; `clear` ise yazandır ve
okuyan hâlâ kullanılacaktır. Sessiz kalan bir hata artık bir derleme hatasıdır ve nedenini söyleyen
bir mesajı vardır.

(Bu fonksiyonda `&s[..i]`, “baştan `i`’ye kadar” demektir. Dönüş türünün (`&str`) parametreyle gizli
bir bağlantısı vardır: sonuç `s`’den ödünç alır. Bunun gibi basit durumlarda derleyici bu bağlantıyı
kendisi doldurur. [Ek D](a4-next-steps.md)’de daha fazlasını anlatıyoruz.)

### Metin parametreleri için `&str` kullan

`"hello"` gibi metin değişmezleri (string literal) `&str` türündedir: programın kendi içindeki metne
açılan dilimlerdir. Tam türleri `&'static str` biçimindedir; buradaki `'static`, metnin program
kadar yaşadığı anlamına gelir. `&str` alan bir fonksiyon bir değişmezi, bir `String`’in bir
parçasını ve `&` ile ödünç alınmış bütün bir `String`’i kabul eder:

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Çıktı**

``` text
LITERAL
RUST
RU
```

Bu yüzden yalnızca okuduğun parametreler için `&String` yerine `&str`, `&Vec<T>` yerine `&[T]`
tercih et. Fonksiyon daha çok yerde kullanılabilir olur ve bunun hiçbir maliyeti yoktur.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program bir `String`’i, sonuna bir sözcük ekleyen bir fonksiyona ödünç verir, sonra yazdırır.
> Satırları sıraya koy.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Dene

> **Dene.**
>
> 1.  `first` ve `push` örneğinde `v.push(4)` satırını `let first = &v[0];` satırının üstüne taşı.
>     Derlenir mi? Neden?
> 2.  Aynı `String`’e aynı anda iki `&` referansı yap ve ikisini de yazdır. Bu çalışır. Kuralı neden
>     bozmaz?
> 3.  Aynı değere bir `&` ve bir `&mut` referansı yap, sonra ikisini de kullan. Hatayı oku.
> 4.  `numbers: &[i32]` parametresi olan bir fonksiyona bir dizinin dilimini ver.

## Kendin yap

> **Kendin yap.**
>
> Bir metindeki en uzun sözcüğü döndüren `fn longest_word(text: &str) -> &str` fonksiyonunu yaz.
> Sözcükleri gezmek için `text.split_whitespace()` kullan. Sonra onu bir değişmezle ve bir `String`
> ile çağır.
>
> Metni yerinde büyük harfe çeviren `fn make_loud(s: &mut String)` fonksiyonunu yaz.
> (`*s = s.to_uppercase();` kullan. `*`, “`s`’nin işaret ettiği değer” demektir.)

## Kendini sına

> **Kendini sına.**
>
> 1.  `&` ile `&mut` arasındaki fark nedir?
> 2.  Ödünç alma kuralını tek cümleyle söyle.
> 3.  `let first = &v[0]; v.push(4); println!("{first}");` neden bir hatadır?
> 4.  `"hello"` ifadesinin türü nedir?
> 5.  `fn count(text: &str)` tanımı, `fn count(text: &String)` tanımından neden daha iyidir?
> 6.  *[4](04-ownership.md). bölümden:* `a` bir `String` iken `let b = a;` satırından sonra `a`’yı
>     neden yazdıramazsın?
> 7.  *[3](03-functions-and-control-flow.md). bölümden:* Son satırı `x + 1;` olan bir fonksiyon ne
>     döndürür?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-05-borrowing)

> **Özet.**
>
> - `&x` sahip olmadan ödünç alır. `&mut x` değiştirme izniyle ödünç alır.
> - Çok sayıda okuyan ya da tek bir yazan; ikisi asla bir arada olmaz. Ödünç alma, son kullanıma
>   kadar sürer.
> - Bir referans, işaret ettiği değerden asla daha uzun yaşayamaz.
> - Dilim (`&str`, `&[T]`), ardışık verilere açılan, ödünç alınmış bir penceredir.
> - **Aklında kalacak resim:** Her değişkenin izinleri vardır (okuma, yazma, sahip olma) ve ödünç
>   almalar, bitene kadar bunların bir kısmını elinden alır.
