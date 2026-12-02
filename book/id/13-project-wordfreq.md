<!-- i18n: source=ab0214e4 status=draft -->

# Proyek: penghitung kata

<div class="lede">

Sekarang kamu sudah cukup tahu Rust untuk membangun alat sungguhan. Di bab ini kita menulis
`wordfreq`: program baris perintah yang membaca sebuah file teks dan mencetak kata-kata yang paling
sering muncul. Kita membangunnya dalam langkah-langkah kecil, mengujinya, dan memakai hampir semua
gagasan dari buku ini.

</div>

> **Yang akan kamu pelajari.**
>
> - Cara merencanakan sebuah program menjadi bagian-bagian kecil yang bisa diuji.
> - Cara menggabungkan `HashMap`, `Vec`, closure, `Result`, dan `?` dalam satu program.
> - Cara membaca argumen baris perintah, file, dan masukan standar (standard input).
> - Cara menguji logikanya secara terpisah dari masukan dan keluaran.

## Apa yang kita bangun

**Terminal**

``` bash
wordfreq story.txt 3
```

**Keluaran**

``` text
   8  the
   4  fox
   3  was
```

Argumen pertama adalah sebuah file, dan argumen kedua adalah jumlah kata yang ditampilkan. Kalau
kamu tidak memberi file, program membaca dari masukan standar, jadi ia juga bisa dipakai dalam
sebuah pipeline. Kalau kamu tidak memberi jumlah, program menampilkan lima kata.

Sebelum menulis kode apa pun, bagi pekerjaannya menjadi beberapa bagian. Ini kebiasaan terpenting
dalam pemrograman:

1.  **Hitung kata-kata** dalam sebuah teks. Ini tidak butuh file, jadi mudah diuji.
2.  **Ambil beberapa yang teratas** dari hasil hitungan.
3.  **Ambil teksnya** dari sebuah file atau dari masukan standar.
4.  **Cetak** hasilnya, dan laporkan error.

Dua bagian pertama adalah logika murni: teks masuk, data keluar. Dua bagian lainnya bersentuhan
dengan dunia luar. Kita memisahkannya, sehingga logikanya bisa diuji tanpa file apa pun.

## Langkah 1: hitung kata-katanya

Mulai sebuah proyek:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Buka `src/main.rs`. Kita butuh sebuah fungsi yang menerima teks dan mengembalikan map dari setiap
kata ke jumlahnya. Apa yang dianggap sebagai kata? Buat sederhana saja: pisahkan pada spasi, buang
tanda baca di kedua ujung, dan abaikan huruf besar-kecil. Jadi `The`, `the,`, dan `THE!` semuanya
adalah `the`.

> **Tebak dulu.**
>
> Sebelum membaca kodenya, pikirkan: koleksi mana dari [Bab 8](08-collections.md) yang cocok untuk
> “hitung berapa kali setiap hal muncul”? Metode mana darinya yang kita pakai untuk pekerjaan yang
> sama?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Keluaran**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Baca isi loop-nya seperti sebuah cerita:

- `raw` adalah potongan teks seperti `"HAT."`. Ia sebuah `&str` yang dipinjam dari `text`, jadi
  belum ada yang disalin.
- `trim_matches(...)` membuang karakter dari kedua ujung. Closure `|c: char| !c.is_alphanumeric()`
  bernilai benar untuk setiap karakter yang bukan huruf atau angka, seperti tanda baca ([Bab
  11](11-closures-and-iterators.md)).
- `.to_lowercase()` membuat sebuah `String` baru yang dimiliki. Kita perlu memilikinya, karena map
  akan menyimpannya.
- `if word.is_empty() { continue; }` melewati “kata” yang hanya berisi tanda baca, seperti `...`.
- `*counts.entry(word).or_insert(0) += 1;` adalah baris penghitung dari [Bab 8](08-collections.md).
  Di sini `word` **dipindahkan** ke dalam map. Setelah baris ini ia bukan milik kita lagi ([Bab
  4](04-ownership.md)).

Perhatikan bahwa fungsi ini menerima `&str`, bukan `String`. Ia hanya membaca teksnya, jadi ia
meminjam ([Bab 5](05-borrowing.md)). Pemanggil bisa memberikan sebuah literal, sebuah `String` yang
dipinjam dengan `&`, atau sebagian darinya.

## Langkah 2: ambil beberapa yang teratas

Sebuah `HashMap` tidak punya urutan, jadi kita ubah ia menjadi `Vec` berisi pasangan dan
mengurutkannya. Kita ingin hitungan terbesar lebih dulu, dan untuk hitungan yang sama, kata-katanya
berurutan dari A sampai Z, supaya keluarannya selalu sama.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Keluaran**

