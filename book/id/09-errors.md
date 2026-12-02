<!-- i18n: source=ea6859c1 status=draft -->

# Menangani error

<div class="lede">

Hal-hal bisa salah: sebuah file hilang, pengguna mengetik “empat puluh” padahal yang diminta angka,
panggilan jaringan gagal. Rust menjadikan semua ini bagian dari tipe sebuah fungsi, sehingga kamu
tidak bisa melupakannya. Bab ini menunjukkan caranya.

</div>

> **Yang akan kamu pelajari.**
>
> - Beda antara bug (sebuah panic) dan kegagalan yang sudah diperkirakan (sebuah `Result`).
> - Cara kerja `Result<T, E>`, dan cara menanganinya dengan `match`.
> - Cara operator `?` meneruskan error ke pemanggil.
> - Kapan `unwrap` dan `expect` boleh dipakai.

## Dua jenis kegagalan

Rust membagi kegagalan menjadi dua kelompok.

- **Bug.** Program berada dalam keadaan yang seharusnya mustahil: indeks yang melewati ujung, nilai
  yang seharusnya ada tetapi tidak ada. Respons yang tepat adalah berhenti, dengan terang-terangan.
  Rust menyebutnya **panic**.
- **Kegagalan yang sudah diperkirakan.** Sebuah file bisa saja tidak ada. Masukan bisa saja bukan
  angka. Ini hal yang wajar, dan program harus memutuskan sendiri apa yang dilakukan. Rust
  mengembalikannya sebagai **`Result`**.

Kamu sudah pernah menemui panic: `v[99]` pada daftar yang pendek. Kamu juga bisa membuatnya sendiri
dengan `panic!("message")`, atau dengan memanggil `unwrap` pada sesuatu yang gagal:

> **Tebak dulu.**
>
> `"forty"` bukan angka. Menurutmu apa yang dilakukan `parse`, dan apa yang dilakukan `unwrap`
> terhadap hasilnya?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Kata program**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Sebuah panic mencetak tempat dan alasannya, lalu program berakhir dengan kode keluar bukan nol. Itu
tidak masalah kalau penyebabnya bug. Tetapi itu tidak boleh terjadi untuk sesuatu yang bisa
disebabkan pengguna hanya dengan mengetik, dan itulah mengapa bagian berikutnya penting.

## Result: berhasil atau gagal, sebagai sebuah nilai

`parse` tidak menebak-nebak. Ia mengembalikan sebuah `Result`, yaitu sebuah enum dari pustaka
standar:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` menyimpan nilai yang berhasil, bertipe `T`. `Err(error)` menyimpan error-nya, bertipe
`E`. Gagasannya sama dengan `Option` di [Bab 7](07-enums-and-match.md), hanya saja kegagalannya
disertai alasan. Pakai `match` untuk menangani keduanya:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Keluaran**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` memberi tahu `parse` tipe apa yang harus dihasilkan. Tanda kecil `::<i32>` itu
disebut turbofish (“ikan turbo”), dan dipakai ketika Rust tidak bisa menebak tipenya sendiri.

## Mengembalikan Result dari fungsimu sendiri

Kalau fungsimu sendiri bisa gagal, kembalikan sebuah `Result`. Di sini error-nya hanya sebuah
`String` biasa, yang sudah cukup untuk program pertama:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Keluaran**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

Signature `Result<u32, String>` adalah janji kepada setiap pemanggil: *kamu akan mendapat sebuah
umur, atau kamu akan mendapat pesan yang menjelaskan mengapa tidak.* Pemanggil tidak bisa memakai
umur itu tanpa lebih dulu menangani kasus `Err`.

## Operator ?

Kalau satu fungsi memanggil beberapa hal yang bisa gagal, menangani semuanya dengan `match` membuat
kode ramai. Operator `?` mengerjakan hal yang paling sering dibutuhkan: kalau nilainya `Ok`, ia
mengambil nilai di dalamnya dan program lanjut. Kalau nilainya `Err`, ia **langsung mengembalikan
error itu dari fungsi yang sedang berjalan** (Gambar 14).

