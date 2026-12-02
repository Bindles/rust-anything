<!-- i18n: source=768e7a61 status=draft -->

# Contekan

<div class="lede">

Seluruh isi buku, dalam beberapa halaman. Pakai untuk mencari sesuatu. Ini tidak menggantikan
bab-babnya.

</div>

## Variabel dan tipe

| Yang kamu mau                                | Yang kamu tulis                                          |
|----------------------------------------------|----------------------------------------------------------|
| Variabel tetap                               | `let x = 5;`                                             |
| Variabel yang bisa diubah                    | `let mut x = 5;`                                         |
| Sebuah konstanta                             | `const MAX: u32 = 100;`                                  |
| Variabel baru dengan nama sama (pembayangan) | `let x = x + 1;`                                         |
| Tipe yang ditulis eksplisit                  | `let x: i64 = 5;`                                        |
| Mengonversi antarbilangan                    | `x as f64`                                               |
| Bilangan bulat                               | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Bilangan floating-point                      | `f32 f64`                                                |
| Lainnya                                      | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Sebuah tuple, dan bagian-bagiannya           | `let t = (1, "a");` `t.0` `t.1`                          |
| Array berisi tiga nilai, lima nol            | `[1, 2, 3]`, `[0; 5]`                                    |

## Fungsi dan alur kendali

| Yang kamu mau                              | Yang kamu tulis                                        |
|--------------------------------------------|--------------------------------------------------------|
| Sebuah fungsi                              | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Keluar lebih awal                          | `return x;`                                            |
| If / else                                  | `if a > b { ... } else if a == b { ... } else { ... }` |
| If sebagai nilai                           | `let v = if ok { 1 } else { 2 };`                      |
| Mengulang tanpa henti, dengan sebuah nilai | `let r = loop { break 5; };`                           |
| While                                      | `while n > 0 { n -= 1; }`                              |
| For pada sebuah rentang                    | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For pada sebuah daftar                     | `for x in &list { }`, `for x in &mut list { }`         |
| Mundur                                     | `for i in (0..5).rev() { }`                            |
| Sebuah komentar                            | `// text`                                              |

## Kepemilikan dan peminjaman

| Aturan                        | Dengan kata-kata                                                                                       |
|-------------------------------|--------------------------------------------------------------------------------------------------------|
| Pemilik                       | Setiap nilai punya tepat satu pemilik.                                                                 |
| Pemindahan                    | Menugaskan atau memberikan nilai yang dimiliki akan memindahkannya. Nama yang lama tidak berlaku lagi. |
| Dibuang                       | Ketika pemiliknya keluar dari lingkup, nilai itu dibuang.                                              |
| Salinan                       | Bilangan, `bool`, `char`, dan tuple dari tipe-tipe itu disalin, bukan dipindahkan.                     |
| Klon                          | `x.clone()` membuat salinan sungguhan atas permintaan.                                                 |
| Peminjaman bersama            | `&x`. Boleh banyak. Hanya untuk dibaca.                                                                |
| Peminjaman mutabel            | `&mut x`. Hanya satu, dan tidak boleh ada `&` di sampingnya.                                           |
| Sebuah peminjaman berlangsung | Dari tempat ia dibuat sampai penggunaan terakhirnya.                                                   |
| Tidak menggantung             | Sebuah referensi tidak boleh hidup lebih lama daripada nilai yang ditunjuknya.                         |

| Parameter        | Artinya                                                     |
|------------------|-------------------------------------------------------------|
| `s: String`      | Mengambil kepemilikan.                                      |
| `s: &str`        | Melihat teksnya. Pilih ini untuk teks yang hanya kamu baca. |
| `s: &mut String` | Meminjam untuk mengubah.                                    |
| `xs: &[i32]`     | Melihat sebuah daftar atau array.                           |

## Struct, enum, dan match

| Yang kamu mau             | Yang kamu tulis                                                       |
|---------------------------|-----------------------------------------------------------------------|
| Sebuah struct             | `struct P { x: i32, y: i32 }`                                         |
| Membuatnya                | `let p = P { x: 1, y: 2 };`                                           |
| Sebuah metode             | `impl P { fn len(&self) -> i32 { self.x } }`                          |
| Sebuah fungsi terasosiasi | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, dipanggil `P::new()` |
| Mencetak untuk debugging  | `#[derive(Debug)]`, lalu `{:?}` atau `{:#?}`                          |
| Sebuah enum               | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`          |
| Match                     | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`    |
| Pola match                | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                   |
| Hanya satu kasus          | `if let Some(x) = opt { }`                                            |

## Option dan Result

