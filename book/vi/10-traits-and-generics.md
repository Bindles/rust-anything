<!-- i18n: source=35654892 status=draft -->

# Trait và kiểu tổng quát, một cách nhẹ nhàng

<div class="lede">

Cho đến giờ, mỗi hàm đều làm việc với một kiểu cụ thể. Thường thì bạn muốn cùng một đoạn mã chạy
được với nhiều kiểu: tìm phần tử lớn nhất trong bất kỳ danh sách nào mà các phần tử so sánh được với
nhau, hoặc in ra bất cứ thứ gì có thể tự nói tên của mình. Kiểu tổng quát và trait là cách Rust làm
điều đó. Ở đây chúng ta chỉ đi bước đầu tiên, thật nhẹ nhàng.

</div>

> **Bạn sẽ học được gì.**
>
> - Hàm tổng quát (generic) là gì, và `T` nghĩa là gì.
> - Trait là gì, và cách triển khai một trait cho kiểu của riêng bạn.
> - Cách nói “bất kỳ kiểu nào làm được việc này” bằng một ràng buộc trait (trait bound).
> - Những trait bạn sẽ dùng suốt: `Debug`, `Display`, `Clone`, `PartialEq`.
> - Trình biên dịch muốn nói gì khi nhắc đến một *thời gian sống (lifetime)*, và tạm thời nên làm gì
>   với nó.

## Bạn đã dùng kiểu tổng quát rồi

Hãy nhìn lại: `Vec<i32>`, `Option<String>`, `HashMap<&str, u32>`. Phần trong dấu ngoặc nhọn là một
*tham số kiểu*. `Vec<T>` là một định nghĩa duy nhất dùng được cho mọi `T`. Đó là một kiểu **tổng
quát**.

Bạn cũng có thể tự viết hàm tổng quát. Hãy bắt đầu với một hàm tìm số lớn nhất trong một danh sách,
chỉ cho `i32`:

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

**Kết quả**

``` text
9
```

Để hàm chạy được với mọi kiểu, hãy thay `i32` bằng một tham số kiểu `T`:

> **Đoán trước đã.**
>
> Chúng ta đổi `i32` thành `T` và không đổi gì khác. Nó có biên dịch được không? Việc so sánh hai
> giá trị của một kiểu chưa biết có thể có vấn đề gì?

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

**Trình biên dịch nói gì**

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

`T` có thể là *bất kỳ* kiểu nào, và không phải kiểu nào cũng so sánh được bằng `>`. Một kiểu đại
diện cho “bất cứ thứ gì” thì không làm được gì cả, cho đến khi bạn nói nó phải làm được những việc
gì. Dòng gợi ý của trình biên dịch chỉ rõ cách làm: **ràng buộc `T` bằng một trait**.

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

**Kết quả**

``` text
9
1.5
zebra
```

Giờ một hàm duy nhất chạy được với số nguyên, số thực và văn bản. `T: PartialOrd` đọc là “bất kỳ
kiểu `T` nào có thể so sánh thứ tự”. Điều kiện đó là một **ràng buộc trait (trait bound)**.

## Trait: hành vi dùng chung

Một **trait** là một danh sách những việc một kiểu làm được. Nó là một lời hứa: *bất kỳ kiểu nào
triển khai trait này đều có những phương thức này.* Nếu bạn đã biết interface trong Java, C# hay
TypeScript thì trait rất giống chúng.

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

**Kết quả**

``` text
Woof!
Tom says meow
```

`trait Speak { ... }` liệt kê chữ ký của phương thức. `impl Speak for Dog { ... }` nói rằng “`Dog`
giữ lời hứa đó” và đưa ra phần thân. Một kiểu có thể triển khai nhiều trait.

Bây giờ hãy viết một hàm nhận **bất kỳ** kiểu nào triển khai `Speak`:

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

**Kết quả**

``` text
Listen: Woof!
Listen: Beep.
Beep. Beep.
```

