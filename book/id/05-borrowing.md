<!-- i18n: source=e6fe90b8 status=draft -->

# Referensi dan peminjaman (borrowing)

<div class="lede">

Bab sebelumnya berakhir dengan sebuah masalah: menyerahkan nilai ke fungsi berarti kehilangan nilai
itu. Perbaikannya adalah membiarkan fungsi *meminjam* nilai tersebut. Peminjaman punya satu aturan
sederhana, dan sebagian besar error peminjaman yang akan kamu temui berasal dari pelanggaran aturan
itu.

</div>

> **Yang akan kamu pelajari.**
>
> - Bagaimana `&` membuat kode bisa melihat sebuah nilai tanpa memilikinya.
> - Bagaimana `&mut` membuat kode bisa mengubah nilai yang dipinjam, dan mengapa pada satu waktu
>   hanya boleh ada satu.
> - Aturannya: banyak pembaca, atau satu penulis, tidak pernah keduanya.
> - Apa itu irisan (slice), dan mengapa `&str` adalah tipe yang tepat untuk parameter teks.

## Meminjam: lihat, jangan ambil

**Referensi** (reference) adalah alamat yang bisa kamu ikuti untuk mencapai sebuah nilai yang
dimiliki orang lain. Kamu membuatnya dengan `&`. Membuat referensi disebut **meminjam**: seperti
buku dari perpustakaan, kamu boleh memakainya, dan kamu harus mengembalikannya. Kamu tidak
memilikinya.

Bandingkan program ini dengan program yang canggung di akhir [Bab 4](04-ownership.md):

**src/main.rs**

``` rust
fn length(s: &String) -> usize {
    s.len()
}

fn main() {
    let name = String::from("Ada Lovelace");
    let n = length(&name);
    println!("'{name}' has {n} bytes");
}
```

**Keluaran**

``` text
'Ada Lovelace' has 12 bytes
```

Dua tanda kecil melakukan semua pekerjaan. `&name` pada pemanggilan *meminjamkan* `name` ke fungsi.
`s: &String` pada signature menyatakan bahwa parameter itu adalah referensi ke sebuah `String`.
Ketika `length` selesai, `s` keluar dari lingkup, tetapi ia tidak memiliki teksnya, jadi tidak ada
yang dibuang. Setelah pemanggilan, `main` masih memiliki `name` dan bisa mencetaknya.

Kata *pinjam* itu tepat. Pemilik tetap menjadi pemilik sepanjang waktu.

## Mengubah nilai yang dipinjam

> **Tebak dulu.**
>
> Fungsi ini mencoba menambahkan tanda seru ke string yang dipinjam. Apakah ini bisa dikompilasi?

**src/main.rs**

``` rust
fn add_exclaim(s: &String) {
    s.push('!');
}

fn main() {
    let s = String::from("hi");
    add_exclaim(&s);
}
```

**Kata kompiler**

``` text
error[E0596]: cannot borrow `*s` as mutable, as it is behind a `&` reference
 --> src/main.rs:2:5
  |
2 |     s.push('!');
  |     ^ `s` is a `&` reference, so it cannot be borrowed as mutable
  |
help: consider changing this to be a mutable reference
  |
1 | fn add_exclaim(s: &mut String) {
  |                    +++
```

Referensi `&` biasa itu hanya-baca, sama seperti variabel yang tidak bisa diubah kecuali kamu
menulis `mut`. Untuk mengubah nilai yang dipinjam kamu butuh **referensi mutabel** (mutable
reference), `&mut`. Variabel, pemanggilan, dan parameter semuanya harus menyatakannya:

**src/main.rs**

``` rust
fn add_exclaim(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut s = String::from("hi");
    add_exclaim(&mut s);
    add_exclaim(&mut s);
    println!("{s}");
}
```

**Keluaran**

``` text
hi!!
```

Tiga tempat menyebut `mut`: variabelnya (`let mut s`), pemanggilannya (`&mut s`), dan parameternya
(`&mut String`). Ini disengaja. Pembaca bisa melihat dari pemanggilannya saja bahwa `s` mungkin
berubah.

## Aturannya: banyak pembaca, atau satu penulis

Inilah aturan yang membuat referensi Rust aman. Pada setiap saat, kamu boleh punya salah satu dari:

- **referensi `&` dalam jumlah berapa pun** (pembaca), **atau**
- **tepat satu referensi `&mut`** (penulis),

dan tidak pernah keduanya sekaligus.

