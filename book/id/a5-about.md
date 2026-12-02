<!-- i18n: source=3a447e01 status=draft -->

# Tentang buku ini

<div class="lede">

Bagaimana Rust untuk Semua dibuat, apa dasarnya, seberapa yakin kami, dan apa yang tidak bisa kami
periksa. Kami berpendapat buku yang mengajar juga harus menunjukkan cara kerjanya sendiri.

</div>

## Apa dasarnya

- **Dokumentasi resmi Rust.** *The Rust Programming Language* (salinan yang disertakan bersama Rust
  1.97) kami pakai untuk merencanakan urutan dan cakupan. Kami membaca daftar isinya dan judul-judul
  setiap bab dari 1 sampai 10, dan membaca dengan saksama bab-bab tentang kepemilikan dan
  peminjaman, karena di sanalah pemula paling kesulitan. Kami tidak membaca setiap halaman.
  Contoh-contoh dalam buku ini adalah buatan kami sendiri, dan setiap contoh sudah dijalankan.
- **Artikel Anthropic [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust)** (November 2026). Kami memakainya
  dengan dua cara. Hasil-hasil di *Baca ini dulu* berasal darinya, dan angka-angkanya (sekitar 70%
  lebih sedikit CPU per permintaan, lebih dari 80% lebih sedikit memori per permintaan, sekitar 20%
  lebih rendah pada median waktu sampai token pertama) sudah dicocokkan dengan halamannya dua kali.
  Kami juga belajar dari cara artikel itu ditulis: judul yang sederhana, satu gambar untuk setiap
  gagasan, gambar bernomor yang disebut di dalam teks, keterangan gambar yang menyatakan
  kesimpulannya, catatan jujur tentang apa yang tidak ditunjukkan sebuah gambar, serta nada yang
  tenang dengan angka yang nyata.
- **Penelitian tentang cara pemula belajar.** Dijelaskan di bawah.

