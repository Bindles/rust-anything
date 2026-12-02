<!-- i18n: source=35654892 status=draft -->

# Trait dan generik, pelan-pelan

<div class="lede">

Sampai sekarang setiap fungsi bekerja dengan satu tipe tertentu. Sering kali kamu ingin kode yang
sama bekerja untuk banyak tipe: mencari yang terbesar dari daftar apa pun yang bisa dibandingkan,
atau mencetak apa pun yang bisa menyebutkan namanya. Generik dan trait adalah cara Rust
melakukannya. Di sini kita hanya mengambil langkah pertama yang ringan.

</div>

> **Yang akan kamu pelajari.**
>
> - Apa itu fungsi generik, dan apa arti `T`.
> - Apa itu trait, dan cara mengimplementasikannya untuk tipe buatanmu sendiri.
> - Cara mengatakan “tipe apa pun yang bisa melakukan ini” dengan batasan trait (trait bound).
> - Trait yang akan kamu pakai sepanjang waktu: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Apa maksud kompiler ketika ia menyebut *masa hidup (lifetime)*, dan apa yang perlu kamu lakukan
>   untuk sementara ini.

## Kamu sudah memakai generik

Lihat ke belakang: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. Bagian di dalam tanda kurung
sudut adalah sebuah *parameter tipe*. `Vec<T>` adalah satu definisi yang berlaku untuk `T` apa pun.
Itulah tipe **generik**.

Kamu juga bisa menulis fungsi generik. Mulai dengan fungsi yang mencari angka terbesar dalam sebuah
daftar, khusus untuk `i32`:

**src/main.rs**

``` rust
fn largest_i32(list: &[i32]) -> &i32 {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest_i32(&[3, 9, 4]));
}
```

**Keluaran**

``` text
9
```

Supaya fungsi ini bekerja untuk semua tipe, ganti `i32` dengan parameter tipe `T`:

> **Tebak dulu.**
>
> Kita mengganti `i32` menjadi `T` dan tidak mengubah apa pun lagi. Apakah kodenya akan dikompilasi?
> Apa yang bisa salah ketika membandingkan dua nilai dari tipe yang tidak diketahui?

**src/main.rs**

``` rust
fn largest<T>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
}
```

**Kata kompiler**

``` text
error[E0369]: binary operation `>` cannot be applied to type `&T`
 --> src/main.rs:4:17
  |
4 |         if item > best {
  |            ---- ^ ---- &T
  |            |
  |            &T
  |
help: consider restricting type parameter `T` with trait `PartialOrd`
  |
1 | fn largest<T: std::cmp::PartialOrd>(list: &[T]) -> &T {
  |             ++++++++++++++++++++++
```

`T` bisa berupa tipe *apa pun*, dan tidak semua tipe bisa dibandingkan dengan `>`. Tipe yang berarti
“apa saja” tidak bisa melakukan apa-apa, sampai kamu menyebutkan apa yang harus bisa dilakukannya.
Baris bantuan dari kompiler menunjukkan caranya dengan tepat: **batasi `T` dengan sebuah trait**.

**src/main.rs**

``` rust
fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut best = &list[0];
    for item in list {
        if item > best {
            best = item;
        }
    }
    best
}

fn main() {
    println!("{}", largest(&[3, 9, 4]));
    println!("{}", largest(&[1.5, 0.2]));
    println!("{}", largest(&["pear", "apple", "zebra"]));
}
```

**Keluaran**

``` text
9
1.5
zebra
```

Sekarang satu fungsi bekerja untuk bilangan bulat, float, dan teks. `T: PartialOrd` dibaca “tipe `T`
apa pun yang bisa dibandingkan urutannya”. Syarat itu disebut **batasan trait (trait bound)**.

## Trait: perilaku yang dipakai bersama

Sebuah **trait** adalah daftar hal yang bisa dilakukan sebuah tipe. Ia adalah janji: *tipe apa pun
yang mengimplementasikan trait ini punya metode-metode ini.* Kalau kamu mengenal interface dari
Java, C#, atau TypeScript, trait sangat mirip dengannya.

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

fn main() {
    let dog = Dog;
    let cat = Cat { name: String::from("Tom") };
    println!("{}", dog.speak());
    println!("{}", cat.speak());
}
```

**Keluaran**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` mendaftarkan signature metodenya. `impl Speak for Dog { ... }` berkata “`Dog`
menepati janji itu” dan memberikan isinya. Sebuah tipe bisa mengimplementasikan banyak trait.

Sekarang tulis fungsi yang menerima tipe **apa pun** yang mengimplementasikan `Speak`:

**src/main.rs**

