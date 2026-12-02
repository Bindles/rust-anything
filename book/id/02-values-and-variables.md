<!-- i18n: source=45a1d5c2 status=draft -->

# Nilai dan variabel

<div class="lede">

Sebuah program sebagian besar berisi nilai yang berpindah-pindah: angka, teks, jawaban ya atau
tidak. Bab ini menunjukkan bagaimana Rust menyimpannya, mengapa variabel tidak bisa berubah kecuali
kamu memintanya, dan apa saja tipe dasarnya.

</div>

> **Yang akan kamu pelajari.**
>
> - Bagaimana `let` membuat variabel, dan mengapa variabel tetap secara bawaan.
> - Untuk apa `mut`, pembayangan (shadowing), dan `const`.
> - Tipe dasar: bilangan bulat, float, `bool`, `char`, tuple, dan array.
> - Cara mencetak nilai dengan `{}` dan `{:?}`.

## Variabel itu tetap secara bawaan

Kamu membuat variabel dengan `let`. Setelah punya nilai, variabel itu mempertahankan nilainya.

> **Tebak dulu.**
>
> Apakah program ini bisa dikompilasi? Kalau tidak, menurutmu apa yang akan dikeluhkan kompiler?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Program ini tidak bisa dikompilasi. Ini kata kompiler, dipersingkat menjadi baris-baris yang
penting:

**Kata kompiler**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Imutabel* (immutable) artinya “tidak bisa diubah”. Di Rust, sebuah variabel imutabel kecuali kamu
menambahkan kata kunci `mut`. Kompiler bahkan menunjukkan perbaikannya: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Keluaran**

``` text
x is 5
x is 6
```

Mengapa sebuah bahasa mengharuskan kamu meminta agar sebuah variabel boleh berubah? Karena
kebanyakan variabel tidak pernah perlu berubah, dan saat membaca kode, variabel yang tetap berarti
satu hal lebih sedikit yang harus dilacak. Sebuah `mut` di dalam kode memberi tahu kamu: *perhatikan
yang satu ini.*

## Mencetak nilai

