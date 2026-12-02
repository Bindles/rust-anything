<!-- i18n: source=b9eac050 status=draft -->

# Panduan lapangan untuk error kompiler

<div class="lede">

Kamu akan melihat error kompiler setiap hari, dan error adalah guru tercepat yang dimiliki Rust.
Halaman ini menunjukkan cara membaca sebuah error, lalu mendaftar error yang paling sering ditemui
pemula, dengan bahasa sederhana, lengkap dengan perbaikan yang biasa dipakai.

</div>

## Lima langkah untuk error apa pun

1.  **Baca judulnya.** Itu baris pertama, yang diawali `error[E....]`. Kode dalam tanda kurung,
    seperti `E0382`, adalah nama error itu. Kamu bisa mencarinya, atau menjalankan
    `rustc --explain E0382` untuk penjelasan panjang beserta contoh.
2.  **Cari tempatnya.** Baris yang diawali `-->` memberi file, baris, dan kolom.
3.  **Baca label di bawah kode.** Rust menggambar tanda (`^^^` dan `---`) dengan catatan singkat.
    Semuanya bersama-sama bercerita: di mana sesuatu bermula, di mana ia berubah, di mana ia
    dipakai.
4.  **Cari `help:` dan `note:`.** Sering kali perbaikannya sudah ditulis untukmu. Baca dulu sebelum
    kamu menyalinnya. Itu hanya saran, dan kadang bukan rancangan yang tepat.
5.  **Perbaiki error pertama, lalu jalankan lagi.** Error berikutnya sering disebabkan oleh yang
    pertama. Memperbaikinya bisa menghilangkan lima error lain.

Jalankan `cargo check` setiap selesai mengubah sedikit. Itu cara tercepat untuk bertanya kepada
kompiler apa pendapatnya.

## Error yang paling sering kamu temui

| Kode    | Judul, dengan bahasa sederhana                                                           | Perbaikan yang biasa                                                                                                              | Bab                                                                    |
|---------|------------------------------------------------------------------------------------------|-----------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Kamu memakai sebuah nilai setelah nilai itu dipindahkan.                                 | Pinjam nilainya (`&x`) alih-alih memindahkannya, atau pakai `.clone()` kalau kamu benar-benar butuh salinan kedua.                | [4](04-ownership.md)                                                   |
| `E0502` | Kamu mencoba mengubah sesuatu saat sedang dibaca.                                        | Selesaikan dulu penggunaan pembacanya, atau ubah urutan barisnya.                                                                 | [5](05-borrowing.md)                                                   |
| `E0499` | Dua `&mut` ke hal yang sama pada saat yang sama.                                         | Pakai satu per satu. Akhiri yang pertama sebelum memulai yang kedua.                                                              | [5](05-borrowing.md)                                                   |
| `E0596` | Kamu mencoba mengubah sesuatu lewat referensi `&`, atau lewat variabel yang bukan `mut`. | Tulis `let mut x`, atau ambil `&mut` di signature dan berikan `&mut x`.                                                           | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Kamu mengisi ulang variabel yang bukan `mut`.                                            | Tulis `let mut x`.                                                                                                                | [2](02-values-and-variables.md)                                        |
| `E0308` | Tipe tidak cocok: kompiler mengharapkan satu tipe dan menemukan tipe lain.               | Konversikan (`as`, `.to_string()`, `.parse()`), atau perbaiki tipenya. Periksa titik koma yang tidak sengaja ada di akhir fungsi. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Sebuah referensi hidup lebih lama daripada yang ditunjuknya.                             | Buat pemiliknya hidup lebih lama, atau kembalikan nilai yang dimiliki.                                                            | [5](05-borrowing.md)                                                   |
| `E0004` | Sebuah `match` tidak mencakup semua kasus.                                               | Tambahkan cabang yang kurang, atau `_ =>`.                                                                                        | [7](07-enums-and-match.md)                                             |
| `E0277` | Sebuah tipe tidak punya kemampuan yang dibutuhkan kode (trait tidak ada).                | Tambahkan batasannya, `derive` trait-nya, atau pakai tipe lain. Untuk `?`: kembalikan sebuah `Result`.                            | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Penentu masa hidup (lifetime) tidak ada.                                                 | Tambahkan `'a` yang disarankan kompiler.                                                                                          | [10](10-traits-and-generics.md)                                        |
| `E0603` | Kamu memakai sesuatu yang privat.                                                        | Tambahkan `pub` padanya.                                                                                                          | [12](12-modules-crates-tests.md)                                       |

Empat error lagi sering muncul, dan penyebabnya sederhana. Berikut keempatnya, dengan kode yang
menyebabkan masing-masing.

### E0425: cannot find value

Nama yang salah eja. Kompiler bahkan menebak apa yang kamu maksud.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Kata kompiler**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

Kamu memanggil metode yang tidak ada pada tipe itu. Periksa ejaannya, dan lihat di dokumentasi apa
saja yang ditawarkan tipe itu. Bilangan bulat punya `abs` dan `pow`, misalnya, tetapi tidak punya
`length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Kata kompiler**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

Kamu memakai nama yang belum diimpor. Tambahkan baris `use` yang disarankan kompiler.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Kata kompiler**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

Rust tidak bisa menyimpulkan sebuah tipe dari kodenya. Beri tahu Rust tipenya, dengan anotasi tipe
atau turbofish (“ikan turbo”).

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Kata kompiler**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Di program ini daftar itu tidak pernah diberi satu item pun, jadi Rust tidak punya cara untuk
mengetahui tipenya. Tulis `let items: Vec<i32> = Vec::new();`, atau tambahkan sebuah item.

## Beberapa kebiasaan yang menghemat waktu

- **Jangan melawan kompiler dengan menebak-nebak.** Tanyakan gagasan mana yang sedang dibicarakan
  error itu. Hampir semuanya adalah salah satu dari: *dipakai setelah dipindahkan* ([Bab
  4](04-ownership.md)), *dipinjam dua kali* atau *dipinjam saat sedang diubah* ([Bab
  5](05-borrowing.md)).
- **Gambar sendiri.** Tulis variabelnya sebagai kotak dan gambar sebuah panah untuk setiap
  referensi. Gambar dari [Bab 4](04-ownership.md) menjelaskan sebagian besar error.
- **Perkecil contohnya.** Hapus kode sampai error itu menjadi satu-satunya yang tersisa. Bentuk
  masalahnya jadi jelas, dan itu cara terbaik untuk meminta bantuan.
- **Percayai, tetapi periksa, baris `help:`.** Menambahkan `.clone()` atau `mut` di tempat yang
  ditunjuk kompiler sering benar, dan kadang menyembunyikan masalah rancangan.
- **Baca lagi error-nya besok.** Error yang tidak masuk akal pada hari Senin sering terbaca seperti
  bahasa biasa pada hari Jumat.
