<!-- i18n: source=a09ed981 status=draft -->

# Koleksi: Vec, String, dan HashMap

<div class="lede">

Array punya ukuran tetap. Program sungguhan butuh daftar yang bisa bertambah, teks yang berubah, dan
pencarian berdasarkan nama. Pustaka standar memberimu tiga koleksi untuk itu, dan ketiganya mencakup
sebagian besar kebutuhan pemula.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara memakai `Vec<T>`, daftar yang bisa bertambah.
> - Cara kerja `String` yang sebenarnya, dan mengapa kamu tidak bisa mengindeksnya dengan angka.
> - Cara memakai `HashMap<K, V>` untuk mencari sesuatu berdasarkan kunci.
> - Cara kepemilikan dan peminjaman berlaku untuk nilai di dalam koleksi.

## Vec: daftar yang bisa bertambah

Sebuah `Vec<T>` (sebut saja “vector”) menyimpan nilai dalam jumlah berapa pun dengan satu tipe `T`,
satu demi satu. Nilai-nilainya berada di heap, jadi daftar itu bisa bertambah selagi program
berjalan.

**src/main.rs**

``` rust
fn main() {
    let mut scores: Vec<u32> = Vec::new();
    scores.push(90);
    scores.push(75);
    scores.push(82);

    let more = vec![60, 99];

    println!("{:?}", scores);
    println!("first = {}, count = {}", scores[0], scores.len());
    println!("{:?}", more);
}
```

**Keluaran**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` membuat daftar kosong, dan `push` menambahkan ke bagian akhir. Makro `vec![...]`
membuat daftar dengan nilai awal. Kamu membaca sebuah item dengan `scores[0]`, dihitung dari nol.

### Ketika indeksnya salah

> **Tebak dulu.**
>
> Apa yang terjadi kalau kamu meminta item yang tidak ada, seperti `v[99]` pada daftar berisi tiga
> item?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Kata program**

``` text
index out of bounds: the len is 3 but the index is 99
```

Program berhenti dengan sebuah *panic*. Itu cara gagal yang aman: program diakhiri dengan sebuah
pesan, bukan membaca memori yang bukan milikmu, seperti yang bisa terjadi di C. Kalau item yang
tidak ada itu hal biasa dan bukan bug, pakai `get`, yang mengembalikan sebuah `Option`:

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];

    match v.get(99) {
        Some(n) => println!("found {n}"),
        None => println!("no item at 99"),
    }

    println!("{:?}", v.get(1));
}
```

**Keluaran**

``` text
no item at 99
Some(2)
```

### Menelusuri sebuah Vec

Pakai `for`. Pinjam daftarnya dengan `&` untuk membaca, atau dengan `&mut` untuk mengubah setiap
item. Kalau kamu menulis `for x in v` tanpa meminjam, loop itu **mengambil** daftarnya, karena `for`
memindahkan apa yang ditelusurinya.

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];

    for x in &v {
        println!("read {x}");
    }

    for x in &mut v {
        *x *= 10;
    }

    println!("{:?}", v);
}
```

**Keluaran**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

Pada loop kedua, `x` bertipe `&mut i32`: sebuah referensi ke item. Tanda `*` di `*x *= 10` berarti
“apa yang ditunjuk `x`”. Kamu membutuhkannya untuk mengubah angkanya sendiri.

Di sini kamu juga bertemu dengan aturan dari [Bab 5](05-borrowing.md). Kamu tidak bisa memanggil
`push` pada `v` selagi sebuah loop membacanya. Loop itu memegang referensi `&`, jadi penulis harus
menunggu.

### Cara sebuah Vec bertambah

Sebuah `Vec` menyimpan ruang cadangan, sehingga kebanyakan `push` tidak butuh memori baru. *Panjang*
(*length*) adalah jumlah item yang dipegangnya. *Kapasitas* (*capacity*) adalah jumlah item yang
muat. Ketika sudah penuh, ia meminta blok yang lebih besar, biasanya dua kali lipat, dan memindahkan
item-itemnya ke sana. Kami sudah mengukurnya (Gambar 13). Kamu tidak perlu mengatur ini. Tetapi ada
gunanya mengetahuinya, karena ini menjelaskan mengapa `push` di [Bab 5](05-borrowing.md) bisa
membuat sebuah referensi tidak valid.

**src/main.rs**

``` rust
fn main() {
    let mut v: Vec<i32> = Vec::new();
    let mut last = usize::MAX;
    for i in 0..=100 {
        if v.capacity() != last {
            println!("capacity {} at length {}", v.capacity(), v.len());
            last = v.capacity();
        }
        v.push(i);
    }
}
```

**Keluaran**

``` text
capacity 0 at length 0
capacity 4 at length 1
capacity 8 at length 5
capacity 16 at length 9
capacity 32 at length 17
capacity 64 at length 33
capacity 128 at length 65
```

<figure>
<img src="figures/vec-capacity.svg"
alt="Gambar 13. Kapasitas sebuah Vec&lt;i32&gt; ketika 100 nilai ditambahkan dengan push. Angka persisnya adalah detail implementasi dan bisa berubah di versi Rust lain." />
<figcaption aria-hidden="true"><strong>Gambar 13.</strong> Kapasitas sebuah
<code>Vec&lt;i32&gt;</code> ketika 100 nilai ditambahkan dengan <code>push</code>. Angka persisnya
adalah detail implementasi dan bisa berubah di versi Rust lain.</figcaption>
</figure>

## String: teks yang bisa bertambah

Sebuah `String` adalah `Vec` berisi byte yang dipastikan sebagai teks yang valid. Karena itulah
keduanya berperilaku mirip. Kamu membuatnya, menambahkan isinya, dan menggabungkan string:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::new();
    s.push_str("hello");
    s.push(' ');
    s.push_str("world");
    println!("{s}");

    let a = String::from("tic");
    let b = String::from("tac");
    let joined = a + "-" + &b;
    println!("{joined}");

    let name = "Ada";
    let msg = format!("{name} wrote {} programs", 3);
    println!("{msg}");
}
```

