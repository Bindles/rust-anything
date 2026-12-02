# Jawaban

<a id="answers-01-hello-cargo"></a>

## Bab 1: Halo, Cargo

1.  `rustc` adalah kompiler untuk satu file. `cargo` adalah alat build: ia membuat proyek,
    menjalankan `rustc` untukmu, mengunduh pustaka, dan menjalankan tes.
2.  `cargo check`.
3.  Bahwa itu sebuah makro, bukan fungsi biasa.
4.  Baris 7, kolom 5 di `src/main.rs`.
5.  Rust memeriksa program sebelum program berjalan, supaya sebuah kesalahan hanya memakan beberapa
    detik sekarang, bukan membuat program crash nanti. Kalau ada error, tidak ada program yang bisa
    dijalankan.

<a id="answers-02-values-and-variables"></a>

## Bab 2: Nilai dan variabel

1.  `mut`, seperti pada `let mut x = 1;`.
2.  `mut` membuat satu variabel bisa mengubah nilainya, dan tipenya tetap sama. Pembayangan membuat
    variabel baru dengan nama yang sama, jadi tipenya boleh berubah. Pakai pembayangan untuk
    mengubah sebuah nilai ke bentuk lain, misalnya teks menjadi angka.
3.  `x` bertipe `f64`. `y` bertipe `i32`.
4.  Tidak. `5` adalah bilangan bulat dan `2.5` adalah float, dan Rust tidak mencampurnya. Tulis
    `let total: f64 = 5.0 + 2.5;` supaya angka-angkanya dan tipe yang dideklarasikan semuanya float.
5.  `cargo check`.
6.  Ia mencetak sebuah nilai dalam format debug, yang bisa dipakai untuk tuple, array, dan banyak
    tipe lain.

**Urutkan barisnya.** `width` dan `height` datang sebelum `area`, karena `area` memakai keduanya.
Semua yang lain berada di antara `fn main() {` dan `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Keluaran**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Bab 3: Fungsi dan alur kendali

1.  Kompiler mengatakan `mismatched types`: ia mengharapkan `i32` tetapi menemukan `()`. Hapus titik
    koma supaya `a * b` menjadi ekspresi yang dikembalikan.
2.  `3`. Baris terakhir tidak punya titik koma, jadi itulah nilai blok.
3.  Tidak. Rentang `1..5` berhenti sebelum 5. Pakai `1..=5` untuk menyertakannya.
4.  Kondisi sebuah `if` harus berupa `bool`. Rust tidak memperlakukan angka sebagai benar atau
    salah, sehingga kesalahan seperti `if x = 5` tidak bisa lolos begitu saja.
5.  Ia membayangi `x`: `let` yang kedua membuat variabel baru, dan yang lama tersembunyi. Itu
    berhasil karena pembayangan membuat variabel baru, yang boleh punya tipe berbeda.
6.  Tulis `let mut x = ...;`.

**Urutkan barisnya.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Keluaran**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Bab 4: Kepemilikan (ownership)

1.  Setiap nilai punya satu pemilik. Pada satu waktu hanya ada satu pemilik. Ketika pemilik keluar
    dari lingkup, nilainya dibuang.
2.  Kamu masih bisa memakai `a` kalau tipenya `Copy`, seperti bilangan bulat, float, `bool`, atau
    `char`. Kamu tidak bisa kalau ia memiliki data di heap, seperti `String`, karena nilainya sudah
    dipindahkan ke `b`.
3.  `.clone()` membuat salinan penuh yang berdiri sendiri, termasuk data heap. Sebuah pemindahan
    hanya mengubah pemilik dan tidak menyalin data heap apa pun.
4.  Ketika pemiliknya keluar dari lingkup, yaitu di kurung kurawal penutup blok tempat pemiliknya
    berada. Kalau nilainya sudah dipindahkan, lingkup pemilik yang baru yang menentukan.
5.  `String` itu berpindah ke dalam fungsi. `name` tidak bisa dipakai lagi di `main`, dan teksnya
    dibuang ketika `takes` selesai, kecuali nilainya dikembalikan.
6.  `()`, yang berarti “tidak ada apa-apa”. Titik koma mengubah baris terakhir menjadi sebuah
    pernyataan.

**Urutkan barisnya.** `a` harus ada sebelum diklon, dan `b` harus ada (dan berupa `mut`) sebelum
`push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Keluaran**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Bab 5: Referensi dan peminjaman (borrowing)

