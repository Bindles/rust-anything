<!-- i18n: source=d3597609 status=draft -->

# Merhaba, Cargo

<div class="lede">

Bu bölümde Rust’ı kuracak, ilk programını çalıştıracak ve her gün kullanacağın aracla tanışacaksın.
Ayrıca programı bilerek bozacaksın; böylece gördüğün ilk hata mesajı dostça olacak.

</div>

> **Neler öğreneceksin.**
>
> - Rust nasıl kurulur ve çalıştığı nasıl kontrol edilir.
> - `fn main` ve `println!` ne yapar.
> - `cargo new`, `cargo run` ve `cargo check` birbirine nasıl uyar.
> - Bir derleyici hatasının ilk satırları nasıl okunur.

## Rust’ı kur

Rust, `rustup` adlı küçük bir araçla kurulur. Derleyiciyi (`rustc`) ve derleme aracını (`cargo`)
kurar, ayrıca onları güncel tutar.

macOS’ta, Linux’ta ya da WSL’li Windows’ta bunu bir terminalde çalıştır:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

WSL’siz Windows’ta [rust-lang.org/tools/install](https://www.rust-lang.org/tools/install) adresinden
`rustup-init.exe` dosyasını indirip çalıştır. Önce Visual Studio C++ derleme araçlarını kurmanı
isteyebilir. Ekrandaki yönergeleri izle.

Terminali kapat ve yeni bir tane aç. Sonra iki aracı da kontrol et:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Çıktı**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

İki sürüm satırı görüyorsan hazırsın. “command not found” (“komut bulunamadı”) görüyorsan, terminal
kurulumdan henüz haberdar değildir. Kapat ve yeniden aç.

Bir metin editörüne de ihtiyacın var. *rust-analyzer* eklentisiyle [Visual Studio
Code](https://code.visualstudio.com/) iyi ve ücretsiz bir seçimdir. Yazarken hataların altını çizer.
Bu kitap için her editör olur.

## İlk programın

> **Önce tahmin et.**
>
> Bu programı oku. Henüz çalıştırma. Ne yazdırmasını bekliyorsun? Kaç satır çıktı olacak?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Bunu `main.rs` adlı bir dosyaya kaydet. Sonra derle ve çalıştır:

**Terminal**

``` bash
rustc main.rs
./main
```

Windows’ta `./main` yerine `main.exe` çalıştır.

**Çıktı**

``` text
Hello, Rust!
This is my first program.
```

İki satır, her `println!` için bir tane. Bunu tahmin ettiysen Rust’ı zaten doğru okuyorsun. Her
parçanın yaptığı şu:

**`fn main() { ... }`**, `main` adında bir *fonksiyon* tanımlar. Fonksiyon, adı olan bir kod
bloğudur. Her Rust programı `main`’de çalışmaya başlar. Süslü parantezler `{ }` fonksiyonun
gövdesinin nerede başlayıp bittiğini gösterir.

**`println!("...")`** metni yazdırır, sonra yeni satıra geçer. `!` önemlidir. Çağırdığın şeyin
sıradan bir fonksiyon değil, bir *makro* olduğunu söyler. Şimdilik makroyu, sıradan fonksiyonların
yapamadığı şeyleri yapabilen özel bir fonksiyon gibi düşün. Bu makro, içinde `{}` yer tutucuları
olan bir metin alır; yakında kullanacaksın.

**`;`** bir deyimi bitirir. Bir fonksiyonun içindeki hemen her satır noktalı virgülle biter.

**Girinti** için dört boşluk kullanılır. Rust girinti gerektirmez ama herkes kullanır ve `rustfmt`
aracı bunu senin yerine yapar.

## Gerisini Cargo yapar

`rustc`’yi elle çalıştırmak tek dosya için işe yarar. Gerçek programlar birçok dosyadan oluşur ve
başkalarının kütüphanelerini kullanır. Bunlar için `cargo` kullanırsın. Rust’ın derleme aracı, paket
yöneticisi ve test çalıştırıcısı tek programda (Şekil 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Şekil 4. Kaynak dosyadan çalışan programa. rustc, bir şey üretmeden önce kodunu denetler. Denetim geçerse bir program elde edersin. Geçmezse mesajlar alırsın, program olmaz." />
<figcaption aria-hidden="true"><strong>Şekil 4.</strong> Kaynak dosyadan çalışan programa. rustc,
bir şey üretmeden önce kodunu denetler. Denetim geçerse bir program elde edersin. Geçmezse mesajlar
alırsın, program olmaz.</figcaption>
</figure>

Yeni bir proje yap:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Çıktı**

``` text
    Creating binary (application) `hello` package
```

Cargo şu şekilde bir klasör oluşturdu:

``` text
hello/
├── Cargo.toml     projenin adı, sürümü ve kütüphaneleri
└── src/
    └── main.rs    senin kodun; şimdiden "Hello, world!" yazdırıyor
```

Şimdi çalıştır:

**Terminal**

``` bash
cargo run
```

**Çıktı**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo kodu derledi, programı `target` adlı bir klasöre koydu ve çalıştırdı. `Compiling`’den sonraki
yol senin kendi klasörün olacak. Üç komutu sürekli kullanacaksın:

| Komut                   | Ne yapar                                                                               | Ne zaman kullanılır                                       |
|-------------------------|----------------------------------------------------------------------------------------|-----------------------------------------------------------|
| `cargo run`             | Derler, sonra çalıştırır.                                                              | Programının çalıştığını görmek için.                      |
| `cargo check`           | Kodu denetler ama program derlemez.                                                    | Yazarken. Çok daha hızlıdır.                              |
| `cargo build --release` | Daha yavaş derlenen ama daha hızlı çalışan bir programı `target/release` içine derler. | Bir programı paylaşmak ya da süresini ölçmek istediğinde. |

> **İpucu.**
>
> Her birkaç satırdan sonra `cargo check` çalıştırmayı alışkanlık edin. Derleyici, değişiklik daha
> aklındayken sana hemen geri bildirim verir.

> **Başka bir dilden mi geliyorsun?.**
>
> - **Python ve JavaScript:** Rust *önceden* derlenir. Önce derlersin, sonra sonucu çalıştırırsın.
>   Oku-değerlendir döngüsü yoktur, ama `cargo check` benzer hızlı bir cevap verir.
> - **Java ve C#:** Sanal makine yoktur. Programın yerel makine kodudur.
> - **C ve C++:** `cargo`, `make`’in, `cmake`’in ve bir paket yöneticisinin yerini birden alır.
>   Rust’ta başlık dosyası (header) yoktur.

## İlk hatan

Rust’ın derleyicisi sıkıdır. Başta bu can sıkıcı gelir. Bir hafta sonra, omzunun üstünden bakan
dikkatli bir arkadaşın olması gibi gelir. Tanışalım.

> **Önce tahmin et.**
>
> İşte bir hatası olan bir program. Hatanın nerede olduğunu düşünüyorsun? Derleyicinin ne diyeceğini
> sanıyorsun?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

`cargo run` ya da `cargo check` çalıştır. Şunu alırsın:

**Derleyici ne diyor**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Bir hatayı yukarıdan aşağı oku. Her Rust hatası aynı dört parçadan oluşur:

1.  **Bir başlık.** `error: expected ';', found 'println'`. Neyin ters gittiğini söyler.
2.  **Bir yer.** `--> src/main.rs:2:20`, `src/main.rs` dosyası, 2. satır, 20. sütun demektir.
3.  **Altı işaretlenmiş kod.** `^` tam yeri gösterir. Burada, noktalı virgülün olması gereken yerde,
    `println!("one")` ifadesinin hemen arkasındadır.
4.  **Bir öneri.** `help: add ';' here`. Derleyici çoğu zaman düzeltmeyi söyler.

Noktalı virgülü ekleyerek düzelt. Bitti. Beceri, hatalardan kaçınmak değil. Beceri, ilk satırı
okumak, yeri bulmak ve işaretlerin ne dediğine bakmaktır. Bunu her bölümde alıştıracağız.

## Dene

> **Dene.**
>
> 1.  İlk `println!` satırının metnini değiştir ve yeniden çalıştır.
> 2.  Adını yazdıran üçüncü bir satır ekle.
> 3.  Metni kapatan `"` tırnağını bilerek sil ve `cargo check` çalıştır. Hatayı oku. Noktalı virgül
>     hatası kadar açık mı?
> 4.  Bir `println`’in ardındaki `!` işaretini sil. Derleyici ne öneriyor?

## Kendin yap

> **Kendin yap.**
>
> Üç satırlık bir kart yazdıran bir program yaz:
>
> ``` text
> Ad: <senin adın>
> Öğreniyorum: Rust
> Çünkü: <bir neden>
> ```
>
> `cargo new card` ile başla. Yalnızca `println!` yeter. Derlenmezse hatanın ilk satırını oku ve
> satır numarasına bak.

## Kendini sına

> **Kendini sına.**
>
> 1.  `rustc` ile `cargo` arasındaki fark nedir?
> 2.  Program üretmeden kodunu hızlıca denetleyen komut hangisi?
> 3.  `println!` içindeki `!` sana ne söyler?
> 4.  Bir derleyici hatası `--> src/main.rs:7:5` ile bitiyor. `7` ve `5` ne demek?
> 5.  Rust, küçük bile olsa hatası olan bir programı neden derlemeyi reddeder?
>
> [Cevaplar kitabın sonunda.](answers.md#answers-01-hello-cargo)

> **Özet.**
>
> - `rustup` Rust’ı kurar. `cargo new` bir proje yapar. `cargo run` onu çalıştırır.
> - Her program `fn main`’de başlar. `println!` bir satır yazdırır.
> - `cargo check`, derleyiciye ne düşündüğünü sormanın hızlı yoludur.
> - Bir derleyici hatasının bir başlığı, bir yeri, işaretli kodu ve çoğu zaman bir düzeltmesi
>   vardır. Yukarıdan aşağı oku.