**Keluaran**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Perhatikan `a + "-" + &b`. Operator `+` mengambil `a` sebagai nilai, jadi `a` dipindahkan dan tidak
bisa dipakai lagi. Sisi kanannya adalah teks pinjaman. Makro `format!` adalah cara yang mudah: ia
bekerja seperti `println!` dan mengembalikan sebuah `String` baru, tanpa memindahkan apa pun.

### Mengapa String tidak bisa diindeks

Kamu mungkin pernah mencoba `s[0]` di bahasa lain. Rust menolaknya.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Kata kompiler**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

Alasannya adalah Unicode. Teks disimpan sebagai UTF-8, yang satu karakternya bisa memakai satu
sampai empat byte. Byte ke-0 mungkin hanya setengah dari sebuah karakter. Hitung byte dan karakter
dari `"héllo"`:

**src/main.rs**

``` rust
fn main() {
    let s = "héllo";
    println!("bytes = {}, chars = {}", s.len(), s.chars().count());

    for c in "añb".chars() {
        println!("{c}");
    }
}
```

**Keluaran**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` menghitung **byte**. `é` memakai dua. Pakai `.chars()` untuk menelusuri karakter (huruf
beraksen yang ditulis dalam dua bagian dihitung sebagai dua), dan iris dengan sebuah rentang
(`&s[0..2]`) hanya kalau kamu yakin dengan posisi byte-nya. Irisan yang memotong sebuah karakter
menjadi dua akan membuat program panic. Sikap ketat ini mencegah sekelompok besar bug teks.

## HashMap: mencari berdasarkan kunci

Sebuah `HashMap<K, V>` menyimpan pasangan: kunci bertipe `K` dan nilai bertipe `V`. Kamu meminta
sebuah nilai dengan kuncinya, dan nilai itu ditemukan dengan cepat. Inilah yang di bahasa lain
disebut dictionary, map, atau object.

`HashMap` tidak ada di prelude, jadi bawa masuk dengan `use`:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let mut ages = HashMap::new();
    ages.insert(String::from("Ada"), 36);
    ages.insert(String::from("Grace"), 45);

    println!("{:?}", ages.get("Ada"));
    println!("{:?}", ages.get("Linus"));
    println!("{}", ages.len());

    ages.insert(String::from("Ada"), 37);
    println!("{:?}", ages.get("Ada"));
}
```

**Keluaran**

``` text
Some(36)
None
2
Some(37)
```

`get` mengembalikan sebuah `Option`, karena kuncinya mungkin tidak ada. Memasukkan kunci yang sudah
ada akan menggantikan nilainya. Karena kunci di sini adalah `String` yang dimiliki, `insert`
mengambilnya: map itu menjadi pemiliknya.

### Menghitung dengan entry

Pekerjaan yang sangat umum adalah “tambahkan satu pada hitungan untuk kunci ini, mulai dari nol
kalau kuncinya baru”. Metode `entry` melakukannya dalam satu baris:

**src/main.rs**