| Yang kamu punya                              | Yang kamu tulis                                              |
|----------------------------------------------|--------------------------------------------------------------|
| Nilai yang mungkin tidak ada                 | `Option<T>`: `Some(x)` atau `None`                           |
| Nilai bawaan kalau tidak ada                 | `opt.unwrap_or(0)`                                           |
| Hasil yang bisa gagal                        | `Result<T, E>`: `Ok(x)` atau `Err(e)`                        |
| Meneruskan error ke atas                     | `let x = thing()?;` (fungsinya harus mengembalikan `Result`) |
| Mengurai teks                                | `"42".parse::<i32>()`                                        |
| Option menjadi Result                        | `opt.ok_or("missing")`                                       |
| Sebuah crash (hanya untuk tes dan percobaan) | `.unwrap()`, `.expect("why")`                                |
| `main` yang bisa gagal                       | `fn main() -> Result<(), Box<dyn std::error::Error>>`        |

## Koleksi

| Yang kamu mau              | Yang kamu tulis                                                              |
|----------------------------|------------------------------------------------------------------------------|
| Sebuah daftar              | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Mengakses item dengan aman | `v.get(i)` mengembalikan `Option<&T>`                                        |
| Panjang, item terakhir     | `v.len()`, `v.pop()`                                                         |
| Teks                       | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Menyusun teks              | `format!("{a}-{b}")`                                                         |
| Karakter dari sebuah teks  | `s.chars()` (jangan pernah `s[0]`)                                           |
| Sebuah map                 | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Mencari                    | `m.get(&k)` mengembalikan `Option<&V>`                                       |
| Menghitung dengan map      | `*m.entry(k).or_insert(0) += 1;`                                             |
| Mengurutkan                | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iterator dan closure

| Yang kamu mau                                         | Yang kamu tulis                                                 |
|-------------------------------------------------------|-----------------------------------------------------------------|
| Sebuah closure                                        | `\|x\| x * 2`                                                     |
| Menelusuri dengan pinjaman / pinjaman mutabel / nilai | `.iter()` / `.iter_mut()` / `.into_iter()`                      |
| Mengubah bentuk                                       | `.map(\|x\| x * 2)`                                               |
| Menyisakan sebagian                                   | `.filter(\|x\| **x > 3)` (pada `.iter()`, referensi ke referensi) |
| Mengumpulkan                                          | `.collect::<Vec<_>>()`                                          |
| Menjumlahkan, menghitung                              | `.sum::<i32>()`, `.count()`                                     |
| Kecocokan pertama                                     | `.find(\|x\| ...)` mengembalikan `Option`                         |
| Salah satu / semua                                    | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                |
| Posisi dan item                                       | `.enumerate()`                                                  |
| Dua daftar sekaligus                                  | `a.iter().zip(b.iter())`                                        |

## Trait dan generik

| Yang kamu mau                              | Yang kamu tulis                                            |
|--------------------------------------------|------------------------------------------------------------|
| Sebuah fungsi generik                      | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Sebuah trait                               | `trait Speak { fn speak(&self) -> String; }`               |
| Mengimplementasikannya                     | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Menerima tipe apa pun yang punya trait itu | `fn f(x: &impl Speak)` atau `fn f<T: Speak>(x: &T)`        |
| Trait umum lewat derive                    | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| Tampilan untuk pengguna                    | `impl std::fmt::Display for T { ... }`                     |
| Label masa hidup                           | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## Mencetak

| Format                              | Hasilnya                                            |
|-------------------------------------|-----------------------------------------------------|
| `{}`                                | Teks biasa (butuh `Display`)                        |
| `{:?}` / `{:#?}`                    | Bentuk debug / dibentangkan ke beberapa baris       |
| `{x}`                               | Variabel `x`, ditulis langsung di dalam teks        |
| `{:.2}`                             | Dua angka desimal                                   |
| `{:>6}` `{:<6}` `{:^6}`             | Rata kanan, rata kiri, rata tengah dalam enam kolom |
| `{:04}`                             | Diisi nol sampai empat digit                        |
| `println!` / `print!` / `eprintln!` | Dengan baris baru / tanpa / ke error standar        |

## Modul dan Cargo

| Yang kamu mau                           | Yang kamu tulis atau jalankan                  |
|-----------------------------------------|------------------------------------------------|
| Sebuah modul                            | `mod garden { pub fn plant() {} }`             |
| Sebuah modul di file sendiri            | `mod garden;` dan kodenya di `src/garden.rs`   |
| Nama yang lebih pendek                  | `use garden::plant;`                           |
| Proyek baru                             | `cargo new name`                               |
| Memeriksa cepat / menjalankan / menguji | `cargo check` / `cargo run` / `cargo test`     |
| Memberi argumen ke programmu            | `cargo run -- arg1 arg2`                       |
| Build rilis                             | `cargo build --release`                        |
| Menambah pustaka                        | `cargo add name`                               |
| Memformat / linter                      | `cargo fmt` / `cargo clippy`                   |
| Menjelaskan sebuah error                | `rustc --explain E0382`                        |
| Sebuah tes                              | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
