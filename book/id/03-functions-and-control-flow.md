<!-- i18n: source=71eff349 status=draft -->

# Fungsi dan alur kendali

<div class="lede">

Sekarang kamu sudah bisa menyimpan nilai. Bab ini membahas apa yang bisa dilakukan dengan
nilai-nilai itu: mengelompokkan langkah ke dalam fungsi, membuat pilihan dengan `if`, dan mengulang
pekerjaan dengan loop. Bab ini juga mengajarkan satu gagasan yang mengejutkan kebanyakan pendatang
baru: di Rust, hampir segalanya adalah ekspresi.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara menulis fungsi dengan parameter dan nilai kembalian.
> - Perbedaan antara pernyataan (statement) dan ekspresi (expression).
> - `if`, `loop`, `while`, dan `for`.
> - Mengapa satu titik koma yang nyasar bisa merusak sebuah fungsi.

## Fungsi

Kamu sudah menulis satu fungsi: `main`. Ini yang kedua.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Keluaran**

``` text
2 + 3 = 5
```

Baca baris pertama bagian demi bagian:

- `fn add` berarti “sebuah fungsi bernama `add`”.
- `(a: i32, b: i32)` mendaftarkan *parameter*. Masing-masing punya nama dan tipe. Di sini Rust
  selalu mewajibkan kamu menulis tipenya.
- `-> i32` berarti fungsi itu *mengembalikan* sebuah `i32`.
- Isinya adalah `a + b`. Tidak ada `return` dan tidak ada titik koma. Itu disengaja, dan bagian
  berikutnya menjelaskan alasannya.

Fungsi yang tidak mengembalikan apa-apa tidak punya `->`. Kamu sudah melihatnya pada `main`.

## Pernyataan dan ekspresi

Rust punya dua jenis baris.

- Sebuah **pernyataan** (statement) melakukan sesuatu dan tidak menghasilkan nilai. `let x = 5;`
  adalah pernyataan.
- Sebuah **ekspresi** (expression) menghitung sebuah nilai. `a + b` adalah ekspresi. `5` juga.
  Pemanggilan seperti `add(2, 3)` juga.

Sebuah blok `{ ... }` juga ekspresi. Nilainya adalah nilai baris terakhirnya, **kalau baris itu
tidak punya titik koma**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Keluaran**

``` text
y is 4
```

Blok bagian dalam membuat `x`, dan baris terakhirnya `x + 1` tidak punya titik koma, jadi nilai blok
itu adalah `4`. Nilai itu masuk ke `y`. Isi sebuah fungsi adalah blok, sehingga ekspresi terakhir
tanpa titik koma adalah nilai yang dikembalikan fungsi itu. Inilah sebabnya `a + b` berhasil di
atas.

### Jebakan titik koma

Menambahkan titik koma mengubah ekspresi menjadi pernyataan, dan pernyataan tidak punya nilai.

> **Tebak dulu.**
>
> Versi `add_one` ini punya titik koma setelah `x + 1`. Apakah bisa dikompilasi? Apa yang akan
> dikatakan kompiler?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Kata kompiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

Fungsi itu berjanji mengembalikan `i32` tetapi mengembalikan `()`, yaitu nama Rust untuk “tidak ada
apa-apa”. Kompiler menunjuk titik koma itu dan menyuruhmu menghapusnya. Ini salah satu error yang
paling sering dialami pemula, dan sekarang kamu mengenalinya sekilas.

Kamu juga bisa keluar dari fungsi lebih awal dengan `return`. Pakai itu kalau kamu ingin berhenti di
tengah jalan:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Keluaran**

``` text
negative
zero
positive
```

Abaikan `&'static str` untuk sekarang: itu adalah tipe teks yang ditulis di antara tanda kutip dalam
kode. Kamu akan mengenalnya dengan benar di dua bab berikutnya.

## Membuat pilihan dengan if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Keluaran**

``` text
mild
```

Dua aturan berbeda dari banyak bahasa:

1.  Kamu tidak perlu tanda kurung di sekitar kondisinya.
2.  Kondisinya harus berupa `bool`. Rust tidak akan memperlakukan angka sebagai benar atau salah.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Kata kompiler**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Karena `if` adalah ekspresi, ia bisa menghasilkan nilai. Setiap cabangnya harus bertipe sama:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Keluaran**

``` text
7 is odd
```

Tanda `%` memberi sisa pembagian. Sebuah `if` yang menghasilkan nilai mengerjakan tugas operator
ternary `? :` di bahasa lain. Ia hanyalah `if` biasa.

