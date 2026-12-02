<!-- i18n: source=e6fe90b8 status=draft -->

# Tham chiếu và việc mượn

<div class="lede">

Chương trước kết thúc bằng một vấn đề: trao một giá trị cho một hàm nghĩa là mất nó. Cách giải quyết
là để hàm *mượn* giá trị thay vì lấy nó. Việc mượn chỉ có một quy tắc đơn giản, và hầu hết các lỗi
về mượn mà bạn sẽ gặp đều đến từ việc phá vỡ quy tắc đó.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách `&` cho phép mã nhìn vào một giá trị mà không sở hữu nó.
> - Cách `&mut` cho phép mã thay đổi một giá trị đang được mượn, và vì sao tại một thời điểm chỉ
>   được có một tham chiếu như vậy.
> - Quy tắc: nhiều người đọc, hoặc một người ghi, không bao giờ cả hai.
> - Slice là gì, và vì sao `&str` là kiểu đúng cho các tham số văn bản.

## Việc mượn: nhìn, đừng lấy

Một **tham chiếu** (reference) là một địa chỉ mà bạn có thể lần theo để tới một giá trị do người
khác sở hữu. Bạn tạo nó bằng `&`. Việc tạo một tham chiếu được gọi là **mượn** (borrowing): giống
như mượn một cuốn sách ở thư viện, bạn được dùng nó, và bạn phải trả lại. Bạn không sở hữu nó.

Hãy so sánh chương trình này với chương trình vụng về ở cuối [Chương 4](04-ownership.md):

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

**Kết quả**

``` text
'Ada Lovelace' has 12 bytes
```

Hai dấu nhỏ làm hết mọi việc. `&name` trong lời gọi *cho hàm mượn* `name`. `s: &String` trong chữ ký
nói rằng tham số là một tham chiếu tới một `String`. Khi `length` kết thúc, `s` ra khỏi phạm vi,
nhưng nó không sở hữu văn bản, nên không có gì bị hủy. Sau lời gọi, `main` vẫn sở hữu `name` và có
thể in nó.

Từ *mượn* rất chính xác. Chủ sở hữu vẫn là chủ sở hữu suốt thời gian đó.

## Thay đổi một giá trị đang được mượn

> **Đoán trước đã.**
>
> Hàm này cố thêm một dấu chấm than vào chuỗi đang được mượn. Nó có biên dịch được không?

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

**Trình biên dịch nói gì**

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

Một tham chiếu `&` thông thường là chỉ đọc, giống như một biến là bất biến (không thể thay đổi) trừ
khi bạn viết `mut`. Để thay đổi một giá trị đang được mượn, bạn cần một **tham chiếu khả biến**
(mutable reference, tức tham chiếu cho phép thay đổi), `&mut`. Biến, lời gọi và tham số đều phải nói
rõ điều đó:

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

**Kết quả**

``` text
hi!!
```

Ba chỗ nói `mut`: biến (`let mut s`), lời gọi (`&mut s`) và tham số (`&mut String`). Đó là cố ý.
Người đọc chỉ cần nhìn lời gọi cũng thấy `s` có thể thay đổi.

## Quy tắc: nhiều người đọc, hoặc một người ghi

Đây là quy tắc làm cho các tham chiếu của Rust an toàn. Tại bất kỳ thời điểm nào, bạn có thể có:

- **bao nhiêu tham chiếu `&` tùy ý** (những người đọc), **hoặc**
- **đúng một tham chiếu `&mut`** (một người ghi),

và không bao giờ có cả hai cùng lúc.

Ý tưởng này giống một tấm bảng thông báo. Nhiều người có thể cùng đọc nó. Khi một người đang sơn lại
tấm bảng, không ai khác nên đọc hay sơn nó, vì họ sẽ thấy một mớ lộn xộn. Rust kiểm tra quy tắc này
lúc biên dịch chương trình, nên nó không tốn gì lúc chạy.

Hãy thử phá vỡ nó. (Hình 10 cho thấy ý tưởng trước.)

<figure>
<img src="figures/borrow-timeline.svg"
alt="Hình 10. Bạn được làm gì với v, từng dòng một. Khi tham chiếu first còn sống (dòng thứ hai và thứ ba của ví dụ), v có thể được đọc nhưng không thể bị thay đổi. Sau lần dùng cuối cùng của first, v lại dùng được đầy đủ." />
<figcaption aria-hidden="true"><strong>Hình 10.</strong> Bạn được làm gì với v, từng dòng một. Khi
tham chiếu first còn sống (dòng thứ hai và thứ ba của ví dụ), v có thể được đọc nhưng không thể bị
thay đổi. Sau lần dùng cuối cùng của first, v lại dùng được đầy đủ.</figcaption>
</figure>