``` text
   3  b
   2  a
```

Fungsi barunya adalah `top_n`. Mari kita lihat bagian-bagiannya.

- `counts: HashMap<...>` menerima map **berdasarkan nilai**. Fungsi ini adalah pemakai terakhir map
  itu, jadi ia mengambil kepemilikan, dan `into_iter()` memindahkan pasangan-pasangannya keluar
  tanpa menyalinnya.
- `.sort_by(|a, b| ...)` mengurutkan dengan sebuah closure. `b.1.cmp(&a.1)` membandingkan hitungan
  dengan `b` lebih dulu, yang membalik urutannya, sehingga hitungan terbesar muncul pertama.
  `.then(...)` hanya dipakai ketika hitungannya sama, dan saat itu ia membandingkan kata-katanya,
  `a` sebelum `b`.
- `truncate(n)` memotong daftar menjadi paling banyak `n` item. Kalau itemnya lebih sedikit, ia
  tidak melakukan apa-apa.

Pasangannya adalah tuple `(String, usize)`. `.0` adalah kata dan `.1` adalah hitungannya ([Bab
2](02-values-and-variables.md)).

## Langkah 3: uji logikanya

Kedua fungsi itu murni, sehingga tes mudah ditulis. Kita menambahkan modul tes di bagian bawah ([Bab
12](12-modules-crates-tests.md)). Setiap tes memanggil sebuah fungsi dengan masukan kecil dan
memeriksa jawabannya.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Keluaran**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Semuanya hijau. Tes yang di tengah adalah yang paling menarik: ia memeriksa kasus yang mudah
terlupakan, yaitu masukan yang hanya terdiri dari tanda baca. Kalau nanti kamu menemukan bug,
tambahkan tes seperti ini lebih dulu.

## Langkah 4: file, argumen, dan error

Sekarang dunia luar. Kita perlu membaca argumen baris perintah, mengambil teks dari sebuah file atau
dari masukan standar, dan melaporkan masalah dengan sopan. Masing-masing bisa gagal, jadi kita
mengembalikan `Result` dari `main` dan memakai `?` ([Bab 9](09-errors.md)).

Ganti `main` dengan yang ini:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Baca pelan-pelan. Kode ini memakai banyak hal yang sudah kamu kenal.

- `env::args()` memberi sebuah iterator atas kata-kata di baris perintah. Yang pertama adalah nama
  program itu sendiri, jadi `.skip(1)` membuangnya. `args.next()` mengambil kata berikutnya sebagai
  `Option<String>`: `Some` kalau pengguna mengetiknya, `None` kalau tidak.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` membaca jumlah yang opsional. Kalau
  pengguna mengetik sesuatu yang bukan angka, `?` mengembalikan error itu dari `main`. Kalau ia
  tidak mengetik apa-apa, nilai bawaannya 5.
- `match path { ... }` memilih dari mana teks diambil. `fs::read_to_string(path)?` membaca seluruh
  file ke dalam sebuah `String`, dan `?` menangani file yang tidak ada. Kalau tidak ada file,
  `io::read_to_string(io::stdin())?` membaca semua yang dialirkan lewat pipe.
- Loop `for` mencetak setiap pasangan. `{count:>4}` meratakan hitungan ke kanan dalam empat kolom.
- `Ok(())` berarti: semuanya berhasil, dan tidak ada yang perlu dikembalikan.

Tambahkan baris `use` di bagian atas, dan inilah program lengkapnya:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Komentar `///` adalah *komentar dokumentasi* (doc comment): ia menjelaskan item di bawahnya, dan
alat bantu bisa mengubahnya menjadi dokumentasi.

## Langkah 5: coba jalankan

Buat sebuah file teks kecil bernama `story.txt` di folder proyek:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Sekarang jalankan dengan jumlah, tanpa jumlah, dan lewat pipe:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Keluaran**

``` text
   8  the
   4  fox
   3  was
```