## Mengulang pekerjaan

Rust punya tiga loop.

**`loop`** mengulang selamanya, sampai kamu memakai `break`. Kamu bisa memberi `break` sebuah nilai,
dan loop itu pun menjadi ekspresi.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Keluaran**

``` text
result is 40
```

`count += 1` adalah singkatan dari `count = count + 1`.

**`while`** mengulang selama sebuah kondisi benar.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Keluaran**

``` text
3...
2...
1...
liftoff
```

**`for`** menelusuri item-item dari sesuatu. Inilah loop yang paling sering kamu pakai.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Keluaran**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` adalah sebuah *rentang* (range): mulai dari 1 dan berhenti **sebelum** 4. `1..=3` menyertakan
angka terakhir. `.rev()` berjalan mundur. Saat kamu menelusuri item-itemnya langsung, seperti pada
`for name in names`, tidak ada indeks yang bisa salah.

`continue` melewati sisa putaran ini dan lanjut ke putaran berikutnya. `break` keluar dari loop.

## Menggabungkan semuanya

Program ini mencetak sebuah angka, atau sebuah kata untuk angka yang habis dibagi 3 atau 5. Program
ini memakai fungsi, loop, dan rangkaian `if`.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Keluaran**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

Fungsi itu mengembalikan sebuah `String`, yaitu potongan teks yang dimiliki dan bisa dibuat saat
program berjalan. (`String::from("fizz")` membuatnya dari literal yang diberi tanda kutip.) Kita
akan menjelaskan mengapa ada dua jenis teks di [Bab 4](04-ownership.md). Untuk sekarang, perhatikan
bahwa setiap cabang `if` mengembalikan sebuah `String`, dan tidak ada satu pun yang diakhiri titik
koma.

## Komentar

Apa pun setelah `//` diabaikan oleh kompiler. Pakai komentar untuk menjelaskan **mengapa**, bukan
apa.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Keluaran**

``` text
90
```

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Baris-baris ini membentuk program yang mencetak `3`, `2`, `1`, lalu `go!`. Susun dalam urutan yang
> benar.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Pada program fizzbuzz, ubah loop-nya menjadi `1..=30`.
> 2.  Buat `label` juga mengembalikan `"bang"` untuk angka yang habis dibagi 7.
> 3.  Taruh titik koma setelah ekspresi terakhir `label`, lalu baca error-nya.
> 4.  Tulis loop `for` yang mencetak bilangan genap dari 2 sampai 10. Pakai `.step_by(2)`:
>     `for i in (2..=10).step_by(2)`.

## Buat sendiri

> **Buat sendiri.**
>
> Tulis fungsi `fn is_leap(year: u32) -> bool`. Sebuah tahun adalah tahun kabisat kalau habis dibagi
> 4, kecuali tahun yang habis dibagi 100, tetapi tahun itu tetap kabisat kalau juga habis dibagi
> 400. Lalu cetak apakah setiap tahun dari 1896 sampai 1912 adalah tahun kabisat.
>
> Petunjuk: kamu bisa menggabungkan kondisi dengan `&&` (dan), `||` (atau), dan `!` (bukan).

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Sebuah fungsi berakhir dengan `a * b;`, dengan titik koma, dan punya `-> i32`. Apa kata
>     kompiler, dan apa perbaikannya?
> 2.  Berapa nilai blok ini? `{ let a = 2; a + 1 }`
> 3.  Apakah `for i in 1..5` menyertakan 5?
> 4.  Mengapa Rust menolak `if 1 { ... }`?
> 5.  *Dari [Bab 2](02-values-and-variables.md):* Apa yang dilakukan `let x = 5;` yang diikuti
>     `let x = "five";`, dan mengapa itu berhasil?
> 6.  *Dari [Bab 2](02-values-and-variables.md):* Bagaimana cara membuat variabel yang bisa kamu
>     ubah?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-03-functions-and-control-flow)

> **Ringkasan.**
>
> - Sebuah fungsi mendaftarkan parameter bertipe dan `->` tipe kembalian. Ekspresi terakhir, tanpa
>   titik koma, adalah nilainya.
> - Titik koma mengubah ekspresi menjadi pernyataan yang tidak punya nilai.
> - Kondisi `if` harus `bool`, dan `if` sendiri bisa menghasilkan nilai.
> - `loop`, `while`, dan `for` mengulang pekerjaan. `for` pada sebuah rentang adalah pilihan yang
>   biasa.
