<!-- i18n: source=698390e4 status=draft -->

# Önce bunu oku

<div class="lede">

Rust, programın daha çalışmadan önce bütün bir hata türünü yakalayan bir dildir. Bu kitap, gerçek
programlar yazmak için Rust’ın ihtiyacın olan kısmını öğretir: sade bir dille, her seferinde bir
fikir.

</div>

## Bu kitap kimin için

Bu kitap iki tür okuyucu için yazıldı.

- **Programlamaya yeni başlıyorsun.** Burada daha önce hiç kod yazdığın varsayılmaz. Her yeni sözcük
  ilk geçtiği yerde açıklanır ve kitabın sonunda bir sözlük var.
- **Başka bir dilde zaten program yazabiliyorsun.** Daha hızlı ilerleyeceksin. *Başka bir dilden mi
  geliyorsun?* başlıklı kutulara bak. Rust’ı Python, JavaScript, Java ve C ya da C++ ile
  karşılaştırırlar.

İleri düzey konulara girmeden duruyoruz. `unsafe` kodla, asenkron programlamayla, kendi yazdığın
makrolarla, iş parçacıklarıyla (thread) ya da yaşam sürelerinin (lifetime) tam kurallarıyla
karşılaşmayacaksın. Hepsi gerçek ve yararlıdır, ama temeller doğal gelmeye başlayınca daha kolaydır.
[Ek D](a4-next-steps.md) bunları sonraki adımlar olarak sıralar.

Bitirdiğinde çoğu başlangıç düzeyi Rust kodunu okuyabilecek, küçük komut satırı programları
yazabilecek ve derleyicinin verdiği hata mesajlarını anlayabileceksin. Bu son beceri en önemlisidir.
Rust’ta derleyici sıkı bir öğretmendir ve onunla çok konuşacaksın.

## Neden Rust öğrenelim?

Çoğu program, çalışmadan önce çok az şey denetleyen bir dille yazılır. Hataları daha sonra, bir
kullanıcı bulduğunda öğrenirsin. Rust denetimin çoğunu baştan yapar. Serbest bırakılmış belleği
okuyabilecek ya da başkası okurken bir değeri değiştirebilecek bir programı derlemeyi reddeder. Bu,
ilk haftaları zorlaştırır, sonraki yılları sakinleştirir.

