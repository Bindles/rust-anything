<!-- i18n: source=3a447e01 status=draft -->

# Bu kitap hakkında

<div class="lede">

Herkes İçin Rust’ın nasıl yapıldığı, neye dayandığı, ne kadar emin olduğumuz ve neyi
denetleyemediğimiz. Öğreten bir kitabın kendi çalışmasını da göstermesi gerektiğini düşünüyoruz.

</div>

## Neye dayanıyor

- **Resmî Rust belgeleri.** *The Rust Programming Language* (Rust 1.97 ile gelen kopya), sırayı ve
  kapsamı planlamak için kullanıldı. İçindekiler tablosunu ve 1’den 10’a kadar her bölümünün
  başlıklarını gözden geçirdik. Yeni başlayanların en çok zorlandığı yer orası olduğu için sahiplik
  ve ödünç alma bölümlerini yakından okuduk. Her sayfayı okumadık. Bu kitaptaki örnekler bizim kendi
  örneklerimizdir ve hepsi çalıştırıldı.
- **Anthropic’in [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust) makalesi** (Kasım 2026). Onu iki
  biçimde kullandık. *Önce bunu oku* bölümündeki sonuçlar ondan gelir ve sayılar (istek başına
  yaklaşık %70 daha az CPU, istek başına bellekte %80’den fazla azalma, ilk token’a kadar geçen
  medyan sürede yaklaşık %20 düşüş) sayfayla iki kez karşılaştırılarak denetlendi. Ayrıca nasıl
  yazıldığından da öğrendik: sade başlıklar, her fikir için bir şekil, metinde anılan numaralı
  şekiller, çıkarımı söyleyen açıklama yazıları, bir şeklin neyi göstermediğine dair dürüst notlar
  ve gerçek sayılarla sakin bir ton.
- **Yeni başlayanların nasıl öğrendiğine dair araştırma.** Aşağıda anlatılıyor.