``` rust
use std::collections::HashMap;

fn main() {
    let text = "the cat and the hat and the bat";
    let mut counts: HashMap<&str, u32> = HashMap::new();

    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    for (word, n) in words {
        println!("{word}: {n}");
    }
}
```

**Keluaran**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Baca baris kuncinya bagian demi bagian. `counts.entry(word)` mencari kuncinya. `.or_insert(0)`
memasukkan `0` kalau kuncinya baru, dan dalam kedua kasus mengembalikan referensi mutabel ke
nilainya. Lalu `*` dan `+= 1` menambahkan satu.

> **Awas.**
>
> Sebuah `HashMap` **tidak punya urutan tetap**. Kalau kamu mencetaknya dengan loop, urutannya bisa
> berbeda dari satu eksekusi ke eksekusi berikutnya. Kumpulkan itemnya ke dalam sebuah `Vec` dan
> urutkan lebih dulu, seperti pada contoh, kapan pun urutan itu penting.

> **Datang dari bahasa lain?.**
>
> - **Python:** `Vec` adalah `list`, `HashMap` adalah `dict`. `dict` Python mengingat urutan
>   penyisipan, sedangkan `HashMap` Rust tidak. `Vec` yang diurutkan itu seperti
>   `sorted(d.items())`.
> - **JavaScript:** `Vec` adalah `Array`, `HashMap` adalah `Map`. Daftar di Rust hanya menyimpan
>   satu tipe.
> - **Java dan C#:** `Vec<T>` adalah `ArrayList<T>`/`List<T>`, `HashMap<K, V>` adalah
>   `HashMap`/`Dictionary`.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini menyimpan nilai di atas 50 dari sebuah daftar dan mencetak jumlahnya. Urutkan
> barisnya.
>
> ``` text
>     }
>         }
>     println!("{}", passed.len());
>     let mut passed = Vec::new();
> }
> fn main() {
>         if s > 50 {
>             passed.push(s);
>     for s in [30, 80, 55, 10] {
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Tambahkan baris yang mengambil item terakhir dari `scores` dengan `pop`:
>     `let last = scores.pop();`. Bertipe apa `last`?
> 2.  Pada contoh penghitungan, hitung **huruf** dari sebuah kata, bukan kata-katanya. Pakai
>     `.chars()`.
> 3.  Coba `let c = s.chars().nth(0);` pada sebuah `String`. Apa yang dikembalikannya?
> 4.  Taruh `v.push(4)` di dalam loop `for x in &v` dan baca error-nya.

## Buat sendiri

> **Buat sendiri.**
>
> Tulis program yang menyimpan map dari nama ke nomor telepon, menambahkan tiga entri, lalu mencari
> dua nama, satu yang ada dan satu yang tidak ada. Cetak `not found` untuk yang tidak ada dengan
> `match`.
>
> Tantangan tambahan: tulis `fn longest(words: &[String]) -> Option<&String>` yang mengembalikan
> kata terpanjang, atau `None` untuk daftar kosong.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa yang dikembalikan `Vec::get(i)`, dan apa bedanya dengan `v[i]`?
> 2.  Mengapa `for x in v` membuat kamu tidak bisa memakai `v` setelah loop, dan apa yang kamu tulis
>     supaya `v` tetap bisa dipakai?
> 3.  Mengapa Rust tidak mengizinkan `my_string[0]`?
> 4.  Apa yang dilakukan `*counts.entry(word).or_insert(0) += 1;`?
> 5.  Mengapa kamu sebaiknya mengurutkan sebelum mencetak sebuah `HashMap`?
> 6.  *Dari [Bab 7](07-enums-and-match.md):* Apa dua varian dari `Option<T>`?
> 7.  *Dari [Bab 5](05-borrowing.md):* Mengapa kamu tidak bisa memanggil `push` pada sebuah `Vec`
>     selagi memegang referensi ke salah satu itemnya?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-08-collections)

> **Ringkasan.**
>
> - `Vec<T>` adalah daftar yang bisa bertambah. Pakai `get` ketika item yang tidak ada itu hal
>   biasa.
> - `String` adalah teks yang bisa bertambah dan disimpan sebagai UTF-8. Kamu tidak bisa
>   mengindeksnya dengan angka, tetapi kamu bisa menelusuri isinya dengan `chars()`.
> - `HashMap<K, V>` mencari nilai berdasarkan kunci. `entry(...).or_insert(...)` adalah cara untuk
>   menghitung atau mengelompokkan.
> - Koleksi memiliki item-itemnya. Pinjam (`&`, `&mut`) untuk membaca atau mengubahnya tanpa
>   mengambilnya.