Yakın tarihli bir örnek Anthropic’ten geliyor. Mühendislik ekibi, Claude’un arkasındaki hizmet olan
Messages API’yi Python’dan Rust’a taşıdı. Ekip, Rust sürümünün istek başına CPU kullanımını yaklaşık
%70, bellek kullanımını %80’den fazla azalttığını, medyan ilk token süresinin de yaklaşık %20
düştüğünü bildiriyor (Şekil 1). Makaleyi baştan sona okumaya değer: [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Şekil 1. Anthropic’in Python’dan Rust’a geçişinin bildirilen sonuçları. Satırlar farklı dönemlerde ve farklı yerlerde ölçüldü; bu yüzden onları tek bir puan olarak değil, üç ayrı sonuç olarak oku." />
<figcaption aria-hidden="true"><strong>Şekil 1.</strong> Anthropic’in Python’dan Rust’a geçişinin
bildirilen sonuçları. Satırlar farklı dönemlerde ve farklı yerlerde ölçüldü; bu yüzden onları tek
bir puan olarak değil, üç ayrı sonuç olarak oku.</figcaption>
</figure>

Bu hikâyeye dikkatle yaklaş. Çok büyük bir hizmeti, büyük bir ekibin yazıp denetlediğini anlatıyor
ve ekip zor kısmın Rust’ı yazmak olmadığını söylüyor. Zor olan, yeni kodun eskisiyle tıpatıp aynı
davrandığını kanıtlamaktı. Bu kitabın okuyucularının çoğu için hız, Rust öğrenmenin asıl nedeni
değildir. Asıl nedenler daha sade:

- **Daha az sürpriz.** Güvenli Rust’ta bazı hata türleri hiç ortaya çıkamaz.
- **İyi hata mesajları.** Derleyici neyin yanlış olduğunu ve çoğu zaman nasıl düzelteceğini söyler.
- **Her şey için tek araç.** `cargo` derler, çalıştırır, test eder ve kütüphaneleri yönetir.
- **Her yerde çalışır.** Komut satırı araçları, web sunucuları, oyunlar, telefonlar ve tarayıcı.

Rust’ın Python ya da JavaScript’ten daha zor öğrenildiğini söylemek de adildir. Rust öğrenenler
üzerine yapılan araştırmalar, resmî Rust kitabının 60.000’den fazla okuyucusunu inceleyen bir
çalışma da dahil, sahiplik ve ödünç almanın (II. Kısmın konusu) birçok insanın bıraktığı ya da
zorlandığı yer olduğunu gösteriyor. Bu yüzden kitap en çok özeni oraya harcıyor.

## Bu kitap nasıl öğretiyor

Bir öğretim yöntemini tahminle seçmedik. Araştırmaların yeni başlayanlar için neyin işe yaradığını
söylediğini okuduk ve onu kullandık. İşte kısa özeti. Kaynaklarıyla ve her noktadan ne kadar emin
olduğumuzla birlikte tam liste [Ek E](a5-about.md)’de.

1.  **Bakmadan önce tahmin et.** Bir programın ne yaptığını tahmin eder, sonra çalıştırırsın. Yanlış
    bir tahmin bile doğru cevabın akılda kalmasını sağlar. Eğitimciler buna *Predict, Run,
    Investigate, Modify, Make* (PRIMM) der: tahmin et, çalıştır, incele, değiştir, yap.
2.  **Çözümlü örnekleri incele, sonra azalt.** Yeni başlayanlar, her adımı etiketlenmiş bitmiş bir
    örnekten boş sayfadan öğrendiklerinden daha fazlasını öğrenir. İlerledikçe örnekler kısalır,
    alıştırmalar uzar.
3.  **Kendini sına ve eski fikirlere dön.** Bir şeyi aklından hatırlamak, onu yeniden okumaktan daha
    çok öğretir. Her soru kümesi yeni fikirleri eskilerle karıştırır.
4.  **Makineyi çiz.** Pek çok hata, bilgisayarın ne yaptığına dair yanlış bir resimden gelir.
    Belleği erkenden çiziyoruz ve aynı resimleri kullanmaya devam ediyoruz.
5.  **Hataları bilgi olarak gör.** Derleyiciden olduğu gibi kopyalanmış gerçek hata mesajları
    göreceksin; her parçası açıklanmış.

Her fikir aynı altı adımdan geçer (Şekil 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Şekil 2. Her bölümde kullanılan döngü. 1. ve 5. adımlar, cevabı görmeden önce hatırlamanı ya da tahmin etmeni ister. Bu bilerek böyle." />
<figcaption aria-hidden="true"><strong>Şekil 2.</strong> Her bölümde kullanılan döngü. 1. ve 5.
adımlar, cevabı görmeden önce hatırlamanı ya da tahmin etmeni ister. Bu bilerek böyle.</figcaption>
</figure>

## Bir bölüm nasıl okunur

Her bölüm, neler öğreneceğinin kısa bir listesiyle başlar. Sonra kutular ne yapacağını söyler.

| Kutu                                | Senden ne istiyor                                                 |
|-------------------------------------|-------------------------------------------------------------------|
| **Önce tahmin et**                  | Dur. Ne olacağını düşün, söyle ya da yaz. Sonra okumaya devam et. |
| **Dene**                            | Örneği değiştir ve yeniden çalıştır. Bozmak serbest.              |
| **Kendin yap**                      | Boş bir dosyadan küçük bir program yaz. İpuçları var.             |
| **Kendini sına**                    | Aklından cevapla. Cevaplar kitabın sonunda.                       |
| **Dikkat**                          | Pek çok öğrencinin yaptığı bir hata.                              |
| **Başka bir dilden mi geliyorsun?** | Zaten program yazabilen okuyucular için bir karşılaştırma.        |
| **Özet**                            | Hatırlanacakların kısa listesi, çoğu zaman da bir resim.          |

Bazı bölümlerde ayrıca *Satırları sıraya koy* var: satırları karıştırılmış kısa bir program. Sırayı
sen bulursun. Tuzak yok, fazladan satır da yok.

Kutuları atlama. Yalnızca okumak kolay gelir ve az öğretir. Kutular daha zor gelir ve öğrendiğin yer
orasıdır.

## Örnekleri çalıştırmak

Bu kitaptaki her kod örneği, basılmadan önce gerçek bir Rust derleyicisiyle (sürüm 1.97, 2024
edisyonu) derlendi ve çalıştırıldı. Bir örnek çıktı gösteriyorsa, o çıktıyı program üretmiştir. Bir
hata gösteriyorsa, o hatayı derleyici yazdırmıştır.

Örnekleri kopyalayabilirsin ama zorunda değilsin. Web sürümünde her kod bloğunda bir Kopyala düğmesi
var. Kitabın yanındaki `code/` klasörü her programı bir dosya olarak tutar; böylece istediğin
programı editöründe açabilirsin.

Terminal komutları tek başlarına gösterilir, önlerinde `$` yoktur; böylece doğrudan terminale
yapıştırabilirsin. Çıktıları aşağıda ayrı bir kutudadır.

**Terminal**

``` bash
rustc --version
```

**Çıktı**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Senin sürüm numaran farklı olacak ve sorun değil. 1.85’ten itibaren her sürüm bu kitapla çalışır.

## Yol

Dört kısımda on üç bölüm var (Şekil 3). [7](07-enums-and-match.md). bölümden sonra şimdiden işe
yarar programlar yazabilirsin. [8](08-collections.md). ile [13](13-project-wordfreq.md). bölümler bu
fikirleri gerçek araçlara dönüştürür ve [13](13-project-wordfreq.md). bölüm birini baştan sona
yapar.

<figure>
<img src="figures/book-map.svg"
alt="Şekil 3. Bu kitapta izlenecek yol. 4. ve 5. bölümler yavaş ilerlenecek olanlar." />
<figcaption aria-hidden="true"><strong>Şekil 3.</strong> Bu kitapta izlenecek yol. 4. ve 5. bölümler
yavaş ilerlenecek olanlar.</figcaption>
</figure>

> **İpucu.**
>
> Haftada bir uzun oturum yerine her gün kısa bir oturum planla. Hatırlama, denemeler arasında biraz
> zaman bıraktığında en iyi çalışır. Günde yirmi ila kırk dakika yeter.

Hazır olduğunda sayfayı çevir ve Rust’ı kur.
