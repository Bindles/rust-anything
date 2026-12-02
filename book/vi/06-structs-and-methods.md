<!-- i18n: source=c739cd00 status=draft -->

# Struct và phương thức

<div class="lede">

Số và văn bản chưa đủ cho hầu hết các chương trình. Một tài khoản ngân hàng có chủ tài khoản và số
dư. Một cuốn sách có tên sách và số trang. *Struct* cho phép bạn gom các giá trị có liên quan vào
dưới một cái tên, rồi gắn hành vi cho nó.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách định nghĩa một struct và tạo giá trị của nó.
> - Cách in một struct ra để gỡ lỗi.
> - Cách thêm phương thức và hàm liên kết bằng `impl`.
> - `&self`, `&mut self` và `self` liên quan thế nào đến quyền sở hữu và việc mượn.

## Gom dữ liệu vào một struct

**Struct** là một kiểu do chính bạn thiết kế. Bạn liệt kê các **trường** (field) của nó, mỗi trường
có một tên và một kiểu.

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

**Kết quả**

``` text
The Rust Programming Language has 560 pages
finished? false
```

Để tạo một giá trị, bạn viết tên struct rồi gán giá trị cho từng trường, theo thứ tự nào cũng được.
Để truy cập một trường, bạn dùng dấu chấm.

Muốn thay đổi một trường, cả biến phải là `mut`. Rust không cho bạn đánh dấu riêng từng trường là có
thể thay đổi.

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

**Kết quả**

``` text
Dune (412 pages) finished: true
```

Khi một biến có cùng tên với trường, bạn chỉ cần viết tên đó một lần. Đây gọi là *khởi tạo trường
rút gọn* (field init shorthand):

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

**Kết quả**

``` text
(3, 4)
```

### Struct sở hữu các trường của nó

Một struct *sở hữu* các giá trị bên trong nó. `Book` ở trên sở hữu chuỗi `title`. Khi `Book` bị hủy,
`title` cũng bị hủy theo. Mọi quy tắc trong [Chương 4](04-ownership.md) đều áp dụng: di chuyển một
struct là di chuyển mọi thứ bên trong nó, và một struct chỉ là `Copy` nếu bạn yêu cầu điều đó và mọi
trường của nó đều là `Copy`.

## In một struct

Nếu bạn thử `println!("{}", book)`, nó sẽ không biên dịch được, vì Rust không biết bạn muốn một
`Book` trông như thế nào. Để gỡ lỗi, hãy thêm một dòng phía trên struct: `#[derive(Debug)]`. Dòng
này nhờ trình biên dịch viết mã giúp bạn. Sau đó dùng `{:?}`, hoặc `{:#?}` để có một bản trải ra
trên nhiều dòng.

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

**Kết quả**

``` text
Book { title: "Dune", pages: 412 }
Book {
    title: "Dune",
    pages: 412,
}
Dune / 412
```

## Phương thức

**Phương thức** (method) là một hàm thuộc về một struct. Bạn viết các phương thức bên trong một khối
`impl` (viết tắt của *implementation*, tức phần triển khai). Tham số đầu tiên của một phương thức
luôn là `self`, đại diện cho giá trị mà phương thức được gọi trên đó.

> **Đoán trước đã.**
>
> Đoạn mã này có một phương thức tên là `area`. Trước khi chạy, hãy tự tính xem nó in ra gì. Nhìn ba
> cách viết `self`. Bạn nghĩ mỗi cách có nghĩa là gì?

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

**Kết quả**

``` text
area = 1500
can hold small? true
after grow: 35 x 55
```

Bạn gọi một phương thức bằng dấu chấm: `big.area()`. Rust tự truyền `big` vào làm `self` cho bạn. Ba
dạng của `self` chính là các quy tắc về quyền sở hữu trong một hình hài mới:

| Cách viết   | Ý nghĩa                          | Chương |
|-------------|----------------------------------|--------|
| `&self`     | Mượn giá trị để **đọc** nó.      | 5      |
| `&mut self` | Mượn giá trị để **thay đổi** nó. | 5      |
| `self`      | **Lấy** giá trị. Bên gọi mất nó. | 4      |

Hầu hết các phương thức dùng `&self`. Hãy dùng `&mut self` khi phương thức thay đổi giá trị, còn
`self` thì ít khi dùng: ví dụ khi một phương thức biến một giá trị thành một thứ khác.

## Hàm liên kết

