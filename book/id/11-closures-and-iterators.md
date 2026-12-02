<!-- i18n: source=73d54996 status=draft -->

# Closure dan iterator

<div class="lede">

Loop dengan penghitung dan `if` memang berfungsi, tetapi banyak programmer Rust lebih suka gaya yang
lebih ringkas: jelaskan apa yang harus terjadi pada sebuah daftar, langkah demi langkah, dan biarkan
Rust yang mengulanginya. Gaya itu memakai dua gagasan: fungsi kecil tanpa nama yang disebut closure,
dan iterator.

</div>

> **Yang akan kamu pelajari.**
>
> - Apa itu closure, dan bagaimana ia bisa memakai variabel di sekitarnya.
> - Apa itu iterator, dan bagaimana `map`, `filter`, `sum`, dan `collect` saling melengkapi.
> - Mengapa kode iterator bersifat malas (lazy).
> - Beda antara `iter()`, `iter_mut()`, dan `into_iter()`.

## Closure

Sebuah **closure** adalah fungsi kecil yang ditulis di tengah kode lain, tanpa nama. Parameternya
ditulis di antara garis tegak `| |`, lalu diikuti badannya.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Keluaran**

``` text
5
42
```

Kamu boleh melewatkan tipenya, karena Rust menebaknya dari cara closure itu dipakai. Untuk lebih
dari satu baris, pakai kurung kurawal, sama seperti pada fungsi.

Sebuah closure juga bisa **memakai variabel di sekitarnya**. Fungsi biasa tidak bisa.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Keluaran**

``` text
15
30
```

Closure itu *menangkap (capture)* `factor` dengan cara meminjamnya, jadi aturan yang biasa berlaku:
selama closure itu ada, `factor` tidak bisa diubah. Kalau kamu ingin closure itu mengambil
kepemilikan, tulis kata `move` sebelum garis tegaknya. Kamu paling sering membutuhkannya saat mulai
memakai thread, jadi kita simpan untuk nanti.

Closure biasanya diberikan kepada fungsi lain yang membutuhkan sedikit perilaku darimu. Yang paling
terkenal adalah metode iterator di bagian berikut.

## Iterator

Sebuah **iterator** adalah sesuatu yang memberimu item satu per satu. Kamu sudah memakainya di
`for x in &v`. Loop `for` meminta item berikutnya dari iterator sampai tidak ada lagi.

Iterator punya banyak metode berguna. Ini pola yang paling umum di Rust, sebuah *pipeline*: mulai
dari beberapa item, ubah langkah demi langkah, lalu kumpulkan hasilnya (Gambar 15).

<figure>
<img src="figures/iterator.svg"
alt="Gambar 15. Sebuah pipeline iterator. Setiap langkah mengerjakan satu hal kecil. Tidak ada yang berjalan sampai collect meminta hasilnya." />
<figcaption aria-hidden="true"><strong>Gambar 15.</strong> Sebuah pipeline iterator. Setiap langkah
mengerjakan satu hal kecil. Tidak ada yang berjalan sampai collect meminta hasilnya.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Keluaran**

``` text
[20, 40, 60]
```

Baca dari atas seperti sebuah kalimat: *ambil angka-angkanya, pertahankan yang genap, kalikan
masing-masing dengan sepuluh, kumpulkan ke dalam sebuah daftar.*

- `.iter()` memulai iterator yang **meminjam** setiap item (jadi setiap `n` adalah `&i32`).
- `.filter(|n| ...)` mempertahankan item yang membuat closure-nya mengembalikan `true`. Di sini `n`
  adalah `&&i32`. Tanda `*n` membuang satu `&`, dan Rust masih bisa memakai `&i32` dengan `%`. Untuk
  mendapatkan angka polosnya, tulis `**n`, seperti pada contoh berikutnya.
- `.map(|n| n * 10)` mengubah setiap item menjadi sesuatu yang lain.
- `.collect()` mengumpulkan hasilnya ke dalam koleksi baru. Anotasi tipe `Vec<i32>` memberi tahu
  jenis koleksinya.

