<!-- i18n: source=c739cd00 status=draft -->

# Struct dan metode

<div class="lede">

Angka dan teks saja tidak cukup untuk kebanyakan program. Rekening bank punya pemilik dan saldo.
Buku punya judul dan jumlah halaman. Sebuah *struct* memungkinkan kamu mengelompokkan nilai-nilai
yang saling berkaitan di bawah satu nama, lalu memberinya perilaku.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara mendefinisikan struct dan membuat nilai darinya.
> - Cara mencetak struct untuk debugging.
> - Cara menambahkan metode dan fungsi terasosiasi dengan `impl`.
> - Hubungan `&self`, `&mut self`, dan `self` dengan kepemilikan dan peminjaman.

## Mengelompokkan data dalam struct

**Struct** adalah tipe yang kamu rancang sendiri. Kamu mendaftar **field**-nya, masing-masing dengan
nama dan tipe.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let book = Book {
        title: String::from("The Rust Programming Language"),
        pages: 560,
        finished: false,
    };

    println!("{} has {} pages", book.title, book.pages);
    println!("finished? {}", book.finished);
}
```

**Keluaran**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Kamu membuat sebuah nilai dengan menulis nama struct lalu memberi nilai untuk setiap field, dalam
urutan apa saja. Kamu mengakses sebuah field dengan tanda titik.

Untuk mengubah sebuah field, seluruh variabelnya harus `mut`. Rust tidak membiarkan kamu menandai
satu per satu field sebagai bisa diubah.

**src/main.rs**

``` rust
struct Book {
    title: String,
    pages: u32,
    finished: bool,
}

fn main() {
    let mut book = Book {
        title: String::from("Dune"),
        pages: 412,
        finished: false,
    };
    book.finished = true;
    println!("{} ({} pages) finished: {}", book.title, book.pages, book.finished);
}
```

**Keluaran**

``` text
Dune (412 pages) finished: true
```

Kalau sebuah variabel punya nama yang sama dengan sebuah field, kamu boleh menulis namanya sekali
saja. Ini disebut singkatan inisialisasi field (*field init shorthand*):

**src/main.rs**

``` rust
struct Point {
    x: i32,
    y: i32,
}

fn make_point(x: i32, y: i32) -> Point {
    Point { x, y }
}

fn main() {
    let p = make_point(3, 4);
    println!("({}, {})", p.x, p.y);
}
```

**Keluaran**

``` text
(3, 4)
```

### Struct memiliki field-nya

Sebuah struct *memiliki* nilai-nilai di dalamnya. `Book` di atas memiliki string di field `title`.
Ketika `Book` dibuang, field `title` ikut dibuang. Semua aturan dari [Bab 4](04-ownership.md)
berlaku: memindahkan sebuah struct berarti memindahkan semua isinya, dan sebuah struct hanya bertipe
`Copy` kalau kamu memintanya dan setiap field-nya `Copy`.

## Mencetak struct

Kalau kamu mencoba `println!("{}", book)`, kode itu tidak akan dikompilasi, karena Rust tidak tahu
seperti apa kamu ingin `Book` ditampilkan. Untuk debugging, tambahkan satu baris di atas struct:
`#[derive(Debug)]`. Baris itu meminta kompiler menuliskan kodenya untukmu. Lalu pakai `{:?}`, atau
`{:#?}` untuk tampilan yang terbagi ke banyak baris.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Book {
    title: String,
    pages: u32,
}

fn main() {
    let book = Book {
        title: String::from("Dune"),
        pages: 412,
    };
    println!("{:?}", book);
    println!("{:#?}", book);
    println!("{} / {}", book.title, book.pages);
}
```

**Keluaran**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Metode

**Metode** adalah fungsi yang menjadi milik sebuah struct. Kamu menulis metode di dalam blok `impl`
(singkatan dari *implementation*, implementasi). Parameter pertama sebuah metode selalu `self`, yang
mewakili nilai tempat metode itu dipanggil.

> **Tebak dulu.**
>
> Kode ini punya metode bernama `area`. Sebelum menjalankannya, tebak apa yang dicetaknya.
> Perhatikan tiga cara `self` ditulis. Menurutmu, apa arti masing-masing?

**src/main.rs**

``` rust
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }

    fn grow(&mut self, amount: u32) {
        self.width += amount;
        self.height += amount;
    }
}

fn main() {
    let mut big = Rectangle { width: 30, height: 50 };
    let small = Rectangle { width: 10, height: 40 };

    println!("area = {}", big.area());
    println!("can hold small? {}", big.can_hold(&small));

    big.grow(5);
    println!("after grow: {} x {}", big.width, big.height);
}
```

**Keluaran**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Kamu memanggil metode dengan tanda titik: `big.area()`. Rust memberikan `big` sebagai `self`
untukmu. Tiga bentuk `self` adalah aturan kepemilikan dalam wujud baru:

| Ditulis     | Artinya                                           | Bab |
|-------------|---------------------------------------------------|-----|
| `&self`     | Meminjam nilai untuk **membacanya**.              | 5   |
| `&mut self` | Meminjam nilai untuk **mengubahnya**.             | 5   |
| `self`      | **Mengambil** nilai itu. Pemanggil kehilangannya. | 4   |

Kebanyakan metode memakai `&self`. Pakai `&mut self` ketika metode mengubah nilai, dan `self` hanya
sesekali: misalnya ketika sebuah metode mengubah sebuah nilai menjadi sesuatu yang lain.

## Fungsi terasosiasi

Fungsi di dalam blok `impl` yang **tidak** punya `self` disebut *fungsi terasosiasi*. Kamu
memanggilnya dengan `::` dan nama tipenya. Contoh yang paling umum adalah fungsi yang membuat sebuah
nilai, yang biasanya bernama `new`. Kamu sudah memakai satu: `String::from`.

**src/main.rs**

``` rust
#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn new(width: u32, height: u32) -> Rectangle {
        Rectangle { width, height }
    }

    fn square(size: u32) -> Rectangle {
        Rectangle::new(size, size)
    }
}