> **Đoán trước đã.**
>
> `first` là một tham chiếu tới phần tử đầu tiên của `v`. Sau đó `v` bị thay đổi, rồi `first` được
> in. Nó có biên dịch được không? Nếu bạn nghĩ là không, trình biên dịch đổ lỗi cho dòng nào?

**src/main.rs**

``` rust
fn main() {
    let mut v = vec![1, 2, 3];
    let first = &v[0];
    v.push(4);
    println!("{first}");
}
```

**Trình biên dịch nói gì**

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

Vì sao điều này nguy hiểm? `push` có thể cần thêm chỗ, nên nó có thể chuyển toàn bộ các số sang một
nơi mới trong bộ nhớ và giải phóng nơi cũ. Khi đó `first` sẽ trỏ vào bộ nhớ đã được giải phóng.
Trong C hoặc C++, đoạn mã này biên dịch được và đôi khi làm chương trình bị sập. Trong Rust, chương
trình này không thể được dựng.

Lỗi lại kể một câu chuyện qua ba dòng: nơi người đọc được tạo (dòng 3), nơi người ghi cố bắt đầu
(dòng 4), và nơi người đọc **được dùng lại** (dòng 5). Dòng cuối là dòng quan trọng. Một lần mượn
kéo dài từ nơi nó được tạo đến **lần dùng cuối cùng** của nó, chứ không phải đến hết khối. Hãy
chuyển `println!` lên trên `push` và chương trình sẽ biên dịch được:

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

**Kết quả**

``` text
1
[1, 2, 3, 4]
```

Hai người ghi cùng lúc cũng vi phạm chính quy tắc đó:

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

**Trình biên dịch nói gì**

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

> **Hình ảnh cần nhớ.**
>
> **Hãy hình dung mỗi biến có các quyền hạn (permissions).** Một biến có `mut` và đang sở hữu giá
> trị thì có thể *đọc*, *ghi* và *sở hữu*. Khi một tham chiếu `&` tới nó còn sống, nó mất quyền ghi,
> và cả quyền trao giá trị đi (di chuyển hoặc hủy nó). Khi một tham chiếu `&mut` còn sống, nó mất
> mọi quyền hạn cho đến khi tham chiếu đó xong việc. Khi lần dùng cuối cùng của một tham chiếu đã
> qua, các quyền hạn quay trở lại.
>
> Cách nghĩ này đến từ một nghiên cứu tại Đại học Brown, trong đó những người đọc một chương dạy
> quyền sở hữu thông qua các quyền hạn của biến đạt điểm cao hơn trong một bài kiểm tra về quyền sở
> hữu so với những người đọc chương gốc (Crichton, Gray và Krishnamurthi, 2023). Chúng ta dùng nó
> theo cùng cách trong hình ở trên.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **C và C++:** một tham chiếu của Rust giống một con trỏ hoặc một tham chiếu của C++, trừ việc nó
>   luôn hợp lệ và trình biên dịch kiểm tra quy tắc ở trên. Các lỗi mà nó ngăn được là iterator bị
>   vô hiệu, dùng sau khi giải phóng (use after free) và tranh chấp dữ liệu (data race).
> - **Python, JavaScript, Java:** ở đó mọi biến đối tượng vốn đã là một tham chiếu, và ai cũng có
>   thể thay đổi đối tượng bất cứ lúc nào. Rust bắt bạn nói rõ ai được thay đổi cái gì, và kiểm tra
>   điều đó.

## Một tham chiếu không thể sống lâu hơn chủ sở hữu của nó

Còn một bảo đảm nữa. Một tham chiếu không bao giờ được trỏ tới thứ đã bị hủy.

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

**Trình biên dịch nói gì**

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

`x` chỉ tồn tại bên trong cặp ngoặc nhọn trong cùng. Khi khối kết thúc, `x` bị hủy. Khi đó `r` sẽ
trỏ vào hư không. Rust từ chối chương trình này. Trong C, nó biên dịch được và in ra rác, hoặc làm
chương trình sập.

## Slice: một ô cửa nhìn vào dữ liệu

Một **slice** là một tham chiếu tới một phần của một dãy (một danh sách hoặc một đoạn văn bản). Nó
giữ một con trỏ tới điểm bắt đầu và một độ dài, và nó không sở hữu gì.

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

**Kết quả**

``` text
hello|world
[20, 30, 40]
```

`&text[0..5]` nghĩa là “các byte từ 0 đến 5, không tính 5”. Kiểu của `hello` là `&str`: *một mẩu văn
bản được mượn*. Kiểu của `middle` là `&[i32]`: *một mẩu được mượn của một mảng `i32`*.

Slice sửa được một lỗi có thật. Đây là một hàm tìm từ đầu tiên bằng cách trả về **vị trí** của dấu
cách đầu tiên:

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

**Kết quả**