Herkes İçin Rust, uygulamayı Rust’a parça parça taşıyan ve hâlâ aynı davrandığını denetleyen araç
takımı [Rust Anything](https://rustanything.ai)’in bir kitabıdır. Anthropic’le, Rust Foundation’la,
Rust projesiyle ya da Brown University’yle bağlantısı yoktur.

## Öğretim yöntemi ve kanıtlar

Yazmadan önce, aşağıdaki araştırmalardan bir yöntem seçtik. Kanıtın zayıf olduğu yerde bunu
söylüyoruz.

| İlke                                                                                   | Ne yaptık                                                                                                                           | Ana kaynak                                                                                                                        | Ne kadar güçlü                                                                                                                                                                                                                                                                                     |
|----------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Pratik testi ve aralıklı tekrar, yeniden okumaktan üstündür.                           | Her bölümde *Kendini sına*, içine önceki bölümlerden sorular karıştırılmış olarak. Cevaplar sorunun altında değil, kitabın sonunda. | Dunlosky, Rawson, Marsh, Nathan ve Willingham (2013), *Psychological Science in the Public Interest*                              | Bu incelemede pratik testi ve aralıklı tekrar “yüksek fayda” (“high utility”) olarak derecelendirildi. İnceleme çoğunlukla bilgileri inceledi, programlamayı değil. Eski soruları araya karıştırmak iç içe geçirmedir (interleaving) ve desteği daha zayıftır.                                     |
| Kodu yazmadan önce oku ve tahmin et.                                                   | *Önce tahmin et* kutuları, sonra *Dene*, sonra *Kendin yap*.                                                                        | Sentance, Waite ve Kallia (2019), PRIMM yaklaşımı, *Computer Science Education*                                                   | İyi gerekçelendirilmiş bir çerçeve. Sınıf değerlendirmeleri olumluydu, ama gördüğümüz kadarıyla kontrollü deneyler değildi.                                                                                                                                                                        |
| Yeni başlayanlar çözümlü örneklerden öğrenir ve bu yarar beceri arttıkça azalır.       | Başta tam örnekler, sonra daha uzun, açık uçlu alıştırmalar.                                                                        | Sweller’in bilişsel yük kuramı (hangi makaleyi anacağımızı yeniden denetlemedik); Kalyuga (2007), *Educational Psychology Review* | Yeni başlayanlar için iyi yerleşmiş bir bulgu; beceri arttıkça yarar tersine döner. Yalnızca özetleri okuduk.                                                                                                                                                                                      |
| Bir örneğin adımlarını etiketlemek, insanların yeni problemleri çözmesine yardım eder. | Adım adım anlatımlar, kodun her parçasını sırayla adlandırır.                                                                       | Margulieux, Catrambone ve Guzdial (2016), *Computer Science Education*                                                            | Programlamaya yeni başlayanlar için umut verici.                                                                                                                                                                                                                                                   |
| Yalnızca sözdizimini değil, zihinsel modeli öğret.                                     | Yığın ve öbek resimleri, ve her bölümde yeniden kullanılan aynı sahiplik resimleri.                                                 | Sorva (2013), *ACM Transactions on Computing Education*, “notional machines” üzerine                                              | Konuyu savunan, çok atıf alan bir derleme. Bir deney değil. Özeti okuduk.                                                                                                                                                                                                                          |
| Sahiplik bir modele ihtiyaç duyar ve bir izin bakış açısı yardım eder.                 | [5](05-borrowing.md). bölüm ödünç almayı, bir ödünç almanın alıp geri verdiği izinler olarak açıklar.                               | Crichton, Gray ve Krishnamurthi (2023), OOPSLA                                                                                    | Modelin kendi yazarlarının yaptığı tek bir çalışma: yeniden yazılmış bölümü okuyanlar için bir sahiplik testinde daha iyi puanlar bildiriyor (orta büyüklükte bir etki). Özetlerden anladığımız kadarıyla kitabın iki sürümünün okuyucularını karşılaştırdı ve rastgele atamalı bir deney değildi. |
| Resmî Rust kitabının birçok okuyucusu sahiplikte bırakır.                              | [4](04-ownership.md). ve [5](05-borrowing.md). bölümler en çok özeni, en çok resmi ve en çok alıştırmayı alır.                      | Crichton ve Krishnamurthi (2024), OOPSLA, 60.000’den fazla okuyucuyu inceleyen bir çalışma                                        | Tek bir büyük çalışma. Zhu et al. (2022), ICSE, Rust programcılarının neyi zor bulduğunu inceledi, ama bulgularını okuyamadık; bu yüzden bu konuda ona dayanmıyoruz.                                                                                                                               |
| Kodu yeniden sıralamak verimli bir alıştırmadır.                                       | *Satırları sıraya koy*, fazladan satır olmadan.                                                                                     | Hou, Ericson ve Wang (2023), ITiCSE; Harms, Chen ve Kelleher (2016), ICER                                                         | Parsons problemleri lisans öğrencilerinde daha fazla öğrenme değil, aynı öğrenmeyi daha hızlı sağladı. Fazladan “çeldirici” (distractor) satırlar genç yeni başlayanlarda verimliliği düşürdü, ancak sonraki çalışmalar buna karşı çıkıyor. İşleri basit tutmak için onları dışarıda bıraktık.     |
| Derleyici hataları öğretebilir, ama kanıt karışık.                                     | Her hata gerçektir, sonra yalnızca mesajla değil, arkasındaki fikirle açıklanır.                                                    | Becker (2016); Pettit ve Homer (2017)                                                                                             | Karışık: biri daha az hata buldu, öbürü fayda bulmadı; ikisi de Java’ya yeni başlayanlarla yapıldı. Rust için böyle bir çalışma bulamadık.                                                                                                                                                         |

### Denetleyemediklerimiz

Bu kitabı yazmak için kullanılan korumalı ortam (sandbox) arama sonuçlarını ve bazı web sayfalarını
okuyabiliyordu, ama makalelerin çoğunun tam metnini ve Rust kitabının Brown sürümünü okuyamıyordu.
Bu yüzden:

- Yukarıdaki makaleler için **özetleri ve derlemeleri** okuduk, her makalenin tamamını değil.
  Onlardan gelen rakamlar ikinci elden olduğu için bu kitap hiçbirini aktarmaz.
- Kitabın **Brown sürümünü okumadık.** Onun hakkında söylediklerimiz, onu anlatan araştırma
  makalelerinden gelir.
- **Hiçbir çalışma bu yöntemlerin tam olarak bu birleşimini denemedi.** Bölüm düzeni, yukarıdaki
  parçalardan yaptığımız kendi tasarımımızdır. Sana işe yarıyorsa ya da yaramıyorsa bilmek isteriz.
- Rust’ın bazı dillerden daha zor öğrenildiği iddiası, öğrenenlerle yapılan anketlerden gelir. Bu
  bir algıdır ve senin için farklı olabilir.

## Kod nasıl denetlendi

Bu kitaptaki her program gerçek bir derleyiciyle derlendi ve normal biçimde biten her program
çalıştırıldı, çıktı metinle karşılaştırıldı. Kitabı üreten aynı program bunu yapar ve bir şey
farklıysa derlemeyi başarısız kılar. Sayılarla:

- Derlenmesi ve yazılı çıktıyı vermesi gereken programlar: çalıştırılarak denetlendi.
- Başarısız olması gereken programlar: başarısız olduğu denetlendi ve kitapta gösterilen hatanın her
  satırı gerçek derleyicinin mesajında bulunmak zorunda. Uzun mesajları kısalttık ama hiçbir satırı
  değiştirmedik.
- Panik yapması ya da bir testi başarısız kılması gereken programlar: aynı şekilde denetlendi.
- Birkaç örnek tek bir dosyanın dışında bir şey gerektirir: ikinci bir dosya, internetten bir crate
  ya da `cargo test` çıktısı. Bunları gerçek Cargo projeleri olarak kurup çalıştırdık. Kitaptaki
  çıktıları, onların yazdırdığıdır.

Kullanılan sürümler: 64 bit Linux’ta `rustc 1.97.0` ve `cargo 1.97.0`, 2024 edisyonu. İki şekil
ölçülmüş sayılar kullanır ve bunu açıklama yazılarında söyler: türlerin boyutları (Şekil 5) ve bir
`Vec`’in büyümesi (Şekil 13). Büyüme sayıları standart kütüphanenin bir uygulama ayrıntısıdır ve
başka sürümlerde değişebilir.

## Nasıl yapıldı

Kitap Markdown ile yazıldı, her bölüm bir dosya. Küçük bir derleme betiği onu dört biçime çevirir:
bir PDF, çevrimdışı çalışan tek bir web sayfası, bir e-kitap (EPUB) ve rust-anything belgelerinin
tarzında düz Markdown sayfaları. Şekilleri bir betik SVG dosyası olarak çizer; koyu mod kullanan
okuyucular için koyu bir sürümleri de vardır. Yazı tipleri IBM Plex Sans ve IBM Plex Mono (SIL Open
Font License), başlıklar için de bir serif.

## Hatalar ve düzeltmeler

Bir hata, kafanı karıştıran bir cümle ya da yeni bir Rust sürümüyle artık derlenmeyen bir örnek
bulursan, bu kitapta bir hatadır. Derleme betiği düzeltmeyi kolaylaştırır: Markdown’u değiştir,
derlemeyi çalıştır ve her örnek yeniden denetlenir.

## Yazar

[erKam Yaman](https://github.com/erkamyaman) tarafından yazıldı, Türkiye’de yapıldı. Yazarı ve
projeyi burada bulabilirsin:

| Nerede           | Bağlantı                                                                   |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