Metode lain yang akan kamu pakai sepanjang waktu:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Keluaran**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` menjumlahkan semuanya. `count` menghitung. `find` memberi kecocokan pertama, sebagai sebuah
`Option` karena bisa saja tidak ada. `any` dan `all` menjawab pertanyaan ya-atau-tidak. `enumerate`
memasangkan setiap item dengan posisinya, dan `zip` menelusuri dua daftar berdampingan. `take(2)`
berhenti setelah dua item.

### Iterator itu malas

Metode seperti `map` dan `filter` tidak mengerjakan apa pun ketika kamu memanggilnya. Mereka
menyusun sebuah *rencana*. Pekerjaannya baru terjadi ketika ada yang meminta hasil, seperti
`collect`, `sum`, atau loop `for`.

> **Tebak dulu.**
>
> Program ini membuat iterator dengan sebuah `println!` di dalamnya, lalu mencetak “before collect”,
> lalu mengumpulkan hasilnya. Dalam urutan apa baris-barisnya muncul?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Keluaran**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Tidak ada yang dikunjungi sampai `collect`. Sifat malas ini bagus: sebuah pipeline hanya melewati
data satu kali dan tidak membuat daftar sementara di antara langkah-langkahnya, sehingga di build
rilis (release) kecepatannya biasanya hampir sama dengan loop yang kamu tulis dengan tangan.

## Tiga cara memulai iterator

Cara sebuah iterator memperlakukan item penting bagi kepemilikan. Ada tiga awalan yang umum:

| Metode                                  | Yang kamu dapat                             | Daftar sesudahnya  |
|-----------------------------------------|---------------------------------------------|--------------------|
| `.iter()`                               | `&T`: pinjaman atas setiap item             | Tetap milik kamu   |
| `.iter_mut()`                           | `&mut T`: pinjaman mutabel atas setiap item | Tetap milik kamu   |
| `.into_iter()` pada `Vec` yang dimiliki | `T`: setiap item itu sendiri                | **Habis terpakai** |

(`.into_iter()` pada daftar yang *dipinjam*, seperti di `for x in &v`, memberi `&T` dan membiarkan
daftarnya apa adanya.) Pakai `.iter()` kecuali kamu punya alasan untuk tidak memakainya.
`into_iter()` dipakai ketika kamu ingin mengeluarkan item-itemnya, misalnya untuk memindahkan
`String` ke dalam daftar baru. Sesudahnya, daftar yang lama hilang, dan ini adalah pemindahan yang
sama dengan yang kamu pelajari di [Bab 4](04-ownership.md):

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Kata kompiler**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

Kompiler bahkan menunjuk pelakunya dengan catatan *moved due to this method call*. Perbaikannya
adalah memakai `.iter()` dan `.map(|n| n.to_uppercase())`, yang hanya meminjam setiap nama.

## Mengurutkan dengan closure

Mengurutkan adalah tempat yang bagus untuk memakai closure:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Keluaran**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` mengurutkan berdasarkan nilai yang dihitung closure. Kunci yang sama mempertahankan
urutan sebelumnya (jadi `kiwi` tetap berada sebelum `pear`). `sort_by` memberimu dua item untuk
dibandingkan, dan `b.cmp(a)` membalik urutannya.

> **Datang dari bahasa lain?.**
>
> - **Python:** `filter(...).map(...)` mirip pipeline generator atau list comprehension:
>   `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` adalah `array.filter().map()`. Bedanya: di
>   Rust ia malas dan tidak membuat array sementara.
> - **Java:** itu adalah API `Stream`. **C#:** itu adalah LINQ. **C++:** itu adalah ranges.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini mengkuadratkan setiap angka dan mencetak totalnya. Urutkan barisnya.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Ubah filter di pipeline pertama supaya hanya mempertahankan angka yang lebih besar dari 3.
> 2.  Ubah daftar kata menjadi daftar panjangnya, dengan `.map(|w| w.len())`.
> 3.  Pakai `.iter().max()` dan `.iter().min()` pada sebuah daftar. Tipe apa yang dikembalikan
>     keduanya? Mengapa?
> 4.  Tulis ulang sebuah loop `for` dari bab sebelumnya sebagai pipeline iterator.

## Buat sendiri

> **Buat sendiri.**
>
> Diberikan `let text = "the quick brown fox jumps over the lazy dog";`, tulis program yang
> mencetak:
>
> 1.  berapa banyak kata yang punya lebih dari 3 huruf,
> 2.  kata yang paling panjang, dengan `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  sebuah `Vec<String>` berisi kata-kata itu dalam huruf besar.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa arti `|a, b| a + b`?
> 2.  Mengapa sebuah closure bisa memakai variabel yang didefinisikan di luarnya, sedangkan fungsi
>     tidak bisa?
> 3.  Apa arti *malas* (lazy) untuk iterator? Kapan pekerjaannya terjadi?
> 4.  Apa beda `.iter()` dan `.into_iter()` untuk sebuah `Vec<String>`?
> 5.  Apa yang perlu diketahui `.collect()`, dan bagaimana cara memberi tahunya?
> 6.  *Dari [Bab 9](09-errors.md):* Apa yang dilakukan `?` pada sebuah `Err`?
> 7.  *Dari [Bab 8](08-collections.md):* Apa yang dikembalikan `get`?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-11-closures-and-iterators)

> **Ringkasan.**
>
> - Closure adalah fungsi kecil tanpa nama: `|x| x * 2`. Ia bisa memakai variabel di sekitarnya.
> - Pipeline iterator dimulai dengan `.iter()`, mengubah item dengan `map` dan `filter`, dan
>   diakhiri dengan `collect`, `sum`, atau yang serupa.
> - Iterator itu malas: satu kali lewat, tanpa daftar sementara, dan di build rilis (release)
>   biasanya secepat loop yang ditulis dengan tangan.
> - `.iter()` meminjam, `.iter_mut()` meminjam secara mutabel, `.into_iter()` mengambil item-itemnya
>   dan membuat daftar habis terpakai.
