<!-- i18n: source=5b41a157 status=draft -->

# Sahiplik

<div class="lede">

Rust’ı, bilebileceğin bütün dillerden ayıran fikir bu. Görmek biraz zaman alır. Bu bölümü yavaş oku,
her örneği çalıştır ve iki kez okumaya hazır ol. Bu normaldir; kötü gittiğin anlamına gelmez.

</div>

> **Neler öğreneceksin.**
>
> - Değerlerin bellekte nerede yaşadığı: yığın ve öbek.
> - Üç sahiplik kuralı.
> - *Taşıma* (move) nedir ve derleyici taşınmış bir değeri kullanmanı neden engeller.
> - Taşıma, kopyalama ve klonlama arasındaki fark.
> - Bir fonksiyona değer verdiğinde ne olur.

## Sahipliğin çözdüğü sorun

Her programın verileri için belleğe ihtiyacı vardır. Bu belleğin bir kısmı program çalışırken
alınır; örneğin bir dosya okuduğunda ya da kullanıcının girdisinden bir liste oluşturduğunda. Artık
gerekmediğinde belleği birinin geri vermesi gerekir. Bunu yapmanın yaygın üç yolu var.

- **Çöp toplayıcı** (garbage collector; Java, Go, JavaScript ve benzer bir biçimde Python). Dilin
  çalışma zamanının bir parçası kullanılmayan verileri arar ve serbest bırakır. Senin için kolaydır,
  ama program çalışırken zamana ve belleğe mal olur.
- **El ile** (C, C++). Belleği kendin serbest bırakırsın. Bu hızlıdır ve yanlış yapması kolaydır:
  çok erken serbest bırakırsan ölü veriyi kullanırsın, iki kez serbest bırakırsan belleği bozarsın,
  unutursan bellek sızar.
- **Sahiplik** (ownership; Rust). Derleyicinin denetlediği küçük bir kural kümesi, her bellek
  parçasının ne zaman serbest bırakılacağına karar verir. Çöp toplayıcı yoktur, elle `free` yoktur.
  Kodun bir kuralı çiğnerse derlenmez.

Rust yolunun bedeli, kuralları öğrenmek zorunda olmandır. Bu bölümün geri kalanı o kurallardır.

## Veri için iki yer: yığın ve öbek

Bilgisayar verilerini iki yerde tutar. Her biri için kabaca bir resim yeterli.

**Yığın** (stack) hızlı ve düzenlidir. Bir tabak yığını düşün. Tabağı yalnızca en üste koyabilir,
yalnızca en üstten alabilirsin. Boyutu önceden bilinen her değişken, örneğin bir `i32`, burada
yaşar. Bir fonksiyon bitince onun tabakları kaldırılır.

**Öbek** (heap) büyük, açık bir alandır. Boyutu önceden bilinmeyen bir şey için, örneğin
kullanıcının yazdığı bir metin için, yer gerektiğinde öbekten bir parça istersin ve onun adresini
alırsın. Bu adres küçüktür ve boyutu sabittir; bu yüzden yığında durabilir. İşaret ettiği veri, biri
onu serbest bırakana kadar öbekte kalır.

`String` ikisini de kullanır (Şekil 6). Yığında üç küçük alan tutar: karakterleri gösteren bir
işaretçi (pointer), şu anda kaç karakteri olduğu (*uzunluk*, length) ve ne kadar yer ayırdığı
(*kapasite*, capacity). Karakterlerin kendisi öbektedir.

<figure>
<img src="figures/stack-heap.svg"
alt="Şekil 6. Bir String iki yerde yaşar. Küçük, sabit boyutlu parça yığındadır ve öbekteki metni gösterir." />
<figcaption aria-hidden="true"><strong>Şekil 6.</strong> Bir String iki yerde yaşar. Küçük, sabit
boyutlu parça yığındadır ve öbekteki metni gösterir.</figcaption>
</figure>

Bölümün geri kalanında aklında tutacağın resim bu. Sahiplik çoğunlukla öbekteki parçayla ilgilidir:
*onu serbest bırakmaktan kim sorumlu?*

## Üç kural

> **Aklında kalacak resim.**
>
> 1.  Her değerin bir **sahibi** (owner) vardır: şimdilik bir değişken.
> 2.  Aynı anda yalnızca **bir sahip** olabilir.
> 3.  Sahip **kapsam dışına çıktığında** değer **yok edilir** (drop): belleği serbest kalır.

*Kapsam* (scope), bir değişkenin var olduğu kod parçasıdır. `let` ile başlar ve içinde bulunduğu
bloğu kapatan süslü parantez `}` ile biter.

Bu kuralların çalıştığını izleyebilirsin. Aşağıdaki program, yok edildiğinde bir mesaj yazdıran
küçük bir tür tanımlar. Türün nasıl yazıldığını şimdi inceleme. Yalnızca çıktıya bak.