Gagasannya sama seperti papan pengumuman. Banyak orang bisa membacanya bersama-sama. Selama
seseorang mengecatnya ulang, tidak ada orang lain yang boleh membacanya atau mengecatnya, karena
mereka akan melihat kekacauan. Rust memeriksa aturan ini saat program dikompilasi, jadi aturan ini
tidak memakan biaya apa pun saat program berjalan.

Mari kita langgar aturan itu. (Gambar 10 menunjukkan gagasannya lebih dulu.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Gambar 10. Apa yang boleh kamu lakukan dengan v, baris demi baris. Selama referensi first hidup (baris kedua dan ketiga contoh), v bisa dibaca tetapi tidak bisa diubah. Setelah penggunaan terakhir first, v bisa dipakai sepenuhnya lagi." />
<figcaption aria-hidden="true"><strong>Gambar 10.</strong> Apa yang boleh kamu lakukan dengan v,
baris demi baris. Selama referensi first hidup (baris kedua dan ketiga contoh), v bisa dibaca tetapi
tidak bisa diubah. Setelah penggunaan terakhir first, v bisa dipakai sepenuhnya lagi.</figcaption>
</figure>

> **Tebak dulu.**
>
> `first` adalah referensi ke item pertama dari `v`. Lalu `v` berubah, lalu `first` dicetak. Apakah
> ini bisa dikompilasi? Kalau menurutmu tidak, baris mana yang disalahkan kompiler?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Kata kompiler**

``` text
error[E0502]: cannot borrow `v` as mutable because it is also borrowed as immutable
 --> src/main.rs:4:5
  |
3 |     let first = &v[0];
  |                  - immutable borrow occurs here
4 |     v.push(4);
  |     ^^^^^^^^^ mutable borrow occurs here
5 |     println!("{first}");
  |                ----- immutable borrow later used here
```

Mengapa ini berbahaya? `push` mungkin butuh ruang lebih banyak, jadi ia mungkin memindahkan semua
angka ke tempat baru di memori dan membebaskan tempat yang lama. Lalu `first` akan menunjuk ke
memori yang sudah dibebaskan. Di C atau C++ kode ini dikompilasi dan kadang menyebabkan crash. Di
Rust, kode ini tidak bisa dibangun.

Error itu lagi-lagi bercerita lewat tiga baris: di mana pembaca dibuat (baris 3), di mana penulis
mencoba mulai (baris 4), dan di mana pembaca **dipakai lagi** (baris 5). Baris terakhir itulah yang
penting. Sebuah peminjaman berlangsung dari tempat ia dibuat sampai **penggunaan terakhirnya**,
bukan sampai akhir blok. Pindahkan `println!` ke atas `push` dan program ini dikompilasi:

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    println!("{first}");
    v.push(4);
    println!("{:?}", v);
}
```

**Keluaran**

``` text
1
[1, 2, 3, 4]
```

Dua penulis sekaligus melanggar aturan yang sama:

**src/main.rs**

``` rust
fn main() {
    let mut s = String::from("hi");
    let a = &mut s;
    let b = &mut s;
    a.push('1');
    b.push('2');
}
```

**Kata kompiler**

``` text
error[E0499]: cannot borrow `s` as mutable more than once at a time
 --> src/main.rs:4:13
  |
3 |     let a = &mut s;
  |             ------ first mutable borrow occurs here
4 |     let b = &mut s;
  |             ^^^^^^ second mutable borrow occurs here
5 |     a.push('1');
  |     - first borrow later used here
```

> **Gambaran yang perlu diingat.**
>
> **Bayangkan setiap variabel punya izin.** Variabel `mut` yang menjadi pemilik nilainya punya tiga
> izin: *baca*, *tulis*, dan *milik* (hak sebagai pemilik). Selama referensi `&` ke variabel itu
> masih hidup, ia kehilangan hak untuk menulis, dan hak untuk menyerahkan nilainya (memindahkan atau
> membuangnya). Selama referensi `&mut` masih hidup, ia kehilangan semuanya sampai referensi itu
> selesai. Setelah penggunaan terakhir sebuah referensi lewat, izin-izinnya kembali.
>
> Cara berpikir ini berasal dari penelitian di Brown University, tempat pembaca sebuah bab yang
> mengajarkan kepemilikan sebagai izin mendapat nilai lebih tinggi pada tes kepemilikan daripada
> pembaca bab aslinya (Crichton, Gray, dan Krishnamurthi, 2023). Kita memakainya dengan cara yang
> sama pada gambar di atas.

> **Datang dari bahasa lain?.**
>
> - **C dan C++:** referensi Rust mirip pointer atau referensi C++, hanya saja ia selalu valid dan
>   kompiler memeriksa aturan di atas. Bug yang dicegahnya adalah iterator yang tidak valid lagi
>   (iterator invalidation), use after free, dan data race.
> - **Python, JavaScript, Java:** di sana setiap variabel objek sudah berupa referensi, dan siapa
>   pun boleh mengubah objek itu kapan saja. Rust mengharuskan kamu menyebutkan siapa yang boleh
>   mengubah apa, lalu memeriksanya.

## Referensi tidak boleh hidup lebih lama dari pemiliknya

Ada satu jaminan lagi. Sebuah referensi tidak pernah boleh menunjuk ke sesuatu yang sudah dibuang.

**src/main.rs**

``` rust
fn main() {
    let r;
    {
        let x = 5;
        r = &x;
    }
    println!("{r}");
}
```

**Kata kompiler**

``` text
error[E0597]: `x` does not live long enough
 --> src/main.rs:5:13
  |
