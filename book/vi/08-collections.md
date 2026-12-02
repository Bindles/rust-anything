<!-- i18n: source=a09ed981 status=draft -->

# Tập hợp: Vec, String và HashMap

<div class="lede">

Mảng có kích thước cố định. Các chương trình thực tế cần danh sách có thể lớn dần, văn bản có thể
thay đổi, và việc tra cứu theo tên. Thư viện chuẩn cho bạn ba tập hợp (collection) để làm những việc
đó, và chúng đáp ứng phần lớn những gì người mới bắt đầu cần.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách dùng `Vec<T>`, một danh sách có thể lớn dần.
> - `String` thật sự hoạt động thế nào, và vì sao bạn không thể truy cập nó bằng chỉ số.
> - Cách dùng `HashMap<K, V>` để tra cứu theo khóa.
> - Quyền sở hữu và việc mượn áp dụng thế nào với các giá trị nằm trong tập hợp.

## Vec: danh sách có thể lớn dần

Một `Vec<T>` (gọi là “vector”) chứa một số lượng bất kỳ giá trị cùng một kiểu `T`, nối tiếp nhau.
Các giá trị nằm trên vùng nhớ heap, nên danh sách có thể lớn dần trong lúc chương trình chạy.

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

**Kết quả**

``` text
[90, 75, 82]
first = 90, count = 3
[60, 99]
```

`Vec::new()` tạo một danh sách rỗng, và `push` thêm vào cuối. Macro `vec![...]` tạo một danh sách có
sẵn các giá trị ban đầu. Bạn đọc một phần tử bằng `scores[0]`, đếm từ số không.

### Khi chỉ số sai

> **Đoán trước đã.**
>
> Chuyện gì xảy ra nếu bạn đòi một phần tử không tồn tại, như `v[99]` trong một danh sách có ba phần
> tử?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    println!("{}", v[99]);
}
```

**Chương trình nói gì**

``` text
index out of bounds: the len is 3 but the index is 99
```

Chương trình dừng lại với một *panic*. Đó là một cách thất bại an toàn: nó kết thúc chương trình kèm
một thông báo, thay vì đọc vùng nhớ không thuộc về bạn như có thể xảy ra trong C. Nếu việc thiếu một
phần tử là bình thường chứ không phải lỗi, hãy dùng `get`, hàm trả về một `Option`:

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

**Kết quả**

``` text
no item at 99
Some(2)
```

### Duyệt qua một Vec

Hãy dùng `for`. Mượn danh sách bằng `&` để đọc, hoặc bằng `&mut` để thay đổi từng phần tử. Nếu bạn
viết `for x in v` mà không mượn, vòng lặp sẽ **lấy** danh sách, vì `for` di chuyển thứ mà nó duyệt
qua.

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

**Kết quả**

``` text
read 1
read 2
read 3
[10, 20, 30]
```

Trong vòng lặp thứ hai, `x` là một `&mut i32`: một tham chiếu tới phần tử. Dấu `*` trong `*x *= 10`
nghĩa là “thứ mà `x` trỏ tới”. Bạn cần nó để thay đổi chính con số.

Ở đây bạn cũng gặp lại quy tắc từ [Chương 5](05-borrowing.md). Bạn không thể `push` vào `v` trong
khi một vòng lặp đang đọc nó. Vòng lặp giữ một tham chiếu `&`, nên người ghi phải chờ.

### Một Vec lớn dần thế nào

Một `Vec` giữ sẵn chỗ trống, để phần lớn các lần `push` không cần thêm bộ nhớ mới. *Độ dài* (length)
của nó là số phần tử nó đang chứa. *Dung lượng* (capacity) của nó là số phần tử nó có chỗ chứa. Khi
đầy, nó xin một khối lớn hơn, thường gấp đôi, rồi di chuyển các phần tử sang đó. Điều này đã được đo
thử (Hình 13). Bạn không cần tự quản lý việc này. Biết nó vẫn có ích, vì nó giải thích vì sao `push`
trong [Chương 5](05-borrowing.md) có thể làm một tham chiếu mất hiệu lực.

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

**Kết quả**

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
alt="Hình 13. Dung lượng của một Vec&lt;i32&gt; khi 100 giá trị được push vào. Các con số cụ thể là chi tiết triển khai và có thể thay đổi ở các phiên bản Rust khác." />
<figcaption aria-hidden="true"><strong>Hình 13.</strong> Dung lượng của một
<code>Vec&lt;i32&gt;</code> khi 100 giá trị được push vào. Các con số cụ thể là chi tiết triển khai
và có thể thay đổi ở các phiên bản Rust khác.</figcaption>
</figure>

## String: văn bản có thể lớn dần

Một `String` là một `Vec` các byte được bảo đảm là văn bản hợp lệ. Vì vậy chúng cư xử giống nhau.
Bạn tạo một chuỗi, thêm vào nó, và nối các chuỗi lại:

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

**Kết quả**

``` text
hello world
tic-tac
Ada wrote 3 programs
```

Hãy nhìn `a + "-" + &b`. Phép `+` lấy `a` theo giá trị, nên `a` bị di chuyển và không dùng lại được.
Vế phải là văn bản được mượn. Macro `format!` là cách dễ hơn: nó hoạt động giống `println!` và trả
về một `String` mới, và nó không di chuyển thứ gì.

### Vì sao bạn không thể truy cập String bằng chỉ số

Có lẽ bạn đã thử `s[0]` ở một ngôn ngữ khác. Rust nói không.

**src/main.rs**

``` rust
fn main() {
    let s = String::from("hello");
    let c = s[0];
    println!("{c}");
}
```

**Trình biên dịch nói gì**

``` text
error[E0277]: the type `str` cannot be indexed by `{integer}`
 --> src/main.rs:3:15
  |
