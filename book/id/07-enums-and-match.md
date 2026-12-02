<!-- i18n: source=5a18260a status=draft -->

# Enum, Option, dan match

<div class="lede">

Sebuah struct berkata “nilai ini punya *ini dan ini dan ini*”. Sebuah enum berkata “nilai ini adalah
*ini atau itu atau yang itu*”. Bersama `match`, enum adalah cara Rust mengatakan apa yang di bahasa
lain diserahkan kepada `null`, flag, dan komentar.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara mendefinisikan enum, dengan dan tanpa data di dalamnya.
> - Cara `match` memilih tindakan, dan mengapa ia harus mencakup setiap kasus.
> - Apa itu `Option`, dan cara Rust menghindari `null`.
> - Cara `if let` menangani satu kasus saja.

## Memilih di antara beberapa jenis

Sebagian nilai datang dalam beberapa jenis yang berbeda. Lampu lalu lintas berwarna merah, kuning,
atau hijau. Sebuah koin adalah penny, nickel, dime, atau quarter. Sebuah **enum** (singkatan dari
*enumeration*, enumerasi) mendaftar jenis-jenis itu. Setiap jenis disebut **varian**.

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Keluaran**

``` text
stop
slow down
go
```

Kamu menulis sebuah varian dengan nama enum dan `::`, misalnya `Light::Red`. Nilai bertipe `Light`
persis salah satu dari ketiganya, tidak pernah dua sekaligus, dan tidak pernah sesuatu yang lain.

## match

`match` membandingkan sebuah nilai dengan daftar **pola**, dari atas ke bawah. Pola pertama yang
cocok menjalankan kodenya (Gambar 11). Setiap baris disebut *cabang*: sebuah pola, `=>`, dan sebuah
ekspresi. `match` juga sebuah ekspresi, jadi ia menghasilkan nilai.

<figure>
<img src="figures/match.svg"
alt="Gambar 11. Cara match memilih. Ia mencocokkan nilai dengan setiap pola dari atas ke bawah, dan yang pertama cocok menang. Kalau ada kasus yang terlewat, kodenya tidak bisa dibangun." />
<figcaption aria-hidden="true"><strong>Gambar 11.</strong> Cara match memilih. Ia mencocokkan nilai
dengan setiap pola dari atas ke bawah, dan yang pertama cocok menang. Kalau ada kasus yang terlewat,
kodenya tidak bisa dibangun.</figcaption>
</figure>

### match harus mencakup setiap kasus

> **Tebak dulu.**
>
> `match` ini tidak punya cabang untuk `Dime`. Menurutmu, apa yang dilakukan kompiler?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**Kata kompiler**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

Programnya ditolak. Sebuah `match` harus **menyeluruh** (*exhaustive*): setiap nilai yang mungkin
butuh sebuah cabang. Ini hadiah. Ketika kamu menambahkan varian baru ke sebuah enum nanti, kompiler
menunjukkan setiap `match` di program yang sekarang berlubang (kecuali kalau `match` itu berakhir
dengan cabang `_`, yang menyembunyikan masalahnya). Kamu tidak mungkin lupa satu pun.

Untuk mengatakan “yang lainnya”, pakai pola `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Keluaran**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Ada beberapa pola baru di sini: `1 | 2 | 3` berarti “1 atau 2 atau 3”, `4..=10` adalah sebuah
rentang, dan `x if x % 2 == 0` mengikat nilai ke `x` lalu menambahkan sebuah syarat (sebuah
*guard*). `_` cocok dengan apa saja.

## Varian yang membawa data

Kekuatan sebenarnya adalah sebuah varian bisa menyimpan nilai. Setiap varian boleh menyimpan hal
yang berbeda.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Keluaran**

``` text
saying: hello
moving by 3,-1
bye
```

Pada cabang `Command::Say(text)`, polanya *membongkar* data itu dan memberinya nama. Kamu hanya bisa
mencapai teks tersebut ketika nilainya benar-benar sebuah `Say`. Di banyak bahasa, kamu akan memakai
hierarki class, atau sebuah struct dengan field “jenis” ditambah field yang hanya masuk akal untuk
sebagian jenis. Di sini kompiler memastikan kamu tidak pernah membaca yang salah.

Enum juga bisa punya metode, di blok `impl`, sama seperti struct.

## Option: akhir dari null

Banyak bahasa punya sebuah nilai khusus, `null` atau `None` atau `nil`, yang diam-diam bisa dipegang
oleh variabel mana pun. Memakainya secara tidak sengaja adalah sumber crash yang terkenal. Rust
tidak punya `null`. Sebagai gantinya, pustaka standar mendefinisikan sebuah enum untuk gagasan
“mungkin ada nilai, mungkin tidak”:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` mewakili tipe apa saja. Sebuah `Option<i32>` adalah `Some(5)`, kotak yang berisi sebuah angka,
atau `None`, kotak kosong (Gambar 12). Kamu tidak perlu menulis `Option::` di depannya: `Some` dan
`None` tersedia di mana-mana.