<figure>
<img src="figures/result.svg"
alt="Gambar 14. Tiga langkah, yang masing-masing bisa gagal. Di setiap ? program tetap berada di jalur Ok atau pindah ke jalur Err dan melewati sisanya." />
<figcaption aria-hidden="true"><strong>Gambar 14.</strong> Tiga langkah, yang masing-masing bisa
gagal. Di setiap ? program tetap berada di jalur Ok atau pindah ke jalur Err dan melewati
sisanya.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Keluaran**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

Baris `part.trim().parse()?` adalah inti dari semuanya. Kalau angkanya salah, `sum_numbers` berhenti
saat itu juga dan menyerahkan error-nya kepada pemanggilnya. Tidak ada `match`, dan error tidak bisa
diabaikan. Tanda `?` adalah singkatan dari “atau kembalikan error-nya”. Ia juga mengubah error itu
menjadi tipe error milik fungsi, dan itulah sebabnya `Box<dyn Error>` bisa menerima error standar
apa pun.

Kamu hanya bisa memakai `?` di dalam fungsi yang sendirinya mengembalikan sebuah `Result` (atau
sebuah `Option`). Secara bawaan `main` tidak mengembalikan apa-apa, jadi kode ini gagal:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Kata kompiler**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Pesan kompiler yang lengkap juga menyarankan perbaikannya: ubah `main` supaya mengembalikan sebuah
`Result`. Tipe yang biasa dipakai pemula adalah `Result<(), Box<dyn Error>>`. Baca begini: “tidak
ada apa-apa kalau berhasil, atau *error jenis apa pun* kalau gagal”. `Box<dyn Error>` adalah kotak
yang bisa menyimpan tipe error apa pun, sehingga `?` berfungsi untuk semuanya.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Kata program**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Ketika `main` mengembalikan sebuah `Err`, program mencetaknya lalu keluar dengan kode gagal. Ketika
semuanya berjalan lancar, `main` berakhir dengan `Ok(())`: tanda `()` berarti “tidak ada yang
dikembalikan”, dan `Ok` membungkusnya. Pola ini adalah dasar proyek di [Bab
13](13-project-wordfreq.md).

## Mengubah Option menjadi Result

Kadang kamu punya sebuah `Option` dan ingin mendapat error yang disertai alasan. `ok_or`
melakukannya:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Keluaran**

``` text
Ok("hello")
Err("the text is empty")
```

## Membaca masukan

Program sungguhan mengambil teksnya dari pengguna. Program berikut membaca satu baris lalu mencoba
mengubahnya menjadi angka. Kamu tidak bisa menjalankannya sebagai bagian dari buku ini, karena ia
menunggu kamu, tetapi kamu bisa menjalankannya sendiri dengan `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line` juga mengembalikan sebuah `Result`, karena membaca bisa gagal. Di sini kita memakai
`expect`, yang membuat program berhenti dengan pesan kita. Untuk program yang sangat kecil, itu bisa
diterima. Alat yang diandalkan orang akan memakai `?`. Baris `read_line(&mut input)` meminjamkan
`String` kita sebagai `&mut`, dan `read_line` menambahkan teks yang diketik ke dalamnya ([Bab
5](05-borrowing.md) lagi).

## Kapan unwrap boleh dipakai?

`unwrap()` dan `expect("why this cannot fail")` mengubah error menjadi panic. Pakai keduanya:

- **dalam contoh dan percobaan cepat**, ketika program berhenti tidak jadi masalah,
- **dalam tes**, karena panic adalah cara sebuah tes gagal,
- **ketika kamu tahu kegagalannya mustahil**, misalnya mengurai literal yang baru saja kamu tulis:
  `"42".parse::<i32>().unwrap()`.

