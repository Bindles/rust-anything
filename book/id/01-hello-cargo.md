<!-- i18n: source=d3597609 status=draft -->

# Halo, Cargo

<div class="lede">

Di bab ini kamu memasang Rust, menjalankan program pertamamu, dan berkenalan dengan alat yang akan
kamu pakai setiap hari. Kamu juga akan merusak programnya dengan sengaja, supaya pesan error pertama
yang kamu lihat adalah pesan yang ramah.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara memasang Rust dan memeriksa bahwa Rust berfungsi.
> - Apa yang dilakukan `fn main` dan `println!`.
> - Bagaimana `cargo new`, `cargo run`, dan `cargo check` saling melengkapi.
> - Cara membaca baris-baris pertama sebuah error kompiler.

## Pasang Rust

Rust dipasang dengan alat kecil bernama `rustup`. Alat itu memasang kompiler (`rustc`) dan alat
build (`cargo`), lalu menjaganya tetap mutakhir.

Di macOS, Linux, atau Windows dengan WSL, jalankan ini di terminal:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Di Windows tanpa WSL, unduh dan jalankan `rustup-init.exe` dari
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). Mungkin kamu diminta
memasang alat build C++ dari Visual Studio lebih dulu. Ikuti petunjuknya.

Tutup terminal dan buka yang baru. Lalu periksa kedua alatnya:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Keluaran**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Kalau kamu melihat dua baris versi, kamu sudah siap. Kalau kamu melihat “command not found”
(“perintah tidak ditemukan”), terminal yang baru belum mengenali pemasangannya. Tutup, lalu buka
lagi yang lain.