<figure>
<img src="figures/option.svg"
alt="Gambar 12. Option adalah kotak yang mungkin kosong. Rust mewajibkan kamu menangani kedua kasus sebelum melihat isinya." />
<figcaption aria-hidden="true"><strong>Gambar 12.</strong> Option adalah kotak yang mungkin kosong.
Rust mewajibkan kamu menangani kedua kasus sebelum melihat isinya.</figcaption>
</figure>

Fungsi yang mungkin tidak menemukan jawaban mengembalikan sebuah `Option`:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Keluaran**

``` text
found 4
no even number
```

Pemanggil **harus** menangani `None`, karena `match` itu menyeluruh. Dan kamu tidak bisa memakai
`Option<i32>` seolah-olah ia sebuah `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Kata kompiler**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Hanya itu triknya. Kasus “mungkin hilang” menjadi bagian dari tipe, jadi kamu harus menanganinya
sebelum nilainya bisa dipakai. Sebuah `String` tidak pernah bisa null di Rust. Kalau sesuatu mungkin
tidak ada, tipenya berbunyi `Option<String>`, dan kompiler memastikan kamu mematuhinya.

> **Datang dari bahasa lain?.**
>
> - **JavaScript, Python, Java, C#:** di sana, variabel objek mana pun bisa berisi `null` atau
>   `None`, dan kamu baru tahu ketika program crash. Di Rust hanya sebuah `Option` yang bisa kosong,
>   dan kompiler memeriksa setiap penggunaannya.
> - **C dan C++:** bayangkan `Option<&T>` sebagai pointer yang valid atau null, dan kompiler memaksa
>   adanya pemeriksaan null.

## Jalan pintas untuk Option

Menulis `match` lengkap untuk setiap `Option` jadi panjang. Tiga jalan pintas mencakup kebanyakan
kasus.

**`if let`** menjalankan kode untuk satu pola dan mengabaikan sisanya:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Keluaran**

``` text
hello, Ada
```

**`unwrap_or`** memberi nilai bawaan kalau kotaknya kosong:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Keluaran**

``` text
best = 90
best = 0
```

**`unwrap` dan `expect`** mengeluarkan nilainya, dan **membuat program crash** kalau kotaknya
kosong. Keduanya tidak masalah untuk percobaan cepat, atau ketika kamu yakin nilainya ada. Jangan
pakai untuk nilai yang datang dari dunia luar. [Bab 9](09-errors.md) menunjukkan apa yang dipakai
sebagai gantinya.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini mencetak `stop` untuk `Red` dan `go` untuk yang lainnya. Urutkan barisnya.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Tambahkan varian `Light::Flashing` ke contoh pertama, lalu baca error-nya. Baris mana yang
>     ditunjuknya?
> 2.  Pada contoh `Command`, tambahkan varian `Shout(String)` dan lihat di berapa tempat kompiler
>     memaksamu memperbarui kode.
> 3.  Pakai `if let Some(n) = first_even(&[2, 4])` untuk mencetak `n`.
> 4.  Coba `.unwrap()` pada `first_even(&[1, 3])` dan baca pesan panic-nya.

## Buat sendiri

> **Buat sendiri.**
>
> Tulis enum `Shape` dengan varian `Circle(f64)` (jari-jari), `Rect { w: f64, h: f64 }`, dan
> `Square(f64)`. Tambahkan metode `area(&self) -> f64` yang memakai `match`. Untuk lingkaran, pakai
> `std::f64::consts::PI * r * r`.
>
> Lalu tulis `fn largest_area(shapes: &[Shape]) -> Option<f64>` yang mengembalikan luas terbesar,
> atau `None` untuk daftar kosong.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa artinya `match` itu *menyeluruh* (*exhaustive*)? Mengapa itu berguna?
> 2.  Apa beda `Some(5)` dan `None`?
> 3.  Mengapa kamu tidak bisa menjumlahkan `Option<i32>` dengan `i32`?
> 4.  Kapan kamu memilih `if let` daripada `match`?
> 5.  Apa arti `_` dalam sebuah pola?
> 6.  *Dari [Bab 6](06-structs-and-methods.md):* Apa beda `&self` dan `&mut self`?
> 7.  *Dari [Bab 5](05-borrowing.md):* Berapa banyak referensi `&mut` ke satu nilai yang boleh hidup
>     bersamaan?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-07-enums-and-match)

> **Ringkasan.**
>
> - Enum adalah nilai yang berupa salah satu dari beberapa varian, dan sebuah varian boleh membawa
>   data.
> - `match` membandingkan sebuah nilai dengan pola, dan ia harus mencakup setiap kasus.
> - `Option<T>` adalah `Some(value)` atau `None`. Rust tidak punya `null`.
> - `if let` menangani satu kasus. `unwrap_or` memberi nilai bawaan. `unwrap` crash pada `None`.