`&impl Speak` và `<T: Speak>` có cùng ý nghĩa. Cách thứ nhất ngắn hơn, cách thứ hai linh hoạt hơn.
Rust biến mỗi cách thành mã máy được chuyên biệt hóa cho từng kiểu mà bạn thực sự dùng, nên không có
bước tra cứu lúc chạy, và tốc độ ngang với một hàm bạn tự viết tay cho từng kiểu. Cái giá phải trả
nằm ở lúc biên dịch: nhiều mã cần biên dịch hơn và chương trình lớn hơn. (Rust cũng có cách quyết
định ở lúc chạy. Để dành cho sau.)

Một trait có thể có một phương thức *mặc định*, mà các kiểu có thể dùng nguyên như vậy hoặc thay
thế:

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

**Kết quả**

``` text
Hello, Ada!
```

## Những trait bạn sẽ dùng mỗi ngày

Thư viện chuẩn định nghĩa rất nhiều trait. Một vài trait xuất hiện trong gần như mọi chương trình.

| Trait        | Nó cho bạn gì                                                    | Cách có được                       |
|--------------|------------------------------------------------------------------|------------------------------------|
| `Debug`      | In bằng `{:?}`                                                   | `#[derive(Debug)]`                 |
| `Clone`      | `.clone()`                                                       | `#[derive(Clone)]`                 |
| `Copy`       | Sao chép thay vì di chuyển (các kiểu nhỏ, chỉ nằm trên ngăn xếp) | `#[derive(Clone, Copy)]`           |
| `PartialEq`  | `==` và `!=`                                                     | `#[derive(PartialEq)]`             |
| `PartialOrd` | `<`, `>`, v.v.                                                   | `#[derive(PartialEq, PartialOrd)]` |
| `Display`    | In bằng `{}`                                                     | Bạn tự viết                        |

`derive` nhờ trình biên dịch viết phần triển khai giúp bạn. Đây là một kiểu có nhiều trait được dẫn
xuất:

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

**Kết quả**

``` text
Point { x: 1, y: 2 } Point { x: 1, y: 2 }
equal? true
moved? no: Point is Copy, so a is still usable: 1
```

Vì `Point` là `Copy`, nên `let b = a;` sao chép chứ không di chuyển (so sánh với [Chương
4](04-ownership.md)).

`Display` không thể dẫn xuất, vì chỉ bạn mới biết kiểu của mình nên trông như thế nào. Không có nó,
`println!("{}", p)` là một lỗi:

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

**Trình biên dịch nói gì**

``` text
error[E0277]: `Point` doesn't implement `std::fmt::Display`
 --> src/main.rs:8:20
  |
8 |     println!("{}", p);
  |               --   ^ `Point` cannot be formatted with the default formatter
```

Vậy hãy tự viết nó:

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

**Kết quả**

``` text
(1, 2)
(1, 2)
```

Hình dạng của `fmt` luôn giống nhau: bạn ghi vào `f` bằng `write!`. Còn một món quà thêm: bất cứ thứ
gì triển khai `Display` đều có sẵn `.to_string()` miễn phí.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Java, C#, TypeScript:** trait giống một interface. Khác biệt: một kiểu nhận trait qua một khối
>   `impl` riêng, và bạn có thể triển khai trait của chính mình cho một kiểu của thư viện chuẩn.
> - **Python:** trait giống một protocol hoặc một lớp cơ sở trừu tượng. `Display` là `__str__`,
>   `Debug` là `__repr__`, `PartialEq` là `__eq__`.
> - **C++:** kiểu tổng quát giống template, với một điểm khác: ràng buộc trait được kiểm tra ngay
>   khi hàm được viết, chứ không phải ở mỗi lần dùng, nên thông báo lỗi ngắn gọn. (Concept của C++20
>   cũng làm điều tương tự.)
> - **Go:** giống interface, nhưng một kiểu phải nói rõ nó triển khai những trait nào.

## Cái nhìn đầu tiên về thời gian sống

Chẳng bao lâu nữa bạn sẽ gặp một lỗi về *thời gian sống (lifetime)*. Tốt hơn là thấy nó ở đây, với
một lời giải thích bình tĩnh, còn hơn là gặp nó sau này khi đang vội.

> **Để sau.**
>
> Thời gian sống là một chủ đề lớn hơn, và cuốn sách này không cần nhiều hơn trang này. Khi mới học,
> bạn sẽ hiếm khi phải tự viết chúng.

Đây là một hàm trả về chuỗi dài hơn trong hai chuỗi:

**src/main.rs**

``` rust
fn longest(a: &str, b: &str) -> &str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Trình biên dịch nói gì**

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

Hàm này trả về một tham chiếu. Một tham chiếu phải trỏ tới thứ gì đó còn sống đủ lâu ([Chương
5](05-borrowing.md)). Trình biên dịch cần biết: kết quả mượn từ `a` hay từ `b`? Bạn nói cho nó biết
bằng một **tên thời gian sống**, viết là `'a`. Nó có nghĩa: “kết quả không sống lâu hơn các đầu vào
mà nó đến từ đó.”

**src/main.rs**

``` rust
fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() { a } else { b }
}

fn main() {
    println!("{}", longest("hello", "hi"));
}
```

**Kết quả**

``` text
hello
```

Thời gian sống là khoảng thời gian một tham chiếu còn hợp lệ, và `'a` chỉ là tên của nó. Trong một
chữ ký hàm, nó là một nhãn nối các tham chiếu đi vào với tham chiếu đi ra. Nó không làm thay đổi
việc bất cứ thứ gì sống bao lâu. Nó chỉ cho trình biên dịch biết chúng liên quan với nhau thế nào,
để nó kiểm tra được mã của bạn. Khi trình biên dịch đòi một nhãn, hãy thêm nhãn mà nó gợi ý, như ở
trên. Nếu một hàm có đúng một tham chiếu trong các đầu vào (hoặc là một phương thức nhận `&self`),
trình biên dịch sẽ tự điền nhãn giúp bạn. Đó là lý do `first_word(s: &str) -> &str` ở [Chương
5](05-borrowing.md) biên dịch được mà không cần nhãn.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này định nghĩa một trait `Area`, triển khai nó cho `Square`, và in ra một diện tích.
> Hãy sắp xếp các dòng theo thứ tự.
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

## Thử xem

> **Thử xem.**
>
> 1.  Thêm một kiểu thứ ba triển khai `Speak` rồi gọi `announce` trên nó.
> 2.  Thêm `#[derive(Debug)]` vào `Robot` và in nó bằng `{:?}`.
> 3.  Sửa `Point` để `a == b` là sai, rồi dẫn xuất `PartialOrd` và thử `a < b`.
> 4.  Trong `longest`, xóa `<'a>` đi và đọc lại lỗi. Giờ `help:` nói gì?

## Tự làm

> **Tự làm.**
>
> Viết một trait `Shape` với một phương thức `fn area(&self) -> f64` và một phương thức
> `fn name(&self) -> String`. Cài đặt nó cho `Circle { radius: f64 }` và `Rect { w: f64, h: f64 }`.
> Viết một hàm tổng quát `fn describe<T: Shape>(shape: &T) -> String` trả về văn bản dạng
> `circle: 78.5`.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  `T` trong `fn largest<T: PartialOrd>` đại diện cho gì? `: PartialOrd` thêm vào điều gì?
> 2.  Trait là gì, trong một câu?
> 3.  `Debug` và `Display` khác nhau thế nào? Cái nào có thể dẫn xuất?
> 4.  `#[derive(Clone, Copy)]` thay đổi điều gì ở một struct?
> 5.  Một thời gian sống như `'a` cho trình biên dịch biết điều gì?
> 6.  *Từ [Chương 7](07-enums-and-match.md):* `Option<T>` là gì?
> 7.  *Từ [Chương 4](04-ownership.md):* Di chuyển và sao chép khác nhau thế nào?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-10-traits-and-generics)

> **Tóm tắt.**
>
> - Một hàm hoặc kiểu tổng quát dùng một tham số kiểu, chẳng hạn `T`, để làm việc với nhiều kiểu.
> - Trait là một tập hợp phương thức mà một kiểu hứa sẽ có. `impl Trait for Type` giữ lời hứa đó.
> - Một ràng buộc trait (`T: Speak` hoặc `&impl Speak`) nói rằng một kiểu tổng quát phải làm được
>   những gì.
> - `derive` viết giúp bạn các trait thông dụng. `Display` thì bạn tự viết.
> - Một nhãn thời gian sống như `'a` nối các tham chiếu đi vào với tham chiếu đi ra.