Một hàm trong khối `impl` **không có** `self` là một *hàm liên kết* (associated function). Bạn gọi
nó bằng `::` và tên của kiểu. Ví dụ quen thuộc nhất là hàm tạo ra một giá trị, thường đặt tên là
`new`. Bạn đã dùng một hàm như vậy rồi: `String::from`.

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

**Kết quả**

``` text
Rectangle { width: 3, height: 4 } Rectangle { width: 5, height: 5 }
3 x 5
```

Bạn có thể có bao nhiêu khối `impl` tùy thích. Chúng hữu ích để gom các hàm có liên quan lại với
nhau.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Python:** `&self` giống `self`, nhưng Rust đánh dấu rõ phương thức chỉ đọc, thay đổi hay lấy
>   đi giá trị. Không có `__init__`: struct được tạo bằng chính các trường của nó, và `new` chỉ là
>   một quy ước.
> - **JavaScript và Java:** Rust không có class và không có kế thừa. Struct chứa dữ liệu, còn `impl`
>   thêm phương thức. Để chia sẻ hành vi giữa các kiểu, bạn sẽ dùng *trait* trong [Chương
>   10](10-traits-and-generics.md).
> - **C và C++:** struct giống struct của C, còn `impl` giống các hàm thành viên. Không có con trỏ
>   ẩn: `&self` được viết ra tường minh.

## Tuple struct

Một struct cũng có thể có các trường không tên. Cách này tiện khi cái tên cho cả thứ đó có ích, còn
tên cho từng phần thì không.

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

**Kết quả**

``` text
2.5 m
rgb(255, 165, 0)
```

`Meters` và một `f64` thông thường là hai kiểu khác nhau, nên bạn không thể truyền một con số trần
vào chỗ cần một khoảng cách.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này định nghĩa một `Counter` với phương thức `increment`, rồi dùng nó. Hãy sắp xếp
> các dòng theo đúng thứ tự.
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

## Thử xem

> **Thử xem.**
>
> 1.  Thêm `#[derive(Debug)]` vào `Book` và in nó bằng `{:#?}`.
> 2.  Thêm vào `Book` một phương thức `fn is_long(&self) -> bool` trả về `true` khi sách dài hơn 500
>     trang.
> 3.  Cho `grow` nhận `&self` thay vì `&mut self` rồi đọc lỗi.
> 4.  Thêm `fn finish(&mut self)` vào `Book`, đặt `finished` thành `true`.

## Tự làm

> **Tự làm.**
>
> Hãy xây dựng một struct `BankAccount` với `owner: String` và `balance: i64`.
>
> - `BankAccount::new(owner: &str) -> BankAccount` bắt đầu với số dư `0`. (Dùng
>   `owner.to_string()`.)
> - `deposit(&mut self, amount: i64)` cộng thêm vào số dư.
> - `withdraw(&mut self, amount: i64) -> bool` trừ đi và chỉ trả về `true` nếu đủ tiền. Nếu không,
>   nó không thay đổi gì và trả về `false`.
> - `describe(&self) -> String` trả về văn bản như `Ada: 80`. (Dùng `format!("{}: {}", ...)`, hoạt
>   động giống `println!` nhưng trả về một `String`.)
>
> Hãy tạo một tài khoản, nạp tiền vài lần và thử một lần rút không thành công, rồi in các kết quả
> ra.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Phương thức và hàm liên kết khác nhau ở điểm nào?
> 2.  Tham số đầu tiên có ba dạng nào, và mỗi dạng có ý nghĩa gì với quyền sở hữu?
> 3.  Bạn thêm gì phía trên một struct để `{:?}` dùng được?
> 4.  Bạn có thể cho riêng một trường của struct có thể thay đổi không?
> 5.  *Từ [Chương 5](05-borrowing.md):* Vì sao bạn không thể gọi `big.grow(5)` nếu `big` được tạo
>     bằng `let` thường?
> 6.  *Từ [Chương 4](04-ownership.md):* Nếu một hàm nhận `book: Book` theo giá trị, biến của bạn sẽ
>     ra sao?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-06-structs-and-methods)

> **Tóm tắt.**
>
> - Một struct gom các trường có tên thành một kiểu. Nó sở hữu những gì bên trong nó.
> - `#[derive(Debug)]` cho phép bạn in nó bằng `{:?}` và `{:#?}`.
> - Phương thức nằm trong các khối `impl`. `&self` đọc, `&mut self` thay đổi, `self` lấy đi.
> - Các hàm không có `self`, như `new`, được gọi bằng `::`.
