<!-- i18n: source=698390e4 status=draft -->

# Baca ini dulu

<div class="lede">

Rust adalah bahasa yang menangkap berbagai jenis bug sebelum programmu sempat berjalan. Buku ini
mengajarkan bagian Rust yang kamu perlukan untuk menulis program sungguhan, dengan bahasa yang
sederhana, satu gagasan demi satu gagasan.

</div>

## Buku ini untuk siapa

Buku ini ditulis untuk dua jenis pembaca.

- **Kamu baru belajar memprogram.** Tidak ada bagian di sini yang mengandaikan kamu pernah menulis
  kode. Setiap kata baru dijelaskan saat pertama kali muncul, dan di bagian akhir ada glosarium.
- **Kamu sudah bisa memprogram dalam bahasa lain.** Kamu akan maju lebih cepat. Cari kotak bernama
  *Datang dari bahasa lain?* Kotak itu membandingkan Rust dengan Python, JavaScript, Java, serta C
  atau C++.

Kita berhenti sebelum materi lanjutan. Kamu tidak akan bertemu kode `unsafe`, pemrograman async,
makro yang kamu tulis sendiri, thread, atau aturan lengkap masa hidup (lifetime). Semuanya nyata dan
berguna, tetapi lebih mudah dipelajari setelah dasarnya terasa wajar. [Lampiran D](a4-next-steps.md)
mendaftarkannya sebagai langkah berikutnya.

Setelah selesai, kamu akan bisa membaca sebagian besar kode Rust tingkat pemula, menulis program
baris perintah yang kecil, dan memahami pesan error dari kompiler. Kemampuan yang terakhir itu
paling penting. Di Rust, kompiler adalah guru yang ketat, dan kamu akan banyak “mengobrol”
dengannya.

## Mengapa belajar Rust?

Kebanyakan program ditulis dalam bahasa yang memeriksa sangat sedikit sebelum program berjalan.
Kesalahan baru ketahuan belakangan, ketika pengguna yang menemukannya. Rust memeriksa lebih banyak
di depan. Rust menolak membangun program yang bisa membaca memori yang sudah dibebaskan, atau
mengubah sebuah nilai sementara orang lain sedang membacanya. Itu membuat minggu-minggu pertama
lebih sulit, tetapi tahun-tahun sesudahnya lebih tenang.

