<!-- i18n: source=611137c1 status=draft -->

# Modul, crate, dan tes

<div class="lede">

Program dengan satu file dan lima puluh fungsi sulit dibaca. Bab ini menunjukkan cara membagi kode
menjadi modul dan file, cara memakai pustaka buatan orang lain, dan cara menulis tes supaya kamu
bisa mengubah kode tanpa takut.

</div>

> **Yang akan kamu pelajari.**
>
> - Bagaimana `mod`, `pub`, dan `use` menata kode.
> - Cara membagi sebuah program menjadi beberapa file.
> - Cara menambahkan pustaka (sebuah *crate*) dengan `cargo add`.
> - Cara menulis dan menjalankan tes dengan `cargo test`.

## Istilah yang akan kamu dengar

- **Paket** (*package*) adalah hasil `cargo new`: sebuah folder dengan `Cargo.toml`.
- **Crate** adalah satu unit kompilasi: bisa berupa program (sebuah *crate biner*, yang dimulai dari
  `src/main.rs`) atau pustaka (sebuah *crate pustaka*, yang dimulai dari `src/lib.rs`). Sebuah paket
  berisi satu crate atau lebih.
- **Modul** (*module*) adalah sekelompok kode bernama di dalam sebuah crate.

## Modul

Sebuah modul mengelompokkan item yang berkaitan dan menentukan mana di antaranya yang terlihat dari
luar. Kamu menulisnya dengan `mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Keluaran**

``` text
planted beans
carrot
```

Modul membentuk sebuah pohon (Gambar 16). Kamu menyusurinya dengan `::`, seperti folder dalam sebuah
path.

<figure>
<img src="figures/module-tree.svg"
alt="Gambar 16. Sebuah crate adalah pohon modul. Crate itu sendiri adalah akarnya. Path seperti crate::kitchen::cook menyebut sebuah fungsi dengan menuruni pohon itu." />
<figcaption aria-hidden="true"><strong>Gambar 16.</strong> Sebuah crate adalah pohon modul. Crate
itu sendiri adalah akarnya. Path seperti crate::kitchen::cook menyebut sebuah fungsi dengan menuruni
pohon itu.</figcaption>
</figure>

### Item bersifat privat secara bawaan

> **Tebak dulu.**
>
> `plant` ditulis tanpa `pub`. `main` berada di luar modul `garden` dan memanggilnya. Apakah kode
> ini bisa dikompilasi?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Kata kompiler**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Item di dalam sebuah modul bersifat privat: kode di luarnya tidak bisa menjangkaunya. Tambahkan
`pub` untuk membukanya. Ini pilihan bawaan yang baik. Sebuah modul bisa menyembunyikan fungsi-fungsi
pembantunya dan hanya menampilkan sedikit fungsi yang rapi kepada bagian program yang lain.

### Nama yang lebih pendek dengan use

Menulis path yang panjang melelahkan. `use` membawa sebuah nama ke dalam lingkup:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Keluaran**

``` text
27
16
```

Kamu sudah memakai `use` untuk `std::collections::HashMap`. Di dalam sebuah modul, `super::` berarti
“modul di atas modul ini”, dan `crate::` berarti “akar dari crate ini”.

## Membagi menjadi beberapa file

Kalau sebuah modul sudah membesar, beri ia file sendiri. Taruh kodenya di `src/garden.rs`, lalu di
`src/main.rs` tulis `mod garden;` dengan titik koma, bukan kurung kurawal. Rust memuat file itu
untukmu.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      berisi baris  mod garden;
    └── garden.rs    berisi kode modul garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

Kodenya persis sama seperti ketika berada di dalam `mod garden { ... }`, hanya dipindahkan. Kurung
kurawal itu berubah menjadi file, dan `garden::plant` tetap bekerja.

## Memakai pustaka

Pustaka Rust disebut crate, dan dibagikan di [crates.io](https://crates.io). Kamu menambahkannya
dengan `cargo add`. Sebagai contoh, ambil `itertools`, sebuah pustaka berisi metode iterator
tambahan.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo mengubah `Cargo.toml` untukmu:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Nomor versinya mungkin sudah lebih baru ketika kamu membaca ini, dan itu tidak apa-apa. Sekarang
pakai di `src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Keluaran**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo mengunduh crate itu beserta crate yang dibutuhkannya, mengompilasi keduanya, lalu menjalankan
programmu. Build pertama memakan waktu lebih lama, dan build berikutnya memakai ulang hasil kerja
itu. Cargo juga menulis sebuah file bernama `Cargo.lock`, yang mencatat versi persis yang dipakai
supaya build kamu besok tetap sama.