1.  `&` adalah peminjaman hanya-baca, dan boleh ada banyak. `&mut` membuat kamu bisa mengubah
    nilainya, dan pada satu waktu hanya boleh ada satu, tanpa ada `&` yang hidup pada saat yang
    sama.
2.  Pada setiap saat kamu boleh punya banyak pembaca (`&`) atau satu penulis (`&mut`), tidak pernah
    keduanya.
3.  `first` adalah pembaca, `push` adalah penulis, dan `first` dipakai setelah penulis mulai. `push`
    mungkin memindahkan datanya, sehingga `first` menunjuk ke memori yang sudah dibebaskan.
4.  `&str`, referensi ke teks yang berada di dalam program.
5.  Parameter `&str` menerima literal string, irisan dari string, dan `String` utuh (dipinjam dengan
    `&`). Parameter `&String` hanya menerima `String`.
6.  `String` itu dipindahkan dari `a` ke `b`. Sekarang `b` adalah pemiliknya, dan `a` tidak valid
    lagi.
7.  `()`, karena titik koma menjadikannya sebuah pernyataan. Itu adalah error tipe kalau fungsi
    tersebut menjanjikan hal lain.

**Urutkan barisnya.** Fungsinya datang lebih dulu. Di dalam `main`, `text` harus dideklarasikan
dengan `mut` sebelum dipinjamkan dengan `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Keluaran**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Bab 6: Struct dan metode

1.  Metode punya `self` (dalam salah satu bentuk) sebagai parameter pertama dan dipanggil dengan
    tanda titik, seperti `r.area()`. Fungsi terasosiasi tidak punya `self` dan dipanggil dengan
    `::`, seperti `Rectangle::new(3, 4)`.
2.  `&self` meminjam untuk membaca, `&mut self` meminjam untuk mengubah, dan `self` mengambil
    kepemilikan, sehingga pemanggil tidak bisa memakai nilai itu sesudahnya.
3.  `#[derive(Debug)]`.
4.  Tidak bisa. Seluruh variabel itu `mut`, atau tidak sama sekali.
5.  `grow` butuh referensi mutabel, dan itu butuh `let mut big`. `let` biasa membuat variabelnya
    hanya bisa dibaca.
6.  Nilainya berpindah ke dalam fungsi, dan variabel kamu tidak bisa dipakai lagi, kecuali struct
    itu `Copy` atau fungsinya mengembalikannya.