Rust untuk Semua adalah buku dari [Rust Anything](https://rustanything.ai), perangkat yang
memindahkan sebuah aplikasi ke Rust sepotong demi sepotong dan memeriksa bahwa perilakunya tetap
sama. Buku ini tidak berafiliasi dengan Anthropic, Rust Foundation, proyek Rust, atau Brown
University.

## Metode mengajar, dan buktinya

Kami memilih sebuah metode sebelum menulis, berdasarkan penelitian di bawah. Di bagian yang buktinya
tipis, kami mengatakannya.

| Prinsip                                                                                  | Yang kami lakukan                                                                                                                                     | Sumber utama                                                                                                                               | Seberapa kuat                                                                                                                                                                                                                                                                                           |
|------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Menguji diri dan memberi jarak waktu mengalahkan membaca ulang.                          | *Uji dirimu* di setiap bab, dengan pertanyaan dari bab-bab sebelumnya yang dicampurkan. Jawabannya ada di bagian belakang, bukan di bawah pertanyaan. | Dunlosky, Rawson, Marsh, Nathan dan Willingham (2013), *Psychological Science in the Public Interest*                                      | Menguji diri dan jarak waktu dinilai “berguna tinggi” dalam tinjauan itu. Tinjauan itu sebagian besar meneliti fakta, bukan pemrograman. Mencampurkan pertanyaan lama adalah interleaving, yang dukungannya lebih lemah.                                                                                |
| Baca dan tebak kode sebelum menulisnya.                                                  | Kotak *Tebak dulu*, lalu *Coba sendiri*, lalu *Buat sendiri*.                                                                                         | Sentance, Waite dan Kallia (2019), pendekatan PRIMM, *Computer Science Education*                                                          | Kerangka yang beralasan kuat. Evaluasi di kelas positif, tetapi sejauh yang kami lihat bukan uji terkontrol.                                                                                                                                                                                            |
| Pemula belajar dari contoh yang dikerjakan, dan manfaatnya memudar seiring keahlian.     | Contoh lengkap di awal, latihan terbuka yang lebih panjang di belakang.                                                                               | Teori beban kognitif Sweller (kami tidak memeriksa ulang makalah mana yang harus dikutip); Kalyuga (2007), *Educational Psychology Review* | Mapan untuk pemula, dan manfaatnya berbalik ketika keahlian bertambah. Kami hanya membaca abstraknya.                                                                                                                                                                                                   |
| Memberi label pada langkah-langkah sebuah contoh membantu orang memecahkan masalah baru. | Penelusuran kode menyebutkan setiap bagian kode secara berurutan.                                                                                     | Margulieux, Catrambone dan Guzdial (2016), *Computer Science Education*                                                                    | Menjanjikan untuk pemula dalam pemrograman.                                                                                                                                                                                                                                                             |
| Ajarkan model mentalnya, bukan hanya sintaksnya.                                         | Gambar tumpukan dan heap, dan gambar kepemilikan yang sama dipakai ulang di setiap bab.                                                               | Sorva (2013), *ACM Transactions on Computing Education*, tentang “notional machine”                                                        | Tinjauan yang banyak dikutip yang menyampaikan argumennya. Itu bukan eksperimen. Kami membaca abstraknya.                                                                                                                                                                                               |
| Kepemilikan butuh sebuah model, dan sudut pandang izin membantu.                         | [Bab 5](05-borrowing.md) menjelaskan peminjaman sebagai izin yang diambil dan dikembalikan oleh sebuah peminjaman.                                    | Crichton, Gray dan Krishnamurthi (2023), OOPSLA                                                                                            | Satu studi oleh pembuat modelnya sendiri, yang melaporkan nilai tes kepemilikan yang lebih baik (efek berukuran sedang) bagi pembaca bab yang ditulis ulang. Sejauh yang kami pahami dari ringkasannya, studi itu membandingkan pembaca dua versi buku dan bukan uji acak.                              |
| Banyak pembaca buku resmi Rust berhenti di kepemilikan.                                  | [Bab 4](04-ownership.md) dan [5](05-borrowing.md) mendapat perhatian paling besar, gambar paling banyak, dan latihan paling banyak.                   | Crichton dan Krishnamurthi (2024), OOPSLA, studi terhadap lebih dari 60.000 pembaca                                                        | Satu studi besar. Zhu dkk. (2022), ICSE, meneliti apa yang dianggap sulit oleh programmer Rust, tetapi kami tidak bisa membaca temuannya, jadi kami tidak mengandalkannya untuk hal ini.                                                                                                                |
| Menyusun ulang kode adalah latihan yang efisien.                                         | *Urutkan barisnya*, tanpa baris tambahan.                                                                                                             | Hou, Ericson dan Wang (2023), ITiCSE; Harms, Chen dan Kelleher (2016), ICER                                                                | Soal Parsons memberi pembelajaran yang sama dengan lebih cepat, bukan pembelajaran yang lebih banyak, pada mahasiswa sarjana. Baris “pengecoh” (distractor) tambahan menurunkan efisiensi bagi pemula muda, meski penelitian yang lebih baru tidak sepakat. Kami tidak memakainya agar tetap sederhana. |
| Error kompiler bisa mengajar, tetapi buktinya beragam.                                   | Setiap error adalah error sungguhan, lalu dijelaskan dengan gagasan di baliknya, bukan hanya pesannya.                                                | Becker (2016); Pettit dan Homer (2017)                                                                                                     | Beragam: yang satu menemukan lebih sedikit error, yang lain tidak menemukan manfaat, keduanya pada pemula Java. Kami tidak menemukan studi tentang ini untuk Rust.                                                                                                                                      |

### Yang tidak bisa kami periksa

Sandbox yang dipakai untuk menulis buku ini bisa membaca hasil pencarian dan beberapa halaman web,
tetapi tidak bisa membaca teks lengkap sebagian besar makalah, dan tidak bisa membaca edisi Brown
dari buku Rust. Jadi:

- Kami membaca **abstrak dan ringkasan** untuk makalah-makalah di atas, bukan setiap makalah secara
  utuh. Angka-angka dari makalah itu berasal dari sumber kedua, dan buku ini tidak mengutip satu
  pun.
- Kami **belum membaca edisi Brown** dari buku itu. Yang kami katakan tentangnya berasal dari
  makalah penelitian yang menjelaskannya.
- **Tidak ada studi yang menguji kombinasi metode yang persis seperti ini.** Pola bab ini adalah
  rancangan kami sendiri dari bagian-bagian di atas. Kalau pola ini berhasil untukmu, atau tidak,
  kami ingin tahu.
- Pernyataan bahwa Rust lebih sulit dipelajari daripada beberapa bahasa lain berasal dari survei
  terhadap pembelajar. Itu adalah persepsi, dan bisa berbeda untukmu.

## Bagaimana kode diperiksa

Setiap program dalam buku ini dikompilasi dengan kompiler sungguhan dan, kalau berakhir normal,
dijalankan, lalu keluarannya dibandingkan dengan teksnya. Program yang sama yang membangun buku ini
melakukan hal itu, dan build gagal kalau ada yang berbeda. Dalam angka:

- Program yang harus berhasil dikompilasi dan memberi keluaran yang tercetak: diperiksa dengan
  menjalankannya.
- Program yang harus gagal: diperiksa bahwa ia gagal, dan setiap baris error yang ditampilkan di
  buku harus muncul dalam pesan kompiler yang sebenarnya. Kami memperpendek pesan yang panjang,
  tetapi tidak pernah mengubah satu baris pun.
- Program yang harus mengalami panic atau gagal dalam sebuah tes: diperiksa dengan cara yang sama.
- Beberapa contoh membutuhkan sesuatu di luar satu file: file kedua, sebuah crate dari internet,
  atau keluaran `cargo test`. Kami membangunnya sebagai proyek Cargo sungguhan dan menjalankannya.
  Keluarannya di buku adalah apa yang tercetak.

Versi yang dipakai: `rustc 1.97.0` dan `cargo 1.97.0`, edisi 2024, pada Linux 64-bit. Dua gambar
memakai angka hasil pengukuran dan menyatakannya di keterangan gambar: ukuran tipe (Gambar 5) dan
pertumbuhan sebuah `Vec` (Gambar 13). Angka pertumbuhan itu adalah detail implementasi pustaka
standar dan bisa berubah di versi lain.

## Bagaimana buku ini dibangun

Buku ini ditulis dalam Markdown, satu file untuk setiap bab. Sebuah skrip build kecil mengubahnya
menjadi empat bentuk: PDF, satu halaman web yang bisa dipakai secara offline, e-book (EPUB), dan
halaman Markdown biasa dengan gaya dokumentasi rust-anything. Gambar-gambarnya digambar oleh sebuah
skrip sebagai file SVG, dengan versi gelap untuk pembaca yang memakai mode gelap. Fontnya IBM Plex
Sans dan IBM Plex Mono (SIL Open Font License) dengan font serif untuk judul.

## Kesalahan dan koreksi

Kalau kamu menemukan kesalahan, kalimat yang membingungkanmu, atau contoh yang tidak lagi
dikompilasi dengan Rust yang lebih baru, itu adalah bug di buku ini. Skrip build membuatnya mudah
diperbaiki: ubah Markdown-nya, jalankan build, dan setiap contoh diperiksa lagi.

## Penulis

Ditulis oleh [erKam Yaman](https://github.com/erkamyaman), dibuat di Türkiye. Temukan penulis dan
proyeknya di sini:

| Di mana          | Tautan                                                                     |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