Kamu juga butuh editor teks. [Visual Studio Code](https://code.visualstudio.com/) dengan ekstensi
*rust-analyzer* adalah pilihan gratis yang bagus. Editor itu menggarisbawahi error saat kamu
mengetik. Editor apa pun cocok untuk buku ini.

## Program pertamamu

> **Tebak dulu.**
>
> Baca program ini. Jangan dijalankan dulu. Menurutmu apa yang akan dicetaknya? Berapa baris
> keluarannya?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Simpan di file bernama `main.rs`. Lalu kompilasi dan jalankan:

**Terminal**

``` bash
rustc main.rs
./main
```

Di Windows, jalankan `main.exe`, bukan `./main`.

**Keluaran**

``` text
Hello, Rust!
This is my first program.
```

Dua baris, satu untuk setiap `println!`. Kalau tebakanmu begitu, kamu sudah membaca Rust dengan
benar. Ini fungsi tiap bagiannya.

**`fn main() { ... }`** mendefinisikan sebuah *fungsi* bernama `main`. Fungsi adalah blok kode yang
diberi nama. Setiap program Rust mulai berjalan dari `main`. Kurung kurawal `{ }` menandai awal dan
akhir isi fungsi.

**`println!("...")`** mencetak teks, lalu pindah ke baris baru. Tanda `!` itu penting. Tanda itu
berarti `println!` adalah sebuah *makro*, bukan fungsi biasa. Untuk sekarang, anggap makro sebagai
fungsi yang boleh melakukan hal-hal khusus. Yang satu ini menerima teks yang punya lubang `{}` di
dalamnya, dan kamu akan memakainya sebentar lagi.

**`;`** mengakhiri sebuah pernyataan. Hampir setiap baris di dalam fungsi diakhiri titik koma.

**Indentasi** adalah empat spasi. Rust tidak mewajibkannya, tetapi semua orang memakainya, dan alat
`rustfmt` akan mengerjakannya untukmu.

## Cargo mengurus sisanya

Menjalankan `rustc` secara manual cukup untuk satu file. Program sungguhan punya banyak file dan
memakai pustaka buatan orang lain. Untuk itu kamu memakai `cargo`. Ia adalah alat build, pengelola
paket, dan alat untuk menjalankan tes milik Rust, semuanya dalam satu program (Gambar 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Gambar 4. Dari file sumber sampai program berjalan. rustc memeriksa kodemu sebelum menghasilkan apa pun. Kalau pemeriksaannya lolos, kamu mendapat program. Kalau gagal, kamu mendapat pesan, dan tidak ada program." />
<figcaption aria-hidden="true"><strong>Gambar 4.</strong> Dari file sumber sampai program berjalan.
rustc memeriksa kodemu sebelum menghasilkan apa pun. Kalau pemeriksaannya lolos, kamu mendapat
program. Kalau gagal, kamu mendapat pesan, dan tidak ada program.</figcaption>
</figure>

Buat proyek baru:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Keluaran**

``` text
    Creating binary (application) `hello` package
```

Cargo membuat sebuah folder dengan bentuk seperti ini:

``` text
hello/
├── Cargo.toml     nama proyek, versi, dan pustakanya
└── src/
    └── main.rs    kodemu; sudah mencetak "Hello, world!"
```

Sekarang jalankan:

**Terminal**

``` bash
cargo run
```

**Keluaran**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo mengompilasi kodenya, menaruh programnya di folder bernama `target`, lalu menjalankannya. Path
setelah `Compiling` akan berupa foldermu sendiri. Tiga perintah ini akan kamu pakai terus:

| Perintah                | Fungsinya                                                                                    | Kapan dipakai                                                  |
|-------------------------|----------------------------------------------------------------------------------------------|----------------------------------------------------------------|
| `cargo run`             | Membangun, lalu menjalankan.                                                                 | Untuk melihat programmu bekerja.                               |
| `cargo check`           | Memeriksa kode tanpa membangun program.                                                      | Saat kamu menulis. Jauh lebih cepat.                           |
| `cargo build --release` | Membangun program yang lebih lama dibangun tetapi lebih cepat berjalan, di `target/release`. | Saat kamu ingin membagikan atau mengukur waktu sebuah program. |

> **Tips.**
>
> Biasakan menjalankan `cargo check` setiap beberapa baris. Kompiler memberi umpan balik dalam
> sekejap, selagi perubahannya masih segar di ingatanmu.

> **Datang dari bahasa lain?.**
>
> - **Python dan JavaScript:** Rust dikompilasi *sebelum berjalan* (ahead of time). Kamu membangun
>   dulu, baru menjalankan hasilnya. Tidak ada loop baca-evaluasi, tetapi `cargo check` memberimu
>   jawaban cepat yang mirip.
> - **Java dan C#:** Tidak ada mesin virtual. Programmu adalah kode mesin asli.
> - **C dan C++:** `cargo` menggantikan `make`, `cmake`, dan pengelola paket sekaligus. Rust tidak
>   punya file header.

## Error pertamamu

Kompiler Rust itu ketat. Awalnya terasa menjengkelkan. Setelah seminggu, rasanya seperti punya teman
teliti yang membaca dari balik bahumu. Mari kita berkenalan dengannya.

> **Tebak dulu.**
>
> Ini program dengan satu kesalahan. Menurutmu di mana kesalahannya? Apa yang akan dikatakan
> kompiler?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Jalankan `cargo run`, atau `cargo check`. Kamu mendapat ini:

**Kata kompiler**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Baca error dari atas ke bawah. Setiap error Rust punya empat bagian yang sama:

1.  **Judul.** `error: expected ';', found 'println'`. Ini menyatakan apa yang salah.
2.  **Tempat.** `--> src/main.rs:2:20` artinya file `src/main.rs`, baris 2, kolom 20.
3.  **Kode, dengan tanda di bawahnya.** Tanda `^` menunjuk titik yang tepat. Di sini letaknya tepat
    setelah `println!("one")`, tempat titik koma seharusnya ada.
4.  **Saran.** `help: add ';' here`. Kompiler sering memberi tahu cara memperbaikinya.

Perbaiki dengan menambahkan titik koma. Selesai. Keahliannya bukan menghindari error. Keahliannya
adalah membaca baris pertama, menemukan tempatnya, dan melihat apa yang dikatakan tanda-tandanya.
Kita akan melatihnya di setiap bab.

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Ubah teks `println!` yang pertama, lalu jalankan lagi.
> 2.  Tambahkan baris ketiga yang mencetak namamu.
> 3.  Hapus satu tanda kutip penutup `"` dengan sengaja, lalu jalankan `cargo check`. Baca
>     error-nya. Apakah sejelas error titik koma tadi?
> 4.  Hapus `!` setelah salah satu `println`. Apa yang disarankan kompiler?

## Buat sendiri

> **Buat sendiri.**
>
> Tulis program yang mencetak kartu tiga baris:
>
> ``` text
> Name: <your name>
> Learning: Rust
> Because: <one reason>
> ```
>
> Mulai dengan `cargo new card`. Kamu hanya butuh `println!`. Kalau tidak bisa dikompilasi, baca
> baris pertama error-nya dan lihat nomor barisnya.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa bedanya `rustc` dan `cargo`?
> 2.  Perintah mana yang memeriksa kodemu dengan cepat tanpa membuat program?
> 3.  Apa yang diberitahukan oleh tanda `!` dalam `println!`?
> 4.  Sebuah error kompiler berakhir dengan `--> src/main.rs:7:5`. Apa arti `7` dan `5`?
> 5.  Mengapa Rust menolak membangun program yang punya error, bahkan error kecil?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-01-hello-cargo)

> **Ringkasan.**
>
> - `rustup` memasang Rust. `cargo new` membuat proyek. `cargo run` menjalankannya.
> - Setiap program mulai dari `fn main`. `println!` mencetak satu baris.
> - `cargo check` adalah cara cepat untuk bertanya kepada kompiler apa pendapatnya.
> - Sebuah error kompiler punya judul, tempat, kode yang ditandai, dan sering kali perbaikan. Baca
>   dari atas ke bawah.