**Urutkan barisnya.** Struct datang lebih dulu, lalu blok `impl`, lalu `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Keluaran**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Bab 7: Enum, Option, dan match

1.  Setiap nilai yang mungkin harus punya cabang, kalau tidak kodenya tidak bisa dibangun. Ini
    berguna karena ketika kamu menambahkan varian nanti, kompiler menunjukkan setiap `match` yang
    perlu diperbarui.
2.  `Some(5)` adalah kotak yang berisi angka 5. `None` adalah kotak kosong. Keduanya bertipe
    `Option<i32>`.
3.  Keduanya tipe yang berbeda. `Option` itu mungkin kosong, dan Rust mewajibkan kamu memutuskan apa
    yang dilakukan dalam kasus itu sebelum kamu bisa memakai angka di dalamnya.
4.  Ketika kamu hanya peduli pada satu pola dan ingin mengabaikan sisanya.
5.  “Yang lainnya”. `_` cocok dengan setiap nilai dan tidak mengikatnya ke sebuah nama.
6.  `&self` meminjam nilai untuk membacanya. `&mut self` meminjamnya untuk mengubahnya.
7.  Satu, dan tidak boleh ada referensi `&` yang hidup pada saat yang sama.

**Urutkan barisnya.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Keluaran**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Bab 8: Koleksi: Vec, String, dan HashMap

1.  `v.get(i)` mengembalikan sebuah `Option`: `Some(&item)` atau `None`. `v[i]` mengembalikan item
    itu, atau panic kalau `i` di luar rentang.
2.  Loop `for` pada sebuah `Vec` sebagai nilai akan mengambilnya (sebuah pemindahan). Tulis
    `for x in &v` untuk meminjamnya.
3.  Teks berupa UTF-8, dan satu karakter bisa memakai beberapa byte, jadi satu indeks tidak berarti
    satu karakter. Pakai `.chars()`, atau rentang byte kalau kamu yakin.
4.  Menambahkan satu pada hitungan untuk `word`, mulai dari nol kalau kata itu baru.
5.  Sebuah `HashMap` tidak punya urutan tetap, jadi keluarannya bisa berubah dari satu eksekusi ke
    eksekusi berikutnya.
6.  `Some(value)` dan `None`.
7.  `push` bisa memindahkan item-item itu ke blok memori yang lebih besar, sehingga referensinya
    bisa menunjuk ke memori yang sudah dibebaskan. Rust menegakkan aturan pembaca/penulis pada waktu
    kompilasi.

**Urutkan barisnya.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Keluaran**

``` text
2
```

<a id="answers-09-errors"></a>

## Bab 9: Menangani error

1.  Panic untuk bug, dan mengakhiri program: indeks yang melewati ujung sebuah `Vec`. `Result` untuk
    kegagalan yang sudah diperkirakan dan harus ditangani pemanggil: mengurai teks yang bukan angka.
2.  `Ok(T)` untuk berhasil dan `Err(E)` untuk gagal.
3.  Pada `Err`, ia langsung mengembalikan error itu dari fungsi yang sedang berjalan. Pada `Ok`, ia
    memberimu nilai di dalamnya dan fungsi terus berjalan.
4.  `?` membutuhkan tempat untuk mengembalikan error. `main` secara bawaan mengembalikan `()`, yang
    tidak bisa menyimpan error. Ubah supaya mengembalikan sebuah `Result`.
5.  Boleh: dalam sebuah tes, dalam percobaan cepat, atau pada literal yang kamu tahu valid. Tidak
    boleh: pada masukan pengguna, isi file, atau data jaringan.
6.  `Option` berkata “sebuah nilai atau tidak ada” (`Some` / `None`). `Result` berkata “sebuah nilai
    atau sebuah error yang menjelaskan apa yang salah” (`Ok` / `Err`).
7.  `None`. Metode `get` mengembalikan sebuah `Option`, dan tidak ada item pada indeks 99.

**Urutkan barisnya.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Keluaran**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Bab 10: Trait dan generik, pelan-pelan

1.  `T` mewakili tipe apa pun. `: PartialOrd` membatasinya pada tipe yang bisa dibandingkan dengan
    `<` dan `>`, dan itulah yang memungkinkan fungsi membandingkan dua di antaranya.
2.  Daftar bernama berisi metode yang dijanjikan akan disediakan oleh sebuah tipe, sehingga kode
    bisa ditulis untuk “tipe apa pun yang punya ini”.
3.  `Debug` mencetak bentuk yang ditujukan bagi programmer (`{:?}`), dan bisa diturunkan dengan
    `derive`. `Display` mencetak bentuk yang ditujukan bagi pengguna (`{}`), dan harus kamu tulis
    sendiri.
4.  Struct itu disalin saat penugasan dan saat diberikan ke fungsi, tidak dipindahkan, sehingga
    variabel lama tetap bisa dipakai. Semua field-nya juga harus `Copy`.
5.  Dari masukan mana referensi yang dikembalikan meminjam, sehingga kompiler bisa memeriksa bahwa
    hasilnya tidak hidup lebih lama daripada masukan itu. Ia tidak mengubah berapa lama apa pun
    hidup.
6.  Sebuah enum generik dengan dua varian, `Some(T)` dan `None`.
7.  Pemindahan mengganti pemilik dan membuat variabel lama tidak bisa dipakai. Salinan menggandakan
    nilai kecil yang hanya ada di tumpukan, dan keduanya tetap bisa dipakai.

**Urutkan barisnya.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Keluaran**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Bab 11: Closure dan iterator

1.  Sebuah closure dengan dua parameter, `a` dan `b`, yang mengembalikan jumlah keduanya.
2.  Sebuah closure menangkap variabel dari tempat ia dibuat, biasanya dengan meminjamnya. Sebuah
    fungsi tidak punya lingkungan seperti itu.
3.  Metode seperti `map` dan `filter` hanya menyusun rencana. Pekerjaannya terjadi ketika ada yang
    meminta hasil, seperti `collect`, `sum`, atau loop `for`.
4.  `.iter()` meminjam setiap `String` (`&String`) dan membiarkan daftarnya. `.into_iter()`
    mengambil setiap `String` keluar dari daftar dan membuat daftar itu habis terpakai.
5.  Ia perlu tahu koleksi mana yang harus dibangun. Beri tahu dengan anotasi tipe
    (`let v: Vec<i32> = ...`) atau dengan turbofish (`.collect::<Vec<i32>>()`).
6.  Ia langsung mengembalikan error itu dari fungsi yang sedang berjalan.
7.  Sebuah `Option`: `Some(&item)` kalau indeks atau kuncinya ada, `None` kalau tidak.

**Urutkan barisnya.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Keluaran**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Bab 12: Modul, crate, dan tes

1.  Paket adalah apa yang dibangun Cargo: sebuah folder dengan `Cargo.toml`. Crate adalah satu
    program atau pustaka di dalamnya. Modul adalah sekelompok kode bernama di dalam sebuah crate.
2.  Privat. Tambahkan `pub` di depan sebuah item supaya terlihat dari luar modul.
3.  `use` membawa sebuah nama ke dalam lingkup sehingga kamu bisa memakai nama pendek, bukan path
    lengkapnya.
4.  `cargo add <name>`.
5.  Ia menandai kode yang hanya dikompilasi ketika kamu menjalankan tes, sehingga fungsi pembantu
    tes tidak ikut masuk ke programmu yang biasa.
6.  Syarat pada sebuah tipe generik, seperti `T: PartialOrd`, yang menyatakan apa yang harus bisa
    dilakukan tipe itu.
7.  Ia menjalankan pipeline iterator dan mengumpulkan item-itemnya ke dalam koleksi baru, seperti
    sebuah `Vec`.

**Urutkan barisnya.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Keluaran**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Bab 13: Proyek: penghitung kata

1.  Ia menerima teks dan mengembalikan sebuah nilai, tanpa file atau masukan, jadi sebuah tes bisa
    memanggilnya dengan string kecil dan membandingkan hasilnya. `main` membaca file dan mencetak,
    yang lebih sulit diperiksa.
2.  Ia hanya membaca teksnya. Sebuah `&str` meminjam, jadi pemanggil tetap memegang kepemilikan dan
    bisa memberikan sebuah literal, sebuah `String`, atau sebuah irisan (slice).
3.  Ia memutuskan hasil seri. Kalau dua item sama menurut hitungan, `then` membandingkan keduanya
    berdasarkan kata.
4.  Semuanya berhasil, dan tidak ada nilai untuk dikembalikan. `Ok` adalah varian sukses, dan `()`
    berarti “tidak ada apa-apa”.
5.  `fs::read_to_string(path)?` mengembalikan sebuah `Err`, dan `?` mengembalikan error itu dari
    `main`, sehingga program mencetaknya dan keluar dengan kode gagal.
6.  Fungsi itu bisa memakai nilai tanpa memilikinya. Pemiliknya tetap memegangnya, dan peminjaman
    berakhir ketika fungsi selesai.
7.  Tidak. `word` sudah dipindahkan ke dalam map, jadi sekarang map yang memilikinya. `String` bukan
    `Copy`.
