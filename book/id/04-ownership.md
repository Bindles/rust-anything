<!-- i18n: source=5b41a157 status=draft -->

# Kepemilikan (ownership)

<div class="lede">

Inilah gagasan yang membuat Rust berbeda dari semua bahasa yang mungkin sudah kamu kenal. Butuh
sedikit waktu untuk melihatnya dengan jelas. Baca bab ini pelan-pelan, jalankan setiap contoh, dan
bersiap membacanya dua kali. Itu wajar, dan bukan tanda bahwa kamu belajar dengan buruk.

</div>

> **Yang akan kamu pelajari.**
>
> - Di mana nilai disimpan di memori: tumpukan (stack) dan heap.
> - Tiga aturan kepemilikan (ownership).
> - Apa itu *pemindahan* (*move*), dan mengapa kompiler melarang kamu memakai nilai yang sudah
>   dipindahkan.
> - Perbedaan antara memindahkan, menyalin, dan mengklon.
> - Apa yang terjadi ketika kamu memberikan sebuah nilai ke sebuah fungsi.

## Masalah yang diselesaikan kepemilikan

Setiap program membutuhkan memori untuk datanya. Sebagian memori itu diminta saat program berjalan,
misalnya ketika kamu membaca sebuah file atau membuat daftar dari masukan pengguna. Seseorang harus
mengembalikan memori itu ketika sudah tidak dibutuhkan lagi. Ada tiga cara yang umum untuk
melakukannya.

- **Garbage collector** (Java, Go, JavaScript, dan dalam bentuk yang mirip, Python). Sebagian dari
  runtime bahasa mencari data yang tidak terpakai lalu membebaskannya. Ini mudah untuk kamu, tetapi
  memakan waktu dan memori selama program berjalan.
- **Secara manual** (C, C++). Kamu sendiri yang membebaskan memori. Ini cepat, dan mudah salah:
  membebaskan terlalu cepat berarti memakai data yang sudah mati, membebaskan dua kali merusak
  memori, dan lupa membebaskan menyebabkan kebocoran.
- **Kepemilikan** (Rust). Sekumpulan kecil aturan, yang diperiksa oleh kompiler, menentukan kapan
  setiap bagian memori dibebaskan. Tidak ada collector dan tidak ada `free` manual. Kalau kodemu
  melanggar sebuah aturan, kode itu tidak dikompilasi.

Harga dari cara Rust adalah kamu harus mempelajari aturannya. Sisa bab ini membahas aturan-aturan
itu.

## Dua tempat untuk data: tumpukan dan heap

Komputer menyimpan datamu di dua tempat. Kamu hanya perlu gambaran kasar tentang masing-masing.

**Tumpukan** (stack) itu cepat dan rapi. Bayangkan tumpukan piring. Kamu hanya bisa menaruh piring
di atas dan mengambil piring dari atas. Setiap variabel yang ukurannya sudah diketahui sebelumnya,
seperti `i32`, berada di sini. Ketika sebuah fungsi selesai, piring-piringnya diambil.

**Heap** adalah ruang besar yang terbuka. Ketika kamu butuh tempat untuk sesuatu yang ukurannya
tidak diketahui sebelumnya, seperti teks yang diketik pengguna, kamu meminta sepotong heap dan
menerima alamatnya. Alamat itu kecil dan berukuran tetap, jadi bisa ditaruh di tumpukan. Data yang
ditunjuknya tetap berada di heap sampai ada yang membebaskannya.

Sebuah `String` memakai keduanya (Gambar 6). Di tumpukan, ia menyimpan tiga field kecil: pointer ke
karakter-karakternya, berapa banyak karakter yang ada sekarang (*panjang*, length), dan berapa
banyak ruang yang sudah dipesan (*kapasitas*, capacity). Karakter-karakternya sendiri ada di heap.