Kamu sudah melihat `{x}` di dalam `println!`. Nama variabel di dalam kurung kurawal diganti dengan
nilai variabel itu. Kamu juga bisa membiarkan kurungnya kosong dan menuliskan nilai-nilainya setelah
teks.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Keluaran**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` artinya “dua angka setelah tanda desimal”. `{:>6}` meratakan ke kanan dalam kolom selebar
enam karakter, `{:<6}` meratakan ke kiri, dan `{:^6}` menaruhnya di tengah. Kamu tidak perlu
menghafalnya. Cari saja saat kamu membutuhkannya.

Untuk nilai yang tidak punya bentuk teks biasa, seperti tuple dan daftar, pakai `{:?}`. Tanda `?`
berarti “format debug”: bentuk yang ditujukan untuk programmer.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Keluaran**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Pembayangan (shadowing): variabel baru dengan nama yang sama

Kamu bisa membuat variabel baru dengan `let` memakai nama yang sudah ada. Variabel yang baru
*membayangi* yang lama: mulai dari baris itu, nama tersebut berarti variabel yang baru.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Keluaran**

``` text
3
```

`spaces` yang pertama adalah teks. `spaces` yang kedua adalah angka. Pembayangan memungkinkan kamu
mengganti tipe sambil mempertahankan nama yang bagus. `mut` tidak bisa melakukannya, karena variabel
`mut` mempertahankan tipenya seumur hidup.

> **Awas.**
>
> `let x = 6;` tidak sama dengan `x = 6;`. Yang pertama membuat variabel **baru**. Yang kedua
> **mengubah** variabel lama, dan hanya bisa dipakai dengan `mut`.

## Konstanta

Sebuah `const` adalah nilai yang tetap untuk seluruh program. Menurut kebiasaan, namanya ditulis
dengan huruf kapital, dan konstanta harus punya tipe.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Keluaran**

``` text
3600
```

Pakai konstanta untuk angka yang punya makna, supaya tidak ada orang yang bertanya-tanya dari mana
`3600` itu datang.

## Tipe

Setiap nilai punya sebuah *tipe*: tipe menyatakan nilai itu termasuk jenis apa. Rust biasanya
menemukan tipenya sendiri (*inferensi tipe*, type inference), dan kamu juga bisa menuliskannya
dengan titik dua: `let x: i32 = 5;`.

**Bilangan bulat** adalah angka tanpa pecahan. Namanya menyebutkan ukurannya: `i8`, `i16`, `i32`,
`i64`, `i128` bertanda (bisa negatif). `u8`, `u16`, `u32`, `u64`, `u128` tidak bertanda (nol dan ke
atas). Kalau tidak ada hal lain yang menentukan tipenya, sebuah bilangan bulat bertipe `i32`.

**Float** adalah angka dengan tanda desimal: `f32` dan `f64`. Bawaannya `f64`.

**`bool`** adalah `true` atau `false`.

**`char`** adalah satu karakter, di dalam tanda kutip tunggal: `'a'`, `'7'`, `'é'`, `'🦀'`. Sebuah
`char` berukuran empat byte, jadi ia bisa menampung karakter Unicode apa pun.

Ukuran-ukuran itu nyata, dan kami mengukurnya (Gambar 5). Sebuah `char` berukuran empat byte dan
sebuah `bool` satu byte. Perhatikan `String` dan `&str`: keduanya memakai tempat lebih banyak
daripada kebanyakan angka tunggal, karena keduanya juga mengingat di mana karakternya berada dan
berapa banyak jumlahnya (sebuah `String` juga menyimpan kapasitasnya). Kita bahas itu di [Bab
4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Gambar 5. Ukuran tipe-tipe umum dalam byte, diukur dengan std::mem::size_of. Tipe teks, yang berwarna oranye, lebih besar daripada kebanyakan angka karena membawa pointer dan panjang." />
<figcaption aria-hidden="true"><strong>Gambar 5.</strong> Ukuran tipe-tipe umum dalam byte, diukur
dengan std::mem::size_of. Tipe teks, yang berwarna oranye, lebih besar daripada kebanyakan angka
karena membawa pointer dan panjang.</figcaption>
</figure>

### Tipe tidak boleh dicampur

Rust tidak pernah diam-diam mengubah satu tipe angka menjadi tipe angka lain. Menjumlahkan sebuah
`i32` dan sebuah `i64` adalah error.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Kata kompiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(Kompiler mencetak pesan kedua yang mirip tentang `i32 + i64`. Baca yang pertama.) Untuk
mengonversi, kamu menyatakannya dengan `as`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Keluaran**

``` text
15
44
3
```

Lihat dua baris terakhir. `as` bisa menghilangkan informasi. `300` tidak muat di dalam `u8`, jadi
hasilnya berputar kembali menjadi `44`. `3.99` menjadi `3`: angka desimalnya dipotong. Konversikan
dengan sengaja, dan ketahui apa yang kamu korbankan.

> **Datang dari bahasa lain?.**
>
> - **JavaScript:** di sana hanya ada satu tipe `number`. Rust punya banyak, dan kamu yang memilih.
>   `x | 0` di JavaScript memeras angka menjadi 32 bit, tetapi nilainya tetap sebuah `number` biasa,
>   dan kamu harus mengulangi triknya setelah setiap perhitungan. Sebuah `i32` di Rust selalu 32
>   bit.
> - **Python:** bilangan bulat di sana tidak pernah overflow. Di Rust, sebuah `i32` punya rentang
>   yang tetap. Pada build debug, melewati rentang itu menghentikan program dengan panic. Pada build
>   `--release`, nilainya berputar kembali tanpa suara, jadi periksa sendiri rentangnya kalau itu
>   penting.
> - **C dan C++:** Rust tidak punya konversi otomatis antartipe angka. Rust juga tidak mengizinkan
>   kamu membaca variabel sebelum ia punya nilai.

## Tuple dan array

Sebuah **tuple** mengelompokkan beberapa nilai yang boleh berbeda tipe. Ukurannya tetap. Kamu
mengakses satu bagian dengan titik dan posisi, dihitung dari nol.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Keluaran**

``` text
Ada is 36
Ada / 36
```

Baris `let (name, age, _) = person;` *membongkar* tuple menjadi tiga bagian. Tanda `_` berarti “yang
ini tidak saya perlukan”.

Sebuah **array** menampung beberapa nilai dengan tipe yang **sama**, dengan ukuran yang juga tetap.
Kamu mengakses satu item dengan kurung siku, lagi-lagi dari nol.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Keluaran**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` artinya “lima salinan dari 0”. Array tidak bisa bertambah panjang. Kalau kamu butuh daftar
yang bisa tumbuh, kamu akan memakai `Vec`, di [Bab 8](08-collections.md).

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Baris-baris ini membentuk program yang mencetak `area = 12`. Susun dalam urutan yang benar.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Jadikan `x` pada contoh pertama `mut`, lalu ubah `x` tiga kali.
> 2.  Bayangi `x` sehingga yang pertama berupa angka dan yang kedua berupa teks `"five"`. Cetak
>     keduanya.
> 3.  Coba `let n: u8 = 256;` dan baca error-nya.
> 4.  Ubah `{:.2}` menjadi `{:.0}` dan `{:.5}`. Apa yang terjadi pada `3.14159`?

## Buat sendiri

> **Buat sendiri.**
>
> Tulis program yang mengubah suhu dari Celsius ke Fahrenheit. Pakai `f = c * 9.0 / 5.0 + 32.0`.
> Cetak `100 C = 212 F`, dengan memakai variabel untuk kedua angkanya.
>
> Petunjuk: pakai `f64` dan tulis angkanya dengan tanda desimal (`9.0`, bukan `9`), karena Rust
> tidak mencampur bilangan bulat dan float.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Kata kunci mana yang memungkinkan kamu mengubah sebuah variabel?
> 2.  Apa bedanya `mut` dan pembayangan? Kapan kamu memakai pembayangan?
> 3.  Apa tipe `let x = 2.5;`? Apa tipe `let y = 7;`?
> 4.  Apakah `let total: i32 = 5 + 2.5;` bisa dikompilasi? Mengapa bisa atau mengapa tidak?
> 5.  *Dari [Bab 1](01-hello-cargo.md):* Perintah mana yang memeriksa kodemu tanpa membuat program?
> 6.  Apa yang dilakukan `{:?}` di dalam `println!`?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-02-values-and-variables)

> **Ringkasan.**
>
> - `let` membuat variabel. Variabel itu tetap kecuali kamu menambahkan `mut`.
> - Pembayangan membuat variabel baru dengan nama lama, dan bisa mengubah tipenya.
> - Bilangan bulat (`i32`, `u8`…), float (`f64`), `bool`, `char`, tuple, dan array adalah tipe
>   dasarnya.
> - Rust tidak pernah mencampur tipe angka dengan sendirinya. Pakai `as` dan ketahui apa yang
>   hilang.
> - `{}` mencetak teks biasa. `{:?}` mencetak bentuk debug.