(Tanda `--` memberi tahu `cargo` bahwa apa yang mengikutinya milik *programmu*, bukan milik
`cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Keluaran**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Keluaran**

``` text
   2  be
   2  to
   1  not
   1  or
```

Hitungan yang sama diurutkan dari A sampai Z, jadi `be` ada sebelum `to`, dan `not` sebelum `or`.
Itulah perilaku yang tadi kita uji.

Sekarang lihat seperti apa error-nya, untuk jumlah yang salah dan untuk file yang tidak ada:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Keluaran**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Keduanya gagal dengan rapi, dengan sebuah pesan dan kode keluar bukan nol, dan tidak ada yang
mengalami panic. Pesannya belum begitu ramah, dan itu perbaikan pertama yang bagus untuk kamu
kerjakan sendiri (lihat *Buat sendiri* di bawah).

## Sentuhan akhir

Dua alat membuat kodemu tampak seperti kode orang lain. Jalankan keduanya sebelum membagikan sebuah
proyek:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` memformat kodemu dengan cara standar. `cargo clippy` adalah sebuah linter: ia membaca
kodemu dan menyarankan perbaikan, sering kali disertai penjelasan. Program di bab ini lolos dari
keduanya tanpa pesan apa pun.

Kalau kamu ingin program yang lebih cepat untuk dibagikan kepada orang lain, bangun dalam mode
rilis:

**Terminal**

``` bash
cargo build --release
```

Hasilnya ada di `target/release/wordfreq`. Kamu bisa menyalin satu file itu ke komputer lain yang
sejenis (sistem operasi dan CPU yang sama), tanpa Rust terpasang.

## Lihat kembali yang sudah kamu pakai

Program kecil ini memakai sebagian besar isi buku:

| Gagasan                         | Muncul di                                      | Bab |
|---------------------------------|------------------------------------------------|-----|
| Fungsi, `if`, `for`, `continue` | `count_words`                                  | 3   |
| Peminjaman dengan `&str`        | parameter `text`                               | 5   |
| Kepemilikan dan pemindahan      | `word` dipindahkan ke map, `counts` ke `top_n` | 4   |
| Tuple                           | `(String, usize)`                              | 2   |
| `HashMap`, `Vec`, `String`      | datanya                                        | 8   |
| `Option` dan `match`            | argumen                                        | 7   |
| `Result`, `?`, `Box<dyn Error>` | `main`                                         | 9   |
| Closure, pengurutan             | `trim_matches`, `sort_by`                      | 11  |
| `mod tests`, `assert_eq!`       | tes-tesnya                                     | 12  |

## Buat sendiri

> **Buat sendiri.**
>
> Pilih satu atau lebih, dan kerjakan satu per satu, dengan menjalankan tes setelah masing-masing.
>
> 1.  **Error yang lebih ramah.** Kalau file tidak bisa dibuka, cetak `could not read 'missing.txt'`
>     sebagai ganti error mentahnya. (Petunjuk: pakai `match` pada `fs::read_to_string(&path)`, dan
>     `std::process::exit(1)` setelah mencetak ke error standar dengan `eprintln!`.)
> 2.  **Panjang minimum.** Tambahkan argumen ketiga, yaitu panjang minimum kata, dan abaikan kata
>     yang lebih pendek. Tulis tesnya lebih dulu.
> 3.  **Tampilkan persentase.** Untuk setiap kata, cetak juga berapa persen ia dari seluruh kata.
>     Kamu butuh totalnya.
> 4.  **Kata terpanjang.** Tambahkan fungsi `longest_words(counts, n)` dan tes untuknya.
> 5.  **Sebuah struct.** Ganti tuple dengan `struct WordCount { word: String, count: usize }`,
>     dengan `#[derive(Debug, PartialEq)]`. Perbarui tesnya.

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Mengapa `count_words` adalah fungsi yang baik untuk diuji, dibandingkan dengan `main`?
> 2.  Mengapa `count_words` menerima `&str` dan bukan `String`?
> 3.  Apa yang dilakukan `.then(...)` di dalam closure `sort_by`?
> 4.  Apa arti `Ok(())` di akhir `main`?
> 5.  Apa yang terjadi kalau pengguna memberi file yang tidak ada? Baris mana yang menentukannya?
> 6.  *Dari [Bab 5](05-borrowing.md):* Apa artinya sebuah fungsi meminjam sebuah nilai?
> 7.  *Dari [Bab 4](04-ownership.md):* Setelah `*counts.entry(word).or_insert(0) += 1;`, apakah kamu
>     masih bisa memakai `word`? Mengapa atau mengapa tidak?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-13-project-wordfreq)

> **Ringkasan.**
>
> - Bagi program menjadi logika murni (mudah diuji) dan masukan/keluaran (dibuat setipis mungkin).
> - Rencanakan dalam langkah-langkah kecil, dan jalankan kodenya setelah setiap langkah.
> - `main` bisa mengembalikan `Result<(), Box<dyn Error>>` sehingga `?` bekerja untuk file dan
>   angka.
> - Tes melindungi logikanya. `cargo fmt` dan `cargo clippy` menjaga kode tetap rapi.
> - Sekarang kamu sudah tahu inti Rust. Lampiran memberimu panduan lapangan, lembar contekan,
>   glosarium, dan langkah selanjutnya.
