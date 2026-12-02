<!-- i18n: source=8bdb175a status=draft -->

# Sonraki adımlar

<div class="lede">

Rust’ın çekirdeğini biliyorsun. Bu sayfa, bilerek dışarıda bıraktıklarımızı çoğu kişinin
karşılaştığı sırayla ve her birini nerede öğreneceğinle birlikte listeler.

</div>

## Bu kitabın dışarıda bıraktıkları

| Konu                          | Nedir                                                                                       | Ne zaman lazım olur                                                   |
|-------------------------------|---------------------------------------------------------------------------------------------|-----------------------------------------------------------------------|
| **Yaşam süreleri, ayrıntılı** | Referans tutan struct’lar ve birden fazla `'a`.                                             | Bir struct’ın sahip olmak yerine ödünç alması gerektiğinde.           |
| **Akıllı işaretçiler**        | `Box<T>`, `Rc<T>`, `RefCell<T>`: değerlere sahip olmanın ve onları paylaşmanın ek yolları.  | Ağaçlar, graflar ve paylaşılan durum için.                            |
| **Trait nesneleri**           | `Box<dyn Trait>`: türü çalışma zamanında seç.                                               | Bir trait’i paylaşan farklı türlerden oluşan bir liste için.          |
| **İş parçacıkları**           | `std::thread`, kanallar, `Arc`, `Mutex`.                                                    | Tek bir makinede aynı anda birkaç şey yapmak için.                    |
| **Asenkron programlama**      | `async` / `await` ve Tokio gibi bir çalışma zamanı (runtime).                               | Ağ sunucuları ve bekleyen çok sayıda görev için.                      |
| **Kendi yazdığın makrolar**   | `macro_rules!` ve prosedürel makrolar.                                                      | Fonksiyonların kaldıramadığı tekrar eden kodu ortadan kaldırmak için. |
| **`unsafe`**                  | Derleyicinin denetleyemediği şeyi *senin* garanti ettiğin kod.                              | C kütüphaneleriyle konuşmak ve nadir düşük seviyeli işler için.       |
| **Hata kütüphaneleri**        | `thiserror`, `anyhow`.                                                                      | Birçok türde hatası olan daha büyük programlar için.                  |
| **Yararlı crate’ler**         | `serde` (veri okuma ve yazma), `clap` (komut satırı seçenekleri), `reqwest` (HTTP), `rand`. | Çoğu gerçek proje için.                                               |

Bunların hiçbiri *başlamak* için şu an bildiğinden fazlasını gerektirmez. Bunlar olağan sonraki
konulardır ve projelerinin gerektirdiği sırayla alabilirsin.

## Var olan bir uygulamayı Rust’a taşımak

TypeScript, JavaScript, Python, C, Go, Ruby ya da Java ile yazılmış bir uygulaman varsa ve onu
Rust’a taşımak istiyorsan, [Rust Anything](https://rustanything.ai) tam bunun için var. Önce hangi
parçaların taşınacağını planlar, özgün uygulamanın ne yaptığını kaydeder ve bir Rust parçasına
geçmeden önce onun aynı cevapları verdiğini denetler. Bu kitap dili öğretir. Rust Anything, onu
gerçek bir kod tabanına uygulamana yardım eder. *Önce bunu oku* bölümünde andığımız makale aynı
fikri çok daha büyük ölçekte anlatır: eskiyle yeniyi yan yana tut ve eşleştiklerini kanıtla.

## Kitaplar ve kurslar

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, resmî kitap, çoğu zaman “the
  book” diye anılır. Bunu yazarken resmî metni okuduk; yaşam sürelerini, akıllı işaretçileri ve iş
  parçacıklarını ayrıntılı anlatır.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. Aynı kitap,
  etkileşimli sınavlar ve sahipliğin ek şemalarıyla. Arkasındaki araştırma [Ek E](a5-about.md)’de
  anlatılıyor. (Bunu yazarken bu siteyi açamadık; bu yüzden okumadan bağlantısını veriyoruz.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Her özellik için kısa,
  çalıştırılabilir örnekler.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Senin düzelttiğin küçük bozuk programlar;
  derleyici hatalarını okumak için mükemmel bir alıştırma.
- **[Standart kütüphane belgeleri](https://doc.rust-lang.org/std/)**. Onları okumayı erkenden öğren.
  Her tür ve metot, örneklerle birlikte orada.
- **[docs.rs](https://docs.rs)**. crates.io’daki her crate’in belgeleri.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. `Cargo.toml` ve komutlar hakkında her şey.
- **[The Rust Playground](https://play.rust-lang.org)**. Bir kod parçasını tarayıcıda çalıştır,
  kurulacak hiçbir şey yok.

## Proje fikirleri

Her hafta küçük bir şey yap. En iyi öğretmen bir projedir ve bunların her biri yalnızca bildiklerini
kullanır:

1.  **Görevleri bir dosyaya kaydeden bir yapılacaklar listesi.** (Struct’lar, `Vec`, dosyalar,
    `Result`.)
2.  **Birkaç birimli bir birim dönüştürücü.** (Enum’lar, `match`, fonksiyonlar.)
3.  **Bir sayı tutan bir tahmin oyunu.** (Rastgele sayılar için bir crate, döngüler, girdi.)
4.  **Hata satırlarını türe göre sayan bir günlük (log) özetleyici.** (`HashMap`, yineleyiciler,
    dosyalar.)
5.  **Hesapları ve havaleleri olan minik bir banka.** (Struct’lar, `Result`, testler.)

## Öğrenmeye devam etmenin yolları

- **Başkalarının yazdığı Rust’ı oku.** [docs.rs](https://docs.rs)’te küçük bir crate seç, *source*
  bağlantısına tıkla ve oku.
- **Hep `cargo clippy` çalıştır.** Önerileri sana Rust’ın doğal yazım biçimlerini öğretir.
- **Bir ay sonra [4](04-ownership.md). ve [5](05-borrowing.md). bölümlere yeniden dön.** Ne kadar
  netleştiklerine şaşıracaksın.
- **Bulduğun hatalar için önce test yaz.**
- **Küçük bir örnekle yardım iste.** Sorununu geriye yalnızca derleyici hatası kalana dek küçült
  ([Ek A](a1-reading-errors.md)), sonra hatanın tamamıyla birlikte paylaş.

Yararlı Rust yazmak için her şeyi bilmen gerekmez. Hatayı okuyabilmen gerekir ve artık
okuyabiliyorsun.