> **Önce tahmin et.**
>
> Üç değer oluşturuluyor: `a`, `b` ve `c`. Sence “drop” satırları hangi sırayla çıkacak?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Çıktı**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b`, bloğu biter bitmez yok edilir. `main`’in sonunda değerler oluşturuldukları sıranın **tersine**
yok edilir: önce `c`, sonra `a`. Hiçbir şeyi serbest bırakmak için tek satır yazmadın. Rust çağrıyı
senin yerine, bloğu kapatan süslü parantezin olduğu yere ekledi.

## Bir değeri taşımak

Şimdi insanları şaşırtan kısım. Önce sayılarla bir program:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Çıktı**

``` text
x = 5, y = 5
```

İkisi de kullanılabilir. Şimdi aynı biçim, bu kez bir `String` ile.

> **Önce tahmin et.**
>
> Bu derlenir mi? Yalnızca iki olası cevap var ve üç kuralı zaten biliyorsun.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Derleyici ne diyor**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Derlenmez. Hatayı bir hikâye gibi oku (Şekil 7): `s1` 2. satırda doğdu, 3. satırda *taşındı* ve 5.
satırda, gittikten sonra kullanıldı.

<figure>
<img src="figures/error-anatomy.svg"
alt="Şekil 7. Yukarıdaki hata örnek alınarak bir derleyici hatasının parçaları. Uzun satırlar kısaltıldı. Numaraları sırayla oku: ne, nerede, nasıl başladı, nereye taşındı, kuralı hangi satır bozdu ve önerilen düzeltme." />
<figcaption aria-hidden="true"><strong>Şekil 7.</strong> Yukarıdaki hata örnek alınarak bir
derleyici hatasının parçaları. Uzun satırlar kısaltıldı. Numaraları sırayla oku: ne, nerede, nasıl
başladı, nereye taşındı, kuralı hangi satır bozdu ve önerilen düzeltme.</figcaption>
</figure>

`s1` neden gitti? `let s2 = s1;` satırının belleğe ne yaptığına bak (Şekil 8). Rust yığındaki üç
küçük alanı kopyalar: işaretçi, uzunluk, kapasite. Öbekteki metni **kopyalamaz**, çünkü metin
büyükse bu yavaş olabilir. Şimdi `s1` ve `s2` öbekteki aynı veriyi gösterir. İkisinin de yaşamasına
izin verilseydi, ikisi de sonunda onu serbest bırakmaya çalışırdı ve bellek iki kez serbest
bırakılırdı. Bu ciddi bir hatadır.

1.  ve 2. kural bunu önler. Yalnızca bir sahip olabilir; bu yüzden `let s2 = s1;` satırından sonra
    sahip `s2`’dir ve `s1` artık geçerli değildir. Değerin `s1`’den `s2`’ye **taşındığını**
    söyleriz.

<figure>
<img src="figures/move.svg"
alt="Şekil 8. let s2 = s1 ne yapar. Yalnızca yığındaki küçük parça kopyalanır. Eski değişkenin üstü çizilir; böylece öbekteki metni yalnızca tek bir sahip serbest bırakır." />
<figcaption aria-hidden="true"><strong>Şekil 8.</strong> let s2 = s1 ne yapar. Yalnızca yığındaki
küçük parça kopyalanır. Eski değişkenin üstü çizilir; böylece öbekteki metni yalnızca tek bir sahip
serbest bırakır.</figcaption>
</figure>

Taşıma, temizlikten kimin sorumlu olduğunu değiştirir. Öbekteki metin kopyalanmaz ve hiçbir şey
serbest bırakılmaz. Yalnızca yığındaki küçük parça kopyalanır (Şekil 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Şekil 9. Metnin sahibi kim, satır satır. Sahiplik, kodun ikinci satırında s1’den s2’ye geçer ve s2’nin bloğunu kapatan süslü parantez belleği serbest bırakır." />
<figcaption aria-hidden="true"><strong>Şekil 9.</strong> Metnin sahibi kim, satır satır. Sahiplik,
kodun ikinci satırında s1’den s2’ye geçer ve s2’nin bloğunu kapatan süslü parantez belleği serbest
bırakır.</figcaption>
</figure>

> **Başka bir dilden mi geliyorsun?.**
>
> - **Python ve JavaScript:** `s2 = s1`, aynı nesne için iki ad oluşturur ve iki ad da geçerli
>   kalır. Rust sahip olunan veri için buna izin vermez, çünkü belleği kimin serbest bırakacağını
>   bilemez.
> - **C++:** C++’ta `s2 = s1` bir kopya yapar. Rust’ın `let s2 = s1;` satırı `s2 = std::move(s1)`
>   gibi davranır; tek fark şu: taşıma kurucusu (move constructor) çalışmaz ve derleyici sonradan
>   `s1`’i kullanmanı **yasaklar**.
> - **Java ve Go:** Bunu hiç düşünmezsin, çünkü bir çöp toplayıcı halleder. Rust baştan biraz
>   düşünmeni ister; karşılığında çalışma zamanında çöp toplayıcı yoktur.

## Kopya: taşımanın taşıma olmadığı durum

`i32` örneği neden çalıştı? Çünkü bir tam sayı tamamen yığındadır. Öbekte verisi yoktur; bu yüzden
serbest bırakılacak bir şey de karışacak bir şey de yoktur. Böyle bir tür `Copy` olarak işaretlenir:
onu başka bir değişkene atamak gerçek, bağımsız bir kopya yapar ve iki değişken de geçerli kalır.

Şimdiye kadar tanıştığın türlerden şunlar `Copy`’dir: bütün tam sayılar, kayan noktalı sayılar,
`bool`, `char`, `&` referansları ve yalnızca `Copy` türlerden oluşan demetler ve diziler. `String`
değildir, çünkü öbekteki veriye sahiptir.

## Klon: istediğin kopya

Gerçekten iki ayrı `String` istiyorsan bunu `.clone()` ile söyle. Öbekteki veriyi de kopyalar.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Çıktı**

``` text
s1 = hello, s2 = hello
```

Şimdi öbekte iki ayrı veri parçası ve iki sahip var. Kodda `.clone()` görmek küçük bir işarettir:
*bu pahalı olabilir.* Rust öbekteki veriyi asla haberin olmadan kopyalamaz; kopyalandığını gösteren
işaret `.clone()` sözcüğüdür.

> **Dikkat.**
>
> Her sahiplik hatasını `.clone()` ekleyerek düzeltme. İşe yarar ama asıl soruyu gizler: *kodun bu
> parçası veriye sahip mi olmalı, yoksa yalnızca ona bakmalı mı?* Sonraki bölüm sana daha iyi bir
> cevap verir.

## Sahiplik ve fonksiyonlar

Bir fonksiyona değer vermek tıpkı `let` gibi çalışır. Değer taşınır.

> **Önce tahmin et.**
>
> `takes` bir `String` alır. Çağrıdan sonra `main`, `name`’i yazdırıyor. Çalışır mı?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Derleyici ne diyor**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)`, `String`’i fonksiyona verdi. Fonksiyonun parametresi `s` sahibi oldu; `takes` bitince
`s` kapsam dışına çıktı ve metin yok edildi. 8. satıra gelindiğinde yazdırılacak bir şey kalmamıştı.