fn main() {
    let r = Rectangle::new(3, 4);
    let s = Rectangle::square(5);
    println!("{:?} {:?}", r, s);
    println!("{} x {}", r.width, s.height);
}
```

**Keluaran**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Kamu boleh punya blok `impl` sebanyak yang kamu mau. Blok-blok itu berguna untuk mengelompokkan
fungsi yang saling berkaitan.

> **Datang dari bahasa lain?.**
>
> - **Python:** `&self` mirip `self`, tetapi Rust menandai apakah sebuah metode membaca, mengubah,
>   atau menghabiskan nilainya. Tidak ada `__init__`: struct dibuat dengan field-field-nya, dan
>   `new` hanya kebiasaan.
> - **JavaScript dan Java:** Rust tidak punya class dan tidak punya pewarisan. Struct menyimpan
>   data, dan `impl` menambahkan metode. Untuk berbagi perilaku antartipe, kamu akan memakai *trait*
>   di [Bab 10](10-traits-and-generics.md).
> - **C dan C++:** struct mirip struct di C, dan `impl` mirip fungsi anggota. Tidak ada pointer
>   tersembunyi: `&self` ditulis secara eksplisit.

## Tuple struct

Sebuah struct juga bisa punya field tanpa nama. Ini berguna ketika nama untuk keseluruhannya
bermanfaat, tetapi nama untuk bagian-bagiannya tidak.

**src/main.rs**

``` rust
struct Meters(f64);
struct Rgb(u8, u8, u8);

fn main() {
    let length = Meters(2.5);
    let orange = Rgb(255, 165, 0);
    println!("{} m", length.0);
    println!("rgb({}, {}, {})", orange.0, orange.1, orange.2);
}
```

**Keluaran**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` dan `f64` biasa adalah tipe yang berbeda, jadi kamu tidak bisa memberikan angka mentah di
tempat yang menuntut sebuah jarak.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini mendefinisikan `Counter` dengan metode `increment`, lalu memakainya. Urutkan barisnya.
>
> ``` text
>     c.increment();
>     println!("{}", c.count);
>     }
> struct Counter {
>         self.count += 1;
> }
> impl Counter {
> }
>     fn increment(&mut self) {
>     let mut c = Counter { count: 0 };
> fn main() {
>     count: u32,
> }
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Tambahkan `#[derive(Debug)]` ke `Book` dan cetak dengan `{:#?}`.
> 2.  Tambahkan metode `fn is_long(&self) -> bool` ke `Book` yang mengembalikan `true` untuk halaman
>     di atas 500.
> 3.  Ubah `grow` supaya memakai `&self`, bukan `&mut self`, lalu baca error-nya.
> 4.  Tambahkan `fn finish(&mut self)` ke `Book`, yang mengisi `finished` dengan `true`.

## Buat sendiri

> **Buat sendiri.**
>
> Buat struct `BankAccount` dengan `owner: String` dan `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` dimulai dari `0`. (Pakai `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` menambah saldo.
> - `withdraw(&mut self, amount: i64) -> bool` mengurangi saldo dan mengembalikan `true` hanya kalau
>   uangnya cukup. Kalau tidak, metode ini tidak mengubah apa pun dan mengembalikan `false`.
> - `describe(&self) -> String` mengembalikan teks seperti `Ada: 80`. (Pakai
>   `format!("{}: {}", ...)`, yang bekerja seperti `println!` tetapi mengembalikan sebuah `String`.)
>
> Buat sebuah rekening, lakukan beberapa setoran dan satu penarikan yang gagal, lalu cetak hasilnya.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa beda metode dan fungsi terasosiasi?
> 2.  Apa saja tiga bentuk parameter pertama, dan apa arti masing-masing bagi kepemilikan?
> 3.  Apa yang kamu tambahkan di atas sebuah struct supaya `{:?}` bisa dipakai?
> 4.  Bisakah kamu membuat hanya satu field sebuah struct menjadi bisa diubah?
> 5.  *Dari [Bab 5](05-borrowing.md):* Mengapa kamu tidak bisa memanggil `big.grow(5)` kalau `big`
>     dibuat dengan `let` biasa?
> 6.  *Dari [Bab 4](04-ownership.md):* Kalau sebuah fungsi menerima `book: Book` sebagai nilai, apa
>     yang terjadi pada variabel kamu?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-06-structs-and-methods)

> **Ringkasan.**
>
> - Sebuah struct mengelompokkan field bernama menjadi satu tipe. Struct memiliki apa yang ada di
>   dalamnya.
> - `#[derive(Debug)]` memungkinkan kamu mencetaknya dengan `{:?}` dan `{:#?}`.
> - Metode berada di blok `impl`. `&self` membaca, `&mut self` mengubah, `self` menghabiskan.
> - Fungsi tanpa `self`, seperti `new`, dipanggil dengan `::`.