3 |     let c = s[0];
  |               ^ string indices are ranges of `usize`
```

Lý do là Unicode. Văn bản được lưu dưới dạng UTF-8, trong đó một ký tự có thể chiếm từ một đến bốn
byte. Byte số 0 có thể chỉ là một nửa của một ký tự. Hãy đếm số byte và số ký tự của `"héllo"`:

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

**Kết quả**

``` text
bytes = 6, chars = 5
a
ñ
b
```

`len()` đếm **byte**. `é` chiếm hai byte. Hãy dùng `.chars()` để duyệt qua các ký tự (một chữ cái có
dấu được viết thành hai phần thì tính là hai), và chỉ cắt bằng một khoảng (`&s[0..2]`) khi bạn chắc
chắn về vị trí các byte. Một slice cắt đôi một ký tự sẽ gây panic. Sự nghiêm khắc này ngăn ngừa cả
một nhóm lỗi về văn bản.

## HashMap: tra cứu theo khóa

Một `HashMap<K, V>` lưu các cặp: một khóa kiểu `K` và một giá trị kiểu `V`. Bạn hỏi một giá trị bằng
khóa của nó, và nó được tìm thấy rất nhanh. Đây là thứ mà các ngôn ngữ khác gọi là từ điển, map hoặc
object.

Nó không nằm trong prelude, nên hãy đưa nó vào bằng `use`:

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

**Kết quả**

``` text
Some(36)
None
2
Some(37)
```

`get` trả về một `Option`, vì khóa có thể không tồn tại. Chèn một khóa đã có sẽ thay giá trị của nó.
Vì các khóa ở đây là những `String` sở hữu dữ liệu của chúng, `insert` lấy chúng đi: bảng băm trở
thành chủ sở hữu.

### Đếm bằng entry

Một việc rất hay gặp là “cộng một vào số đếm của khóa này, bắt đầu từ không nếu khóa mới”. Phương
thức `entry` làm việc đó trong một dòng:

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

**Kết quả**

``` text
and: 2
bat: 1
cat: 1
hat: 1
the: 3
```

Hãy đọc dòng quan trọng nhất từng phần một. `counts.entry(word)` tìm khóa. `.or_insert(0)` đặt vào
một số `0` nếu khóa mới, và dù thế nào cũng trả về một tham chiếu khả biến tới giá trị. Sau đó `*`
và `+= 1` cộng thêm một.

> **Chú ý.**
>
> Một `HashMap` **không có thứ tự cố định**. Nếu bạn in nó bằng một vòng lặp, thứ tự có thể khác
> nhau giữa các lần chạy. Mỗi khi thứ tự quan trọng, hãy gom các phần tử vào một `Vec` và sắp xếp nó
> trước, như ví dụ trên đã làm.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Python:** `Vec` là một `list`, `HashMap` là một `dict`. `dict` của Python nhớ thứ tự chèn, còn
>   `HashMap` của Rust thì không. `Vec` đã sắp xếp giống như `sorted(d.items())`.
> - **JavaScript:** `Vec` là một `Array`, `HashMap` là một `Map`. Danh sách của Rust chỉ chứa một
>   kiểu.
> - **Java và C#:** `Vec<T>` là `ArrayList<T>`/`List<T>`, `HashMap<K, V>` là `HashMap`/`Dictionary`.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này giữ lại các điểm trên 50 từ một danh sách và in ra có bao nhiêu điểm như vậy. Hãy
> sắp xếp các dòng theo đúng thứ tự.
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

## Thử xem

> **Thử xem.**
>
> 1.  Thêm một dòng lấy phần tử cuối của `scores` ra: `let last = scores.pop();`. `last` có kiểu gì?
> 2.  Trong ví dụ đếm, hãy đếm các **chữ cái** của một từ thay vì đếm các từ. Dùng `.chars()`.
> 3.  Thử `let c = s.chars().nth(0);` trên một `String`. Nó trả về gì?
> 4.  Đặt `v.push(4)` vào bên trong vòng lặp `for x in &v` và đọc lỗi.

## Tự làm

> **Tự làm.**
>
> Viết một chương trình lưu một bảng từ tên sang số điện thoại, thêm ba mục, rồi tra hai cái tên,
> một có và một không có. Với cái tên không có, dùng `match` để in `not found`.
>
> Mở rộng: viết `fn longest(words: &[String]) -> Option<&String>` trả về từ dài nhất, hoặc `None`
> nếu danh sách rỗng.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  `Vec::get(i)` trả về gì, và nó khác `v[i]` ở điểm nào?
> 2.  Vì sao `for x in v` khiến bạn không dùng được `v` sau vòng lặp, và bạn viết gì để giữ lại `v`?
> 3.  Vì sao Rust không cho phép `my_string[0]`?
> 4.  `*counts.entry(word).or_insert(0) += 1;` làm gì?
> 5.  Vì sao bạn nên sắp xếp trước khi in một `HashMap`?
> 6.  *Từ [Chương 7](07-enums-and-match.md):* Hai biến thể của `Option<T>` là gì?
> 7.  *Từ [Chương 5](05-borrowing.md):* Vì sao bạn không thể `push` vào một `Vec` khi đang giữ một
>     tham chiếu tới một phần tử của nó?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-08-collections)

> **Tóm tắt.**
>
> - `Vec<T>` là một danh sách có thể lớn dần. Dùng `get` khi việc thiếu một phần tử là bình thường.
> - `String` là văn bản có thể lớn dần, lưu dưới dạng UTF-8. Bạn không thể truy cập nó bằng chỉ số,
>   nhưng có thể duyệt qua `chars()` của nó.
> - `HashMap<K, V>` tra cứu giá trị theo khóa. `entry(...).or_insert(...)` là cách để đếm hoặc nhóm.
> - Các tập hợp sở hữu các phần tử của chúng. Hãy mượn chúng (`&`, `&mut`) để đọc hoặc thay đổi mà
>   không lấy chúng đi.