Derleyicinin `note` satırına bak: *consider changing this parameter type to borrow instead* (“bu
parametrenin türünü, sahip olmak yerine ödünç alacak şekilde değiştirmeyi düşün”). Sonraki bölümün
fikri bu.

Bir çıkış yolu, değeri döndürerek geri vermektir:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Çıktı**

``` text
Ada!
```

Çalışır: `name` içeri taşınır, yeni bir sahip dışarı taşınır. Ama hantal da durur. “Bu metin ne
kadar uzun?” diye sormak istiyorsan, metni teslim edip geri almak istemezsin. Bunun için Rust’ta
*referanslar* (reference) vardır.

## Satırları sıraya koy

> **Satırları sıraya koy.**
>
> Bu program bir `String` yapar, bağımsız bir kopya oluşturur, kopyaya `!` ekler ve ikisini de
> yazdırır. Satırları sıraya koy.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Dene

> **Dene.**
>
> 1.  Klon örneğinden `.clone()` çağrısını kaldır ve hatayı oku.
> 2.  Sayı örneğindeki `x` ile `y` değişkenlerini `String` yap ve hangi satırın şikâyet ettiğine
>     bak.
> 3.  `Noisy` örneğinde yeni bir iç bloğun içine dördüncü bir `_d` değeri ekle ve çalıştırmadan önce
>     çıktıyı tahmin et.
> 4.  `takes(name)` çağrısını `takes(name.clone())` olarak değiştir. Derlenir. Bu doğru düzeltme mi,
>     yoksa daha iyisi var mı? (Cevabını sakla; [5](05-borrowing.md). bölüm buna yeniden dönüyor.)

## Kendini sına

> **Kendini sına.**
>
> 1.  Üç sahiplik kuralını söyle.
> 2.  `let b = a;` satırından sonra `a`’yı ne zaman hâlâ kullanabilirsin, ne zaman kullanamazsın?
> 3.  `.clone()` bir taşımanın yapmadığı neyi yapar?
> 4.  Bir değer ne zaman yok edilir?
> 5.  `takes` fonksiyonunun parametresi `String` ise, `takes(name)` çağırdığında `name`’e ne olur?
> 6.  *[3](03-functions-and-control-flow.md). bölümden:* Son satırı noktalı virgülle biten bir
>     bloğun değeri nedir?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-04-ownership)

> **Özet.**
>
> - Her değerin bir sahibi vardır. Sahip kapsamdan çıkınca değer yok edilir.
> - Sahip olunan bir değeri başka bir değişkene atamak ya da bir fonksiyona vermek onu **taşır**.
>   Eski değişken kullanılamaz.
> - Sayılar gibi yalnızca yığında duran basit türler `Copy`’dir; bu yüzden bunlar kopyalanır.
> - `.clone()` istenince gerçek bir kopya yapar.
> - **Aklında kalacak resim:** `String`, yığında duran ve öbekteki metni gösteren küçük bir şeydir;
>   ona tam olarak bir değişken sahiptir.