> **Awas.**
>
> Sebuah crate adalah kode milik orang lain, yang berjalan dengan hak akses yang sama seperti
> kodemu. Pilih crate yang banyak dipakai dan masih dirawat, baca dokumentasinya di
> [docs.rs](https://docs.rs), dan jaga agar daftar dependensimu tetap pendek.

## Tes

Tes adalah fungsi yang memeriksa bahwa kode lain bekerja dengan benar. Rust sudah punya fitur tes
bawaan, tanpa pustaka tambahan. Kamu menandai sebuah fungsi dengan `#[test]`, lalu memakai
`assert_eq!(left, right)` untuk membandingkan. Sebuah tes lulus kalau selesai dengan normal dan
gagal kalau mengalami panic.

Biasanya tes ditaruh dalam sebuah modul di bagian bawah file yang sama, ditandai `#[cfg(test)]`
supaya hanya dibangun ketika kamu menguji:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` membawa semua isi modul di atasnya ke dalam tes. Jalankan dengan:

**Terminal**

``` bash
cargo test
```

**Keluaran**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` mencetak beberapa baris lagi tentang kompilasi dan lokasi tes. Yang tampil di sini
adalah baris yang penting.) Sekarang rusakkan salah satunya dengan sengaja. Ubah nilai yang
diharapkan pada tes kedua menjadi `-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Kata kompiler**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Pesan kegagalan yang baik memberi tahu nama tes, baris yang mana, dan kedua nilainya. Perhatikan
bahwa satu tes yang gagal tidak menghentikan tes yang lain. Perbaiki angkanya, jalankan lagi, dan
barisnya kembali hijau.

> **Tips.**
>
> Tulis sebuah tes ketika kamu menemukan bug: pertama tulis tes yang gagal karena bug itu, lalu
> perbaiki kodenya sampai tes itu lulus. Dengan begitu bug tersebut tidak akan diam-diam muncul
> kembali. Contoh terbesar di buku ini ada di [Bab 13](13-project-wordfreq.md), tempat tes memberi
> kita keyakinan untuk mengubah kode.

Kamu juga bisa menguji bahwa sesuatu memang gagal, dengan `#[should_panic]`, dan tes boleh
mengembalikan `Result` sehingga kamu bisa memakai `?` di dalamnya. Untuk sekarang, `assert_eq!` dan
`assert!` sudah mencukupi sebagian besar kebutuhan.

> **Datang dari bahasa lain?.**
>
> - **JavaScript:** `cargo test` seperti Jest atau Vitest, tetapi sudah bawaan. **Python:** seperti
>   `pytest`, dengan tes yang ada di samping kodenya.
> - **Java:** `mod tests` seperti sebuah class JUnit di dalam file yang sama. **Go:** gagasannya
>   sama dengan `go test`.
> - **npm, pip, Maven:** `Cargo.toml` adalah `package.json`, dan `Cargo.lock` adalah
>   `package-lock.json`.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini punya sebuah modul dengan fungsi publik, yang dipanggil `main` lewat `use`. Urutkan
> barisnya.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Hapus `pub` dari `garden::vegetables` dan baca error-nya.
> 2.  Tambahkan sebuah `#[test]` untuk `cube` (di dalam contoh modul), lalu jalankan `cargo test`.
> 3.  Jalankan `cargo add fastrand` di proyek baru dan lihat apa yang berubah di `Cargo.toml`.
> 4.  Tulis sebuah tes yang kamu perkirakan akan gagal, lalu baca seluruh pesan kegagalannya.

## Buat sendiri

> **Buat sendiri.**
>
> Buat sebuah proyek dengan modul `temperature` yang punya dua fungsi publik, `c_to_f` dan `f_to_c`,
> dari [Bab 2](02-values-and-variables.md). Pindahkan modul itu ke file-nya sendiri. Tambahkan modul
> tes yang memeriksa bahwa `c_to_f(100.0) == 212.0` dan bahwa konversi bolak-balik menghasilkan
> nilai yang sama (untuk nilai yang bisa dinyatakan persis dalam floating-point, seperti `0.0`).

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa beda antara paket, crate, dan modul?
> 2.  Apakah item di dalam sebuah modul publik atau privat secara bawaan? Bagaimana cara
>     mengubahnya?
> 3.  Apa yang dilakukan `use`?
> 4.  Perintah mana yang menambahkan pustaka ke proyekmu?
> 5.  Apa yang dilakukan `#[cfg(test)]`?
> 6.  *Dari [Bab 10](10-traits-and-generics.md):* Apa itu batasan trait (trait bound)?
> 7.  *Dari [Bab 11](11-closures-and-iterators.md):* Apa yang dilakukan `.collect()`?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-12-modules-crates-tests)

> **Ringkasan.**
>
> - Sebuah paket berisi crate. Sebuah crate adalah pohon modul. Path memakai `::`.
> - Item bersifat privat sampai kamu menulis `pub`. `use` memperpendek path.
> - `mod name;` memuat sebuah modul dari `name.rs`.
> - `cargo add` menambahkan pustaka. `Cargo.lock` mengunci versi persisnya.
> - `#[test]` dan `assert_eq!` menulis sebuah tes. `cargo test` menjalankan semuanya.