``` rust
trait Speak {
    fn speak(&self) -> String;
}

struct Dog;
struct Robot;

impl Speak for Dog {
    fn speak(&self) -> String {
        String::from("Woof!")
    }
}

impl Speak for Robot {
    fn speak(&self) -> String {
        String::from("Beep.")
    }
}

fn announce(animal: &impl Speak) {
    println!("Listen: {}", animal.speak());
}

fn announce_twice<T: Speak>(animal: &T) {
    println!("{} {}", animal.speak(), animal.speak());
}

fn main() {
    announce(&Dog);
    announce(&Robot);
    announce_twice(&Robot);
}
```

**Keluaran**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` dan `<T: Speak>` berarti hal yang sama. Yang pertama lebih singkat, dan yang kedua
lebih fleksibel. Rust mengubah masing-masing menjadi kode mesin khusus untuk setiap tipe yang
benar-benar kamu pakai, sehingga tidak ada pencarian saat program berjalan, dan kecepatannya sama
dengan fungsi yang kamu tulis sendiri dengan tangan untuk tiap tipe. Harganya dibayar saat build:
lebih banyak kode yang harus dikompilasi dan program yang lebih besar. (Rust juga punya cara untuk
memutuskan saat program berjalan. Itu untuk nanti.)

Sebuah trait boleh punya metode *bawaan*, yang bisa dipakai tipe apa adanya atau diganti:

**src/main.rs**

``` rust
trait Greet {
    fn name(&self) -> String;

    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

struct Person(String);

impl Greet for Person {
    fn name(&self) -> String {
        self.0.clone()
    }
}

fn main() {
    println!("{}", Person(String::from("Ada")).greet());
}
```

**Keluaran**

``` text
Hello, Ada!
```

## Trait yang kamu pakai setiap hari

Pustaka standar mendefinisikan banyak trait. Beberapa di antaranya muncul di hampir setiap program.

| Trait        | Yang kamu dapat                                                | Cara mendapatkannya                |
|--------------|----------------------------------------------------------------|------------------------------------|
| `Debug`      | Mencetak dengan `{:?}`                                         | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                     | `#[derive(Clone)]`                 |
| `Copy`       | Disalin, bukan dipindahkan (tipe kecil yang hanya di tumpukan) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` dan `!=`                                                  | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>`, dan seterusnya                                       | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | Mencetak dengan `{}`                                           | Kamu menulisnya sendiri            |

`derive` meminta kompiler menuliskan implementasinya untukmu. Ini sebuah tipe dengan beberapa trait
hasil derive:

**src/main.rs**

``` rust
#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let a = Point { x: 1, y: 2 };
    let b = a;
    println!("{:?} {:?}", a, b);
    println!("equal? {}", a == b);
    println!("moved? no: Point is Copy, so a is still usable: {}", a.x);
}
```

**Keluaran**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Karena `Point` adalah `Copy`, `let b = a;` menyalin dan tidak memindahkan (bandingkan dengan [Bab
4](04-ownership.md)).

`Display` tidak bisa diturunkan lewat `derive`, karena hanya kamu yang tahu seperti apa tipemu
seharusnya tampil. Tanpa itu, `println!("{}", p)` adalah error:

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
}
```

**Kata kompiler**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Jadi tulis sendiri:

**src/main.rs**

``` rust
use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

fn main() {
    let p = Point { x: 1, y: 2 };
    println!("{}", p);
    println!("{}", p.to_string());
}
```

**Keluaran**

``` text
(1, 2)
(1, 2)
```

Bentuk `fmt` selalu sama: kamu menulis ke `f` dengan `write!`. Sebagai bonus, tipe apa pun yang
mengimplementasikan `Display` otomatis mendapat `.to_string()`.

> **Datang dari bahasa lain?.**
>
> - **Java, C#, TypeScript:** trait mirip interface. Bedanya: sebuah tipe mendapat trait lewat blok
>   `impl` yang terpisah, dan kamu bisa mengimplementasikan trait buatanmu sendiri untuk tipe dari
>   pustaka standar.
> - **Python:** trait mirip protocol atau abstract base class. `Display` adalah `__str__`, `Debug`
>   adalah `__repr__`, `PartialEq` adalah `__eq__`.
> - **C++:** generik mirip template, dengan satu perbedaan: batasan trait diperiksa ketika fungsi
>   ditulis, bukan di setiap penggunaan, sehingga pesan error-nya pendek. (Concept di C++20
>   melakukan hal yang mirip.)
> - **Go:** mirip interface, tetapi sebuah tipe menyatakan secara eksplisit trait mana yang
>   diimplementasikannya.

## Sekilas tentang masa hidup

Tidak lama lagi kamu akan bertemu error tentang *masa hidup*. Lebih baik melihatnya di sini, dengan
penjelasan yang tenang, daripada bertemu dengannya nanti dengan terburu-buru.

> **Untuk nanti.**
>
> Masa hidup adalah topik yang lebih besar, dan buku ini tidak membutuhkan lebih dari halaman ini.
> Sebagai pemula, kamu jarang akan menuliskannya.

Ini fungsi yang mengembalikan string yang lebih panjang dari dua string:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Kata kompiler**

``` text
error[E0106]: missing lifetime specifier
 --> src/main.rs:1:33
  |
