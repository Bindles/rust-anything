<!-- i18n: source=8bdb175a status=draft -->

# Ke mana setelah ini

<div class="lede">

Kamu sudah menguasai inti Rust. Halaman ini mendaftar apa yang sengaja tidak kami bahas, dalam
urutan yang paling sering dijumpai orang, dan di mana mempelajari tiap bagiannya.

</div>

## Yang tidak dibahas buku ini

| Topik                                  | Apa itu                                                                                     | Kapan kamu membutuhkannya                                               |
|----------------------------------------|---------------------------------------------------------------------------------------------|-------------------------------------------------------------------------|
| **Masa hidup (lifetime), lebih dalam** | Struct yang menyimpan referensi, dan lebih dari satu `'a`.                                  | Ketika sebuah struct perlu meminjam, bukan memiliki.                    |
| **Smart pointer**                      | `Box<T>`, `Rc<T>`, `RefCell<T>`: cara tambahan untuk memiliki nilai dan membagikannya.      | Untuk pohon, graf, dan state yang dipakai bersama.                      |
| **Objek trait (trait object)**         | `Box<dyn Trait>`: memilih tipenya saat program berjalan.                                    | Daftar berisi tipe-tipe berbeda yang berbagi sebuah trait.              |
| **Thread**                             | `std::thread`, channel, `Arc`, `Mutex`.                                                     | Mengerjakan beberapa hal sekaligus di satu mesin.                       |
| **Async**                              | `async` / `await` dan sebuah runtime seperti Tokio.                                         | Server jaringan dan banyak tugas yang menunggu.                         |
| **Makro yang kamu tulis sendiri**      | `macro_rules!` dan makro prosedural.                                                        | Menghilangkan kode berulang yang tidak bisa diatasi fungsi.             |
| **`unsafe`**                           | Kode di mana *kamu* yang menjamin hal yang tidak bisa diperiksa kompiler.                   | Berhubungan dengan pustaka C, dan pekerjaan tingkat rendah yang jarang. |
| **Pustaka error**                      | `thiserror`, `anyhow`.                                                                      | Program yang lebih besar dengan banyak jenis error.                     |
| **Crate yang berguna**                 | `serde` (membaca dan menulis data), `clap` (opsi baris perintah), `reqwest` (HTTP), `rand`. | Sebagian besar proyek sungguhan.                                        |

Tidak satu pun dari ini membutuhkan lebih dari yang sudah kamu ketahui untuk *memulai*. Ini adalah
topik lanjutan yang biasa, dan kamu bisa mengambilnya dalam urutan apa pun yang diminta proyekmu.

## Memindahkan aplikasi yang sudah ada ke Rust

Kalau kamu sudah punya aplikasi dalam TypeScript, JavaScript, Python, C, Go, Ruby, atau Java dan
ingin memindahkannya ke Rust, untuk itulah [Rust Anything](https://rustanything.ai) dibuat. Ia
merencanakan bagian mana yang dipindahkan lebih dulu, merekam apa yang dilakukan aplikasi aslinya,
dan memeriksa bahwa setiap bagian Rust memberi jawaban yang sama sebelum kamu beralih ke bagian itu.
Buku ini mengajarkan bahasanya. Rust Anything membantu kamu menerapkannya pada kode sungguhan.
Artikel yang kami sebut di *Baca ini dulu* menjelaskan gagasan yang sama dalam skala yang jauh lebih
besar: jalankan yang lama dan yang baru berdampingan, lalu buktikan bahwa keduanya cocok.

## Buku dan kursus

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, buku resmi, sering disebut
  “the book”. Kami membaca teks resminya saat menulis buku ini, dan ia membahas masa hidup, smart
  pointer, dan thread secara mendalam.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. Buku yang sama
  dengan kuis interaktif dan diagram kepemilikan tambahan. Penelitian di baliknya dijelaskan di
  [Lampiran E](a5-about.md). (Kami tidak bisa membuka situs ini saat menulis, jadi kami menautkannya
  tanpa pernah membacanya.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Contoh singkat yang bisa
  dijalankan untuk setiap fitur.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Program-program kecil yang rusak dan
  harus kamu perbaiki, latihan yang sangat bagus untuk membaca error kompiler.
- **[Dokumentasi pustaka standar](https://doc.rust-lang.org/std/)**. Belajar membacanya sejak awal.
  Setiap tipe dan metode ada di sana, lengkap dengan contoh.
- **[docs.rs](https://docs.rs)**. Dokumentasi untuk setiap crate di crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Segala hal tentang `Cargo.toml` dan
  perintah-perintahnya.
- **[The Rust Playground](https://play.rust-lang.org)**. Jalankan potongan kode di browser, tanpa
  perlu memasang apa pun.

## Ide proyek

Buat sesuatu yang kecil setiap minggu. Proyek adalah guru terbaik, dan setiap ide ini hanya memakai
apa yang sudah kamu ketahui:

1.  **Daftar tugas** yang menyimpan tugas ke sebuah file. (Struct, `Vec`, file, `Result`.)
2.  **Pengonversi satuan** dengan beberapa satuan. (Enum, `match`, fungsi.)
3.  **Permainan tebak angka** yang memilih sebuah bilangan. (Sebuah crate untuk bilangan acak, loop,
    masukan.)
4.  **Perangkum log** yang menghitung baris error menurut jenisnya. (`HashMap`, iterator, file.)
5.  **Bank mini** dengan rekening dan transfer. (Struct, `Result`, tes.)

## Cara terus belajar

- **Baca Rust buatan orang lain.** Pilih crate kecil di [docs.rs](https://docs.rs), klik *source*,
  lalu baca.
- **Selalu jalankan `cargo clippy`.** Saran-sarannya mengajarkan idiom Rust kepadamu.
- **Buka lagi [Bab 4](04-ownership.md) dan [5](05-borrowing.md) sebulan lagi.** Kamu akan kaget
  betapa jauh lebih jelas isinya.
- **Tulis tes lebih dulu** untuk bug yang kamu temukan.
- **Minta bantuan dengan contoh kecil.** Pangkas masalahmu sampai yang tersisa hanya error
  kompilernya ([Lampiran A](a1-reading-errors.md)), lalu kirim bersama pesan lengkapnya.

Kamu tidak perlu tahu segalanya untuk menulis Rust yang berguna. Kamu perlu bisa membaca error-nya,
dan sekarang kamu bisa.