Kalau kamu memakai `expect`, tulis *alasan* mengapa panggilan itu seharusnya berhasil. Saat gagal,
kamu jadi tahu apa yang dipercayai penulisnya:

``` text
the list should not be empty
```

Jangan pakai keduanya untuk apa pun yang bisa salah karena pengguna, file, atau jaringan. Untuk itu,
kembalikan sebuah `Result` dan pakai `?`.

> **Datang dari bahasa lain?.**
>
> - **JavaScript, Python, Java, C#:** exception naik menembus tumpukan pemanggilan (call stack), dan
>   di Python, JavaScript, dan C# signature fungsi tidak memperingatkanmu. (Checked exception di
>   Java memperingatkan, tetapi hanya sebagian.) Di Rust kemungkinan gagal ada di tipe kembalian,
>   dan `?` adalah cara yang terlihat, hanya satu karakter, untuk meneruskannya ke atas.
> - **Go:** `Result` dan `?` adalah gagasan yang sama dengan
>   `val, err := ...; if err != nil { return err }`, dengan pemeriksaan yang sudah menyatu di dalam
>   tipe.
> - **C:** tidak ada lagi kode kembalian `-1` yang tidak pernah diperiksa siapa pun. Sebuah `Result`
>   yang diabaikan menghasilkan peringatan dari kompiler.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Fungsi ini membaca angka dari teks lalu menggandakannya, atau mengembalikan error penguraiannya.
> Urutkan barisnya.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Di `parse_age`, tambahkan aturan kedua: umur di bawah 1 juga sebuah error.
> 2.  Di `sum_numbers`, tambahkan angka yang terlalu besar untuk sebuah `i32`, seperti
>     `99999999999`, lalu baca error-nya. Apakah jenisnya sama dengan `InvalidDigit`?
> 3.  Ganti `?` dengan `.unwrap()` di `sum_numbers` dan panggil dengan `"1, x"`. Apa yang berubah?
> 4.  Buat `main` mengembalikan `Result<(), Box<dyn Error>>` dan pakai `?` pada salah satu
>     panggilan.

## Buat sendiri

> **Buat sendiri.**
>
> Tulis `fn divide(a: f64, b: f64) -> Result<f64, String>` yang mengembalikan error ketika `b` nol.
> Panggil dengan beberapa pasang angka dan cetak setiap jawaban atau pesannya.
>
> Lalu tulis `fn average(numbers: &[f64]) -> Result<f64, String>` yang mengembalikan error untuk
> irisan (slice) kosong, dan selain itu mengembalikan rata-ratanya. Petunjuk:
> `numbers.iter().sum::<f64>()`.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa beda antara panic dan `Result`? Beri satu contoh untuk masing-masing.
> 2.  Apa dua varian dari `Result<T, E>`?
> 3.  Apa yang dilakukan `?` pada sebuah `Err`? Pada sebuah `Ok`?
> 4.  Mengapa `?` tidak bisa dikompilasi di dalam `main` yang tidak mengembalikan apa-apa?
> 5.  Sebutkan satu tempat di mana `unwrap` boleh dipakai dan satu tempat di mana tidak boleh.
> 6.  *Dari [Bab 7](07-enums-and-match.md):* Apa beda antara `Option` dan `Result`?
> 7.  *Dari [Bab 8](08-collections.md):* Apa yang dikembalikan `v.get(99)` untuk daftar yang pendek?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-09-errors)

> **Ringkasan.**
>
> - Panic untuk bug. `Result<T, E>` untuk kegagalan yang kamu perkirakan.
> - `match` menangani `Ok` dan `Err`. `?` meneruskan sebuah `Err` ke pemanggil dan membuka isi
>   sebuah `Ok`.
> - Fungsi yang memakai `?` harus sendirinya mengembalikan sebuah `Result`. Untuk `main`, pakai
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` dan `expect` menyebabkan panic. Simpan keduanya untuk tes, percobaan, dan kasus yang
>   mustahil gagal.