<figure>
<img src="figures/stack-heap.svg"
alt="Gambar 6. Sebuah String berada di dua tempat. Bagian kecil yang berukuran tetap ada di tumpukan dan menunjuk ke teks di heap." />
<figcaption aria-hidden="true"><strong>Gambar 6.</strong> Sebuah String berada di dua tempat. Bagian
kecil yang berukuran tetap ada di tumpukan dan menunjuk ke teks di heap.</figcaption>
</figure>

Inilah gambaran yang perlu kamu simpan di kepala sampai akhir bab. Kepemilikan sebagian besar
menyangkut bagian heap: *siapa yang bertanggung jawab membebaskannya?*

## Tiga aturan

> **Gambaran yang perlu diingat.**
>
> 1.  Setiap nilai punya **pemilik**: untuk sekarang, sebuah variabel.
> 2.  Pada satu waktu hanya boleh ada **satu pemilik**.
> 3.  Ketika pemilik **keluar dari lingkup**, nilainya **dibuang**: memorinya dibebaskan.

*Lingkup* (scope) adalah bagian kode tempat sebuah variabel ada. Lingkup dimulai di `let` dan
berakhir di kurung kurawal penutup `}` dari blok tempat variabel itu berada.

Kamu bisa melihat aturan-aturan ini bekerja. Program ini mendefinisikan sebuah tipe kecil yang
mencetak pesan ketika dibuang. Jangan pelajari dulu bagaimana tipe itu ditulis. Cukup baca
keluarannya.