``` text
end = 5, but s is now ""
```

Chương trình biên dịch được, và nó sai. `end` là một con số không có liên kết nào với `s`, nên nó
vẫn là `5` sau khi `s` bị xóa sạch. Dùng nó để cắt `s` sẽ bị panic, vì `5` nằm quá cuối của một
chuỗi rỗng. Trình biên dịch không thể biết rằng `5` thuộc về `s`. Hãy trả về một slice thay vào đó:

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

**Trình biên dịch nói gì**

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

Bây giờ chính quy tắc ở trên bắt được lỗi. `word` là một người đọc của `s`, còn `clear` là một người
ghi, trong khi người đọc vẫn sắp được dùng. Một sai sót từng âm thầm nay thành một lỗi biên dịch,
kèm thông báo cho bạn biết vì sao.

(Trong hàm này, `&s[..i]` nghĩa là “từ đầu đến `i`”. Kiểu trả về `&str` có một liên kết ẩn với tham
số: kết quả mượn từ `s`. Trình biên dịch tự điền liên kết đó trong các trường hợp đơn giản như thế
này. Chúng ta sẽ nói thêm ở [Phụ lục D](a4-next-steps.md).)

### Dùng `&str` cho các tham số văn bản

Các chuỗi literal, như `"hello"`, có kiểu `&str`: chúng là các slice trỏ vào chính chương trình.
Kiểu đầy đủ của chúng là `&'static str`, trong đó `'static` nghĩa là văn bản tồn tại suốt thời gian
chương trình chạy. Một hàm nhận `&str` chấp nhận một literal, một phần của một `String`, và cả một
`String` được mượn bằng `&`:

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

**Kết quả**

``` text
LITERAL
RUST
RU
```

Vì vậy, với các tham số mà bạn chỉ đọc, hãy ưu tiên `&str` hơn `&String`, và `&[T]` hơn `&Vec<T>`.
Hàm của bạn dùng được ở nhiều nơi hơn mà không tốn thêm gì.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này cho một hàm mượn một `String`, hàm thêm một từ vào cuối, rồi chương trình in nó.
> Hãy sắp xếp các dòng theo thứ tự.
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

## Thử xem

> **Thử xem.**
>
> 1.  Trong ví dụ `first` và `push`, chuyển `v.push(4)` lên trên `let first = &v[0];`. Nó có biên
>     dịch được không? Vì sao?
> 2.  Tạo hai tham chiếu `&` tới cùng một `String` cùng lúc và in cả hai. Cách này chạy được. Vì sao
>     nó không phá vỡ quy tắc?
> 3.  Tạo một `&` và một `&mut` tới cùng một giá trị, rồi dùng cả hai. Đọc lỗi.
> 4.  Truyền một slice của một mảng cho một hàm có tham số `numbers: &[i32]`.

## Tự làm

> **Tự làm.**
>
> Viết `fn longest_word(text: &str) -> &str`, trả về từ dài nhất trong một văn bản. Dùng
> `text.split_whitespace()` để duyệt qua các từ. Sau đó gọi nó với một literal và với một `String`.
>
> Viết `fn make_loud(s: &mut String)`, biến văn bản thành chữ hoa ngay tại chỗ. (Dùng
> `*s = s.to_uppercase();`. Dấu `*` nghĩa là “giá trị mà `s` trỏ tới”.)

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Khác biệt giữa `&` và `&mut` là gì?
> 2.  Hãy phát biểu quy tắc về việc mượn trong một câu.
> 3.  Vì sao `let first = &v[0]; v.push(4); println!("{first}");` là một lỗi?
> 4.  Kiểu của `"hello"` là gì?
> 5.  Vì sao `fn count(text: &str)` tốt hơn `fn count(text: &String)`?
> 6.  *Từ [Chương 4](04-ownership.md):* Sau `let b = a;`, với `a` là một `String`, vì sao bạn không
>     in được `a`?
> 7.  *Từ [Chương 3](03-functions-and-control-flow.md):* Một hàm trả về gì nếu dòng cuối của nó là
>     `x + 1;`?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-05-borrowing)

> **Tóm tắt.**
>
> - `&x` mượn mà không sở hữu. `&mut x` mượn kèm quyền thay đổi.
> - Nhiều người đọc, hoặc một người ghi, không bao giờ cả hai. Một lần mượn kéo dài đến lần dùng
>   cuối cùng của nó.
> - Một tham chiếu không bao giờ có thể sống lâu hơn giá trị mà nó trỏ tới.
> - Một slice (`&str`, `&[T]`) là một ô cửa được mượn, nhìn vào một dãy.
> - **Hình ảnh cần nhớ:** mỗi biến có các quyền hạn (đọc, ghi, sở hữu), và việc mượn lấy đi một vài
>   quyền trong đó cho đến khi xong.