Contoh terbaru datang dari Anthropic. Tim teknisnya memindahkan Messages API, layanan di balik
Claude, dari Python ke Rust. Tim itu melaporkan bahwa versi Rust memakai CPU sekitar 70% lebih
sedikit per permintaan dan memori lebih dari 80% lebih sedikit per permintaan, dan bahwa waktu
median hingga token pertama turun sekitar 20% (Gambar 1). Artikelnya layak dibaca sampai habis:
[Migrating the Claude API to Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Gambar 1. Hasil yang dilaporkan dari pemindahan Anthropic dari Python ke Rust. Setiap baris diukur pada periode dan tempat yang berbeda, jadi baca sebagai tiga hasil yang terpisah, bukan satu skor." />
<figcaption aria-hidden="true"><strong>Gambar 1.</strong> Hasil yang dilaporkan dari pemindahan
Anthropic dari Python ke Rust. Setiap baris diukur pada periode dan tempat yang berbeda, jadi baca
sebagai tiga hasil yang terpisah, bukan satu skor.</figcaption>
</figure>

Hati-hati dengan cerita ini. Ceritanya tentang layanan yang sangat besar, ditulis dan diperiksa oleh
tim yang besar, dan tim itu sendiri mengatakan bahwa bagian tersulitnya bukan menulis Rust. Bagian
tersulitnya adalah membuktikan bahwa kode baru berperilaku persis seperti kode lama. Bagi kebanyakan
pembaca buku ini, kecepatan bukan alasan utama untuk belajar Rust. Alasan utamanya lebih sederhana:

- **Lebih sedikit kejutan.** Berbagai jenis bug tidak mungkin terjadi di Rust yang aman (safe Rust).
- **Pesan error yang baik.** Kompiler memberi tahu apa yang salah dan sering juga cara
  memperbaikinya.
- **Satu alat untuk semuanya.** `cargo` membangun, menjalankan, menguji, dan mengelola pustaka.
- **Bisa berjalan di mana saja.** Alat baris perintah, server web, gim, ponsel, dan browser.

Wajar juga kalau kita katakan bahwa Rust lebih sulit dipelajari daripada Python atau JavaScript.
Penelitian tentang orang yang belajar Rust, termasuk satu studi atas lebih dari 60.000 pembaca buku
resmi Rust, menemukan bahwa kepemilikan (ownership) dan peminjaman (borrowing), pokok bahasan Bagian
II, adalah tempat banyak orang berhenti atau kesulitan. Karena itu buku ini mencurahkan perhatian
paling besar di sana.

## Cara buku ini mengajar

Kami tidak menebak-nebak metode mengajar. Kami membaca apa yang dikatakan penelitian tentang hal
yang berhasil untuk pemula, lalu memakainya. Ini versi singkatnya. Daftar lengkap, dengan sumber dan
seberapa yakin kami pada setiap poin, ada di [Lampiran E](a5-about.md).

1.  **Menebak sebelum melihat.** Kamu memprediksi apa yang dilakukan sebuah program, lalu
    menjalankannya. Tebakan yang salah pun membuat jawaban yang benar lebih melekat. Para pendidik
    menyebut ini *Predict, Run, Investigate, Modify, Make* (PRIMM).
2.  **Pelajari contoh yang sudah jadi, lalu kurangi bantuannya.** Pemula belajar lebih banyak dari
    contoh lengkap yang setiap langkahnya diberi label daripada dari halaman kosong. Seiring kamu
    makin mahir, contohnya makin pendek dan latihannya makin panjang.
3.  **Uji dirimu, dan kembali ke gagasan lama.** Mengingat sesuatu dari memori mengajarkan lebih
    banyak daripada membacanya lagi. Setiap kumpulan pertanyaan mencampur gagasan baru dengan yang
    lama.
4.  **Gambar mesinnya.** Banyak kesalahan berasal dari gambaran yang keliru tentang apa yang
    dilakukan komputer. Kita menggambar memori sejak awal, dan kita terus memakai gambar yang sama.
5.  **Anggap error sebagai informasi.** Kamu akan melihat error kompiler yang asli, disalin dari
    kompilernya, dengan setiap bagian dijelaskan.

Setiap gagasan melewati enam langkah yang sama (Gambar 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Gambar 2. Putaran yang dipakai di setiap bagian. Langkah 1 dan 5 meminta kamu mengingat atau menebak sebelum melihat jawabannya. Itu disengaja." />
<figcaption aria-hidden="true"><strong>Gambar 2.</strong> Putaran yang dipakai di setiap bagian.
Langkah 1 dan 5 meminta kamu mengingat atau menebak sebelum melihat jawabannya. Itu
disengaja.</figcaption>
</figure>

## Cara membaca sebuah bab

Setiap bab dimulai dengan daftar singkat tentang apa yang akan kamu pelajari. Sesudah itu,
kotak-kotak memberi tahu apa yang harus kamu lakukan.

| Kotak                        | Yang diminta darimu                                                           |
|------------------------------|-------------------------------------------------------------------------------|
| **Tebak dulu**               | Berhenti. Ucapkan atau tulis apa yang menurutmu terjadi. Baru lanjut membaca. |
| **Coba sendiri**             | Ubah contohnya dan jalankan lagi. Merusaknya boleh.                           |
| **Buat sendiri**             | Tulis program kecil dari file kosong. Petunjuk disertakan.                    |
| **Uji dirimu**               | Jawab dari ingatan. Jawabannya ada di bagian akhir buku.                      |
| **Awas**                     | Kesalahan yang banyak dilakukan pembelajar.                                   |
| **Datang dari bahasa lain?** | Perbandingan untuk pembaca yang sudah bisa memprogram.                        |
| **Ringkasan**                | Daftar singkat untuk diingat, dan sering kali satu gambar.                    |

Beberapa bab juga punya *Urutkan barisnya*: program pendek yang barisnya diacak. Kamu mencari
sendiri urutan yang benar. Tidak ada jebakan dan tidak ada baris tambahan.

Jangan lewati kotak-kotak itu. Membaca saja terasa mudah dan sedikit mengajarkan. Kotak-kotak itu
terasa lebih sulit, dan di situlah kamu belajar.

## Menjalankan contoh

Setiap contoh kode di buku ini dikompilasi dan dijalankan dengan kompiler Rust yang asli (versi
1.97, edisi 2024) sebelum dicetak. Kalau sebuah contoh menampilkan keluaran, itulah keluaran yang
dihasilkan program. Kalau menampilkan error, itulah error yang dicetak kompiler.

Kamu bisa menyalin contoh mana pun dengan mouse, tetapi itu tidak wajib. Di edisi web, setiap blok
kode punya tombol Salin. Folder `code/` di samping buku ini berisi setiap program sebagai file, jadi
kamu bisa membukanya di editormu.

Perintah terminal ditampilkan sendiri, tanpa `$` di depannya, supaya bisa langsung kamu tempel ke
terminal. Keluarannya ada di kotak terpisah di bawahnya.

**Terminal**

``` bash
rustc --version
```

**Keluaran**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Nomor versimu akan berbeda, dan itu tidak masalah. Rilis mana pun dari 1.85 ke atas cocok dengan
buku ini.

## Jalurnya

Ada tiga belas bab dalam empat bagian (Gambar 3). Kamu sudah bisa menulis program yang berguna
setelah [Bab 7](07-enums-and-match.md). [Bab 8](08-collections.md) sampai
[13](13-project-wordfreq.md) mengubah gagasan-gagasan itu menjadi alat sungguhan, dan [Bab
13](13-project-wordfreq.md) membangun satu alat dari awal sampai akhir.

<figure>
<img src="figures/book-map.svg"
alt="Gambar 3. Jalur melalui buku ini. Bab 4 dan 5 adalah bab yang perlu dipelajari pelan-pelan." />
<figcaption aria-hidden="true"><strong>Gambar 3.</strong> Jalur melalui buku ini. Bab 4 dan 5 adalah
bab yang perlu dipelajari pelan-pelan.</figcaption>
</figure>

> **Tips.**
>
> Rencanakan sesi singkat setiap hari, bukan satu sesi panjang setiap minggu. Mengingat kembali
> paling efektif kalau ada jeda di antara percobaan. Dua puluh sampai empat puluh menit sehari sudah
> cukup.

Kalau sudah siap, balik halaman dan pasang Rust.