1 | fn longest(a: &str, b: &str) -> &str {
  |               ----     ----     ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say whether it is borrowed from `a` or `b`
help: consider introducing a named lifetime parameter
  |
1 | fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
  |           ++++     ++          ++          ++
```

Fungsi ini mengembalikan sebuah referensi. Sebuah referensi harus menunjuk ke sesuatu yang hidup
cukup lama ([Bab 5](05-borrowing.md)). Kompiler perlu tahu: apakah jawabannya meminjam dari `a`,
atau dari `b`? Kamu memberi tahu kompiler dengan sebuah **nama masa hidup**, yang ditulis `'a`.
Artinya: “hasilnya tidak hidup lebih lama daripada masukan yang menjadi asalnya.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Keluaran**

``` text
hello
```

Masa hidup adalah berapa lama sebuah referensi tetap valid, dan `'a` hanyalah namanya. Di dalam
signature, ia adalah label yang menghubungkan referensi yang masuk dengan referensi yang keluar. Ia
tidak mengubah berapa lama apa pun hidup. Ia hanya memberi tahu kompiler bagaimana semuanya
berhubungan, supaya kompiler bisa memeriksa kodemu. Ketika kompiler memintanya, tambahkan label yang
disarankannya, seperti di atas. Kalau sebuah fungsi punya tepat satu referensi di antara masukannya
(atau berupa metode yang menerima `&self`), kompiler mengisi label itu untukmu. Itu sebabnya
`first_word(s: &str) -> &str` di [Bab 5](05-borrowing.md) bisa dikompilasi tanpa label.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini mendefinisikan sebuah trait `Area`, mengimplementasikannya untuk `Square`, dan
> mencetak sebuah luas. Urutkan barisnya.
>
> ``` text
>     println!("{}", s.area());
> }
> impl Area for Square {
>     fn area(&self) -> u32;
> struct Square(u32);
> fn main() {
>     }
>         self.0 * self.0
> trait Area {
>     let s = Square(4);
> }
>     fn area(&self) -> u32 {
> }
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Tambahkan tipe ketiga yang mengimplementasikan `Speak` dan panggil `announce` padanya.
> 2.  Tambahkan `#[derive(Debug)]` pada `Robot` dan cetak dengan `{:?}`.
> 3.  Ubah `Point` supaya `a == b` bernilai false, lalu turunkan `PartialOrd` dengan `derive` dan
>     coba `a < b`.
> 4.  Di `longest`, hapus `<'a>` dan baca lagi error-nya. Apa yang dikatakan `help:` sekarang?

## Buat sendiri

> **Buat sendiri.**
>
> Tulis sebuah trait `Shape` dengan metode `fn area(&self) -> f64` dan metode
> `fn name(&self) -> String`. Implementasikan untuk `Circle { radius: f64 }` dan
> `Rect { w: f64, h: f64 }`. Tulis fungsi generik `fn describe<T: Shape>(shape: &T) -> String` yang
> mengembalikan teks seperti `circle: 78.5`.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa yang diwakili `T` dalam `fn largest<T: PartialOrd>`? Apa yang ditambahkan oleh
>     `: PartialOrd`?
> 2.  Apa itu trait, dalam satu kalimat?
> 3.  Apa beda antara `Debug` dan `Display`? Mana yang bisa diturunkan dengan `derive`?
> 4.  Apa yang berubah pada sebuah struct dengan `#[derive(Clone, Copy)]`?
> 5.  Apa yang diberitahukan masa hidup seperti `'a` kepada kompiler?
> 6.  *Dari [Bab 7](07-enums-and-match.md):* Apa itu `Option<T>`?
> 7.  *Dari [Bab 4](04-ownership.md):* Apa beda antara memindahkan dan menyalin?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-10-traits-and-generics)

> **Ringkasan.**
>
> - Fungsi atau tipe generik memakai parameter tipe, seperti `T`, untuk bekerja dengan banyak tipe.
> - Trait adalah sekumpulan metode yang dijanjikan oleh sebuah tipe. `impl Trait for Type` menepati
>   janji itu.
> - Batasan trait (`T: Speak` atau `&impl Speak`) menyatakan apa yang harus bisa dilakukan sebuah
>   tipe generik.
> - `derive` menuliskan trait yang umum untukmu. `Display` kamu tulis sendiri.
> - Label masa hidup seperti `'a` menghubungkan referensi yang masuk dengan referensi yang keluar.