4 |         let x = 5;
  |             - binding `x` declared here
5 |         r = &x;
  |             ^^ borrowed value does not live long enough
6 |     }
  |     - `x` dropped here while still borrowed
7 |     println!("{r}");
  |                - borrow later used here
```

`x` hanya hidup di dalam kurung kurawal bagian dalam. Ketika blok berakhir, `x` dibuang. Lalu `r`
akan menunjuk ke sesuatu yang sudah tidak ada. Rust menolak program ini. Di C, program seperti ini
dikompilasi dan mencetak data sampah, atau crash.

## Irisan: jendela ke data

**Irisan** (slice) adalah referensi ke sebagian dari sebuah urutan. Ia menyimpan pointer ke awal dan
sebuah panjang, dan ia tidak memiliki apa pun.

**src/main.rs**

``` rust
fn main() {
    let text = String::from("hello world");
    let hello = &text[0..5];
    let world = &text[6..11];
    println!("{hello}|{world}");

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("{:?}", middle);
}
```

**Keluaran**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` berarti “byte 0 sampai 5, tidak termasuk 5”. Tipe `hello` adalah `&str`: *sepotong
teks yang dipinjam*. Tipe `middle` adalah `&[i32]`: *sepotong array `i32` yang dipinjam*.

Irisan memperbaiki sebuah bug yang nyata. Ini fungsi yang mencari kata pertama dengan mengembalikan
**posisi** spasi pertama:

**src/main.rs**

``` rust
fn first_word_end(s: &String) -> usize {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return i;
        }
    }
    s.len()
}

fn main() {
    let mut s = String::from("hello world");
    let end = first_word_end(&s);
    s.clear();
    println!("end = {end}, but s is now {:?}", s);
}
```

**Keluaran**

``` text
end = 5, but s is now ""
```

Program ini dikompilasi, dan hasilnya salah. `end` adalah angka yang tidak punya hubungan dengan
`s`, jadi ia tetap `5` setelah `s` dikosongkan. Memakainya untuk mengiris `s` akan menyebabkan
panic, karena `5` sudah melewati akhir string kosong. Kompiler tidak bisa tahu bahwa `5` itu milik
`s`. Kembalikan sebuah irisan sebagai gantinya:

**src/main.rs**

``` rust
fn first_word(s: &str) -> &str {
    for (i, b) in s.bytes().enumerate() {
        if b == b' ' {
            return &s[..i];
        }
    }
    s
}

fn main() {
    let mut s = String::from("hello world");
    let word = first_word(&s);
    s.clear();
    println!("{word}");
}
```

**Kata kompiler**

``` text
error[E0502]: cannot borrow `s` as mutable because it is also borrowed as immutable
  --> src/main.rs:13:5
   |
12 |     let word = first_word(&s);
   |                           -- immutable borrow occurs here
13 |     s.clear();
   |     ^^^^^^^^^ mutable borrow occurs here
14 |     println!("{word}");
   |                ---- immutable borrow later used here
```

Sekarang aturan yang sama seperti tadi menangkap bug-nya. `word` adalah pembaca dari `s`, dan
`clear` adalah penulis, padahal pembacanya masih akan dipakai. Kesalahan yang tadinya diam-diam kini
menjadi error kompilasi, dengan pesan yang memberi tahu kamu sebabnya.

(Di fungsi ini, `&s[..i]` berarti “dari awal sampai `i`”. Tipe kembalian `&str` punya hubungan
tersembunyi dengan parameternya: hasilnya meminjam dari `s`. Kompiler mengisinya sendiri pada kasus
sederhana seperti ini. Kita bahas lebih jauh di [Lampiran D](a4-next-steps.md).)