> **Tebak dulu.**
>
> Tiga nilai dibuat: `a`, `b`, dan `c`. Menurutmu, dalam urutan apa baris “drop” muncul?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Keluaran**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` dibuang begitu blok miliknya berakhir. Di akhir `main`, nilai-nilai dibuang dalam urutan
**terbalik** dari urutan pembuatannya: `c` dulu, baru `a`. Kamu tidak pernah menulis satu baris pun
untuk membebaskan sesuatu. Rust menyisipkan pemanggilannya untuk kamu, tepat di kurung kurawal
penutup.

## Memindahkan sebuah nilai

Sekarang bagian yang sering mengejutkan orang. Ini program dengan angka:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Keluaran**

``` text
x = 5, y = 5
```

Keduanya bisa dipakai. Sekarang bentuk yang sama, dengan sebuah `String`.

> **Tebak dulu.**
>
> Apakah ini bisa dikompilasi? Hanya ada dua jawaban yang mungkin, dan kamu sudah tahu tiga
> aturannya.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Kata kompiler**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Kode ini tidak dikompilasi. Baca error itu seperti sebuah cerita (Gambar 7): `s1` lahir di baris 2,
*dipindahkan* di baris 3, dan dipakai di baris 5, setelah ia tidak ada lagi.

<figure>
<img src="figures/error-anatomy.svg"
alt="Gambar 7. Bagian-bagian sebuah error kompiler, memakai error di atas. Baris yang panjang dipersingkat. Baca nomornya berurutan: apa, di mana, bagaimana semuanya dimulai, di mana nilainya dipindahkan, baris mana yang melanggar aturan, dan saran perbaikan." />
<figcaption aria-hidden="true"><strong>Gambar 7.</strong> Bagian-bagian sebuah error kompiler,
memakai error di atas. Baris yang panjang dipersingkat. Baca nomornya berurutan: apa, di mana,
bagaimana semuanya dimulai, di mana nilainya dipindahkan, baris mana yang melanggar aturan, dan
saran perbaikan.</figcaption>
</figure>

Mengapa `s1` tidak ada lagi? Lihat apa yang dilakukan `let s2 = s1;` pada memori (Gambar 8). Rust
menyalin tiga field kecil di tumpukan: pointer, panjang, kapasitas. Rust **tidak** menyalin teks di
heap, karena itu bisa lambat kalau teksnya besar. Sekarang `s1` dan `s2` sama-sama menunjuk ke data
heap yang sama. Kalau keduanya dibiarkan hidup, keduanya akan mencoba membebaskannya di akhir, dan
memori itu akan dibebaskan dua kali, yang merupakan bug serius.

Aturan 1 dan 2 mencegahnya. Hanya boleh ada satu pemilik, jadi setelah baris `let s2 = s1;`
pemiliknya adalah `s2`, dan `s1` tidak valid lagi. Kita sebut nilai itu **dipindahkan** (moved) dari
`s1` ke `s2`.

<figure>
<img src="figures/move.svg"
alt="Gambar 8. Apa yang dilakukan let s2 = s1. Hanya bagian kecil di tumpukan yang disalin. Variabel lama dicoret, sehingga hanya satu pemilik yang akan membebaskan teks di heap." />
<figcaption aria-hidden="true"><strong>Gambar 8.</strong> Apa yang dilakukan let s2 = s1. Hanya
bagian kecil di tumpukan yang disalin. Variabel lama dicoret, sehingga hanya satu pemilik yang akan
membebaskan teks di heap.</figcaption>
</figure>

Sebuah pemindahan mengubah siapa yang bertanggung jawab untuk membersihkan. Teks di heap tidak
disalin dan tidak ada yang dibebaskan. Hanya bagian kecil di tumpukan yang disalin (Gambar 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Gambar 9. Siapa yang memiliki teks, baris demi baris. Kepemilikan berpindah dari s1 ke s2 pada baris kedua contoh, dan kurung kurawal penutup milik s2 membebaskan memorinya." />
<figcaption aria-hidden="true"><strong>Gambar 9.</strong> Siapa yang memiliki teks, baris demi
baris. Kepemilikan berpindah dari s1 ke s2 pada baris kedua contoh, dan kurung kurawal penutup milik
s2 membebaskan memorinya.</figcaption>
</figure>

> **Datang dari bahasa lain?.**
>
> - **Python dan JavaScript:** `s2 = s1` membuat dua nama untuk objek yang sama, dan kedua nama itu
>   tetap valid. Rust tidak mengizinkan itu untuk data yang dimiliki, karena Rust tidak akan tahu
>   siapa yang membebaskan memorinya.
> - **C++:** di C++, `s2 = s1` membuat salinan. `let s2 = s1;` di Rust berperilaku seperti
>   `s2 = std::move(s1)`, hanya saja tidak ada move constructor yang dijalankan dan kompiler
>   **melarang** penggunaan `s1` sesudahnya.
> - **Java dan Go:** kamu tidak pernah memikirkan hal ini, karena garbage collector yang
>   mengurusnya. Rust meminta sedikit pemikiran di depan, dan sebagai gantinya tidak ada collector
>   saat program berjalan.

## `Copy`: ketika pemindahan bukan pemindahan

Mengapa contoh dengan `i32` berhasil? Karena sebuah bilangan bulat seluruhnya ada di tumpukan. Ia
tidak punya data di heap, jadi tidak ada yang perlu dibebaskan dan tidak ada yang bisa
membingungkan. Tipe seperti itu ditandai `Copy`: menugaskannya membuat salinan yang sungguhan dan
berdiri sendiri, dan kedua variabel tetap valid.

Di antara tipe yang sudah kamu temui, ini yang `Copy`: semua bilangan bulat, float, `bool`, `char`,
referensi `&`, serta tuple dan array yang hanya terdiri dari tipe `Copy`. Sebuah `String` bukan
`Copy`, karena ia memiliki data di heap.

## Klon (clone): salinan yang kamu minta

Kalau kamu memang ingin dua `String` yang terpisah, katakan dengan `.clone()`. Ini menggandakan data
di heap juga.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Keluaran**

``` text
s1 = hello, s2 = hello
```

Sekarang ada dua pemilik dari dua potong data heap yang terpisah. Kata `.clone()` di kode adalah
sinyal kecil: *ini mungkin mahal.* Rust tidak pernah menyalin data heap diam-diam, dan kata
`.clone()` adalah tandanya bahwa itu terjadi.

> **Awas.**
>
> Jangan memperbaiki setiap error kepemilikan dengan menambahkan `.clone()`. Cara itu berhasil,
> tetapi ia menyembunyikan pertanyaan yang sebenarnya: *apakah bagian kode ini harus memiliki
> datanya, atau hanya melihatnya?* Bab berikutnya memberi kamu jawaban yang lebih baik.

## Kepemilikan dan fungsi

Memberikan sebuah nilai ke fungsi bekerja sama seperti `let`. Nilainya berpindah.

> **Tebak dulu.**
>
> `takes` menerima sebuah `String`. Setelah pemanggilan, `main` mencetak `name`. Apakah ini akan
> berhasil?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Kata kompiler**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` memberikan `String` itu kepada fungsi. Parameter `s` milik fungsi menjadi pemiliknya,
dan ketika `takes` selesai, `s` keluar dari lingkup dan teksnya dibuang. Pada baris 8, tidak ada
lagi yang bisa dicetak.