### Pakai `&str` untuk parameter teks

Literal string, seperti `"hello"`, bertipe `&str`: ia adalah irisan yang menunjuk ke dalam program
itu sendiri. Tipe lengkapnya adalah `&'static str`, di mana `'static` berarti teks itu bertahan
selama program berjalan. Fungsi yang menerima `&str` menerima sebuah literal, sebagian dari sebuah
`String`, dan sebuah `String` utuh yang dipinjam dengan `&`:

**src/main.rs**

``` rust
fn shout(s: &str) -> String {
    s.to_uppercase()
}

fn main() {
    let owned = String::from("rust");
    println!("{}", shout("literal"));
    println!("{}", shout(&owned));
    println!("{}", shout(&owned[0..2]));
}
```

**Keluaran**

``` text
LITERAL
RUST
RU
```

Jadi pilih `&str` daripada `&String`, dan `&[T]` daripada `&Vec<T>`, untuk parameter yang hanya kamu
baca. Fungsimu menjadi bisa dipakai di lebih banyak tempat dan tidak ada biayanya.

## Urutkan barisnya

> **Urutkan barisnya.**
>
> Program ini meminjamkan sebuah `String` ke fungsi yang menambahkan satu kata di akhir, lalu
> mencetaknya. Urutkan barisnya.
>
> ``` text
>     println!("{text}");
> fn main() {
>     s.push_str(" world");
> }
>     add_world(&mut text);
>     let mut text = String::from("hello");
> fn add_world(s: &mut String) {
> }
> ```

## Coba sendiri

> **Coba sendiri.**
>
> 1.  Pada contoh `first` dan `push`, pindahkan `v.push(4)` ke atas `let first = &v[0];`. Apakah
>     bisa dikompilasi? Mengapa?
> 2.  Buat dua referensi `&` ke `String` yang sama sekaligus dan cetak keduanya. Ini berhasil.
>     Mengapa ini tidak melanggar aturan?
> 3.  Buat satu `&` dan satu `&mut` ke nilai yang sama, lalu pakai keduanya. Baca error-nya.
> 4.  Berikan irisan dari sebuah array ke fungsi yang punya parameter `numbers: &[i32]`.

## Buat sendiri

> **Buat sendiri.**
>
> Tulis `fn longest_word(text: &str) -> &str`, yang mengembalikan kata terpanjang dalam sebuah teks.
> Pakai `text.split_whitespace()` untuk menelusuri kata-katanya. Lalu panggil fungsi itu dengan
> sebuah literal dan dengan sebuah `String`.
>
> Tulis `fn make_loud(s: &mut String)`, yang mengubah teks menjadi huruf kapital di tempat. (Pakai
> `*s = s.to_uppercase();`. Tanda `*` berarti “nilai yang ditunjuk oleh `s`”.)

## Uji dirimu

> **Uji dirimu.**
>
> 1.  Apa perbedaan antara `&` dan `&mut`?
> 2.  Sebutkan aturan peminjaman dalam satu kalimat.
> 3.  Mengapa `let first = &v[0]; v.push(4); println!("{first}");` adalah error?
> 4.  Apa tipe `"hello"`?
> 5.  Mengapa `fn count(text: &str)` lebih baik daripada `fn count(text: &String)`?
> 6.  *Dari [Bab 4](04-ownership.md):* Setelah `let b = a;`, dengan `a` sebuah `String`, mengapa
>     kamu tidak bisa mencetak `a`?
> 7.  *Dari [Bab 3](03-functions-and-control-flow.md):* Apa yang dikembalikan sebuah fungsi kalau
>     baris terakhirnya adalah `x + 1;`?
>
> [Jawaban ada di bagian akhir buku.](answers.md#answers-05-borrowing)

> **Ringkasan.**
>
> - `&x` meminjam tanpa memiliki. `&mut x` meminjam dengan izin untuk mengubah.
> - Banyak pembaca, atau satu penulis, tidak pernah keduanya. Sebuah peminjaman berlangsung sampai
>   penggunaan terakhirnya.
> - Sebuah referensi tidak pernah boleh hidup lebih lama daripada nilai yang ditunjuknya.
> - Sebuah irisan (`&str`, `&[T]`) adalah jendela pinjaman ke sebuah urutan.
> - **Gambaran yang perlu diingat:** setiap variabel punya izin (baca, tulis, milik), dan peminjaman
>   mengambil sebagian izin itu sampai peminjamannya selesai.