Lihat `note` dari kompiler: *consider changing this parameter type to borrow instead* (pertimbangkan
untuk mengubah tipe parameter ini agar meminjam). Itulah gagasan bab berikutnya.

Satu jalan keluar adalah menyerahkan nilai itu kembali, dengan mengembalikannya:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Keluaran**

``` text
Ada!
```

Ini berhasil: `name` berpindah masuk, dan pemilik yang baru berpindah keluar. Tetapi caranya juga
terasa canggung. Kalau kamu hanya ingin bertanya “berapa panjang teks ini?”, kamu tidak ingin
menyerahkannya lalu menerimanya kembali. Untuk itu, Rust punya *referensi*.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini membuat sebuah `String`, membuat salinan yang berdiri sendiri, menambahkan `!` ke
> salinan itu, lalu mencetak keduanya. Urutkan barisnya.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Hapus `.clone()` dari contoh klon dan baca error-nya.
> 2.  Ubah `x` dan `y` di contoh angka menjadi `String`, lalu lihat baris mana yang dikeluhkan.
> 3.  Di contoh `Noisy`, tambahkan nilai keempat `_d` di dalam blok dalam yang baru, dan tebak
>     keluarannya sebelum kamu menjalankannya.
> 4.  Ubah `takes(name)` menjadi `takes(name.clone())`. Kode itu bisa dikompilasi. Apakah itu
>     perbaikan yang tepat, atau ada yang lebih baik? (Simpan jawabanmu; [Bab 5](05-borrowing.md)
>     akan membahasnya lagi.)

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Sebutkan tiga aturan kepemilikan.
> 2.  Setelah `let b = a;`, kapan kamu masih bisa memakai `a`, dan kapan tidak?
> 3.  Apa yang dilakukan `.clone()` yang tidak dilakukan sebuah pemindahan?
> 4.  Kapan sebuah nilai dibuang?
> 5.  Apa yang terjadi pada `name` ketika kamu memanggil `takes(name)` kalau `takes` punya parameter
>     `String`?
> 6.  *Dari [Bab 3](03-functions-and-control-flow.md):* Berapa nilai sebuah blok yang baris
>     terakhirnya diakhiri titik koma?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-04-ownership)

> **Ringkasan.**
>
> - Setiap nilai punya satu pemilik. Ketika pemilik meninggalkan lingkup, nilainya dibuang.
> - Menugaskan atau memberikan nilai yang dimiliki akan **memindahkannya**. Variabel yang lama tidak
>   bisa dipakai.
> - Tipe sederhana yang hanya ada di tumpukan, seperti angka, adalah `Copy`, jadi disalin.
> - `.clone()` membuat salinan sungguhan atas permintaan.
> - **Gambaran yang perlu diingat:** sebuah `String` adalah benda kecil di tumpukan yang menunjuk ke
>   teks di heap, dan tepat satu variabel yang memilikinya.
