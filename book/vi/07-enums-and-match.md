<!-- i18n: source=5a18260a status=draft -->

# Enum, Option và match

<div class="lede">

Một struct nói rằng “một giá trị có *cái này và cái này và cái này*”. Một enum nói rằng “một giá trị
là *cái này hoặc cái kia hoặc cái nọ*”. Cùng với `match`, enum là cách Rust diễn đạt những điều mà
các ngôn ngữ khác để cho `null`, các cờ hiệu và các dòng chú thích gánh.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách định nghĩa một enum, có và không có dữ liệu bên trong.
> - `match` chọn hành động thế nào, và vì sao nó phải bao quát mọi trường hợp.
> - `Option` là gì, và Rust tránh `null` bằng cách nào.
> - `if let` xử lý một trường hợp duy nhất ra sao.

## Chọn giữa các loại

Một số giá trị có vài loại riêng biệt. Đèn giao thông là đỏ, vàng hoặc xanh. Một đồng xu là penny,
nickel, dime hoặc quarter. Một **enum** (viết tắt của *enumeration*, tức liệt kê) liệt kê các loại
đó. Mỗi loại được gọi là một **biến thể** (variant).

**src/main.rs**

``` rust
enum Light {
    Red,
    Yellow,
    Green,
}

fn describe(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        Light::Yellow => "slow down",
        Light::Green => "go",
    }
}

fn main() {
    println!("{}", describe(Light::Red));
    println!("{}", describe(Light::Yellow));
    println!("{}", describe(Light::Green));
}
```

**Kết quả**

``` text
stop
slow down
go
```

Bạn viết một biến thể bằng tên enum và `::`, ví dụ `Light::Red`. Một giá trị kiểu `Light` luôn là
đúng một trong ba biến thể, không bao giờ là hai, và không bao giờ là thứ gì khác.

## match

`match` so sánh một giá trị với một danh sách các **mẫu** (pattern), từ trên xuống dưới. Mẫu đầu
tiên khớp sẽ chạy mã của nó (Hình 11). Mỗi dòng được gọi là một *nhánh*: một mẫu, `=>` và một biểu
thức. Bản thân `match` cũng là một biểu thức, nên nó cho ra một giá trị.

<figure>
<img src="figures/match.svg"
alt="Hình 11. Cách match lựa chọn. Nó thử giá trị với từng mẫu từ trên xuống dưới, và mẫu đầu tiên khớp sẽ thắng. Nếu thiếu một trường hợp, mã sẽ không biên dịch được." />
<figcaption aria-hidden="true"><strong>Hình 11.</strong> Cách match lựa chọn. Nó thử giá trị với
từng mẫu từ trên xuống dưới, và mẫu đầu tiên khớp sẽ thắng. Nếu thiếu một trường hợp, mã sẽ không
biên dịch được.</figcaption>
</figure>

### match phải bao quát mọi trường hợp

> **Đoán trước đã.**
>
> `match` này không có nhánh nào cho `Dime`. Bạn nghĩ trình biên dịch sẽ làm gì?

**src/main.rs**

``` rust
enum Coin {
    Penny,
    Nickel,
    Dime,
}

fn cents(c: Coin) -> u32 {
    match c {
        Coin::Penny => 1,
        Coin::Nickel => 5,
    }
}

fn main() {
    println!("{}", cents(Coin::Dime));
}
```

**Trình biên dịch nói gì**

``` text
error[E0004]: non-exhaustive patterns: `Coin::Dime` not covered
  --> src/main.rs:8:11
   |
 8 |     match c {
   |           ^ pattern `Coin::Dime` not covered
```

Chương trình bị từ chối. Một `match` phải **đầy đủ** (exhaustive): mọi giá trị có thể có đều cần một
nhánh. Đây là một món quà. Khi sau này bạn thêm một biến thể mới vào enum, trình biên dịch chỉ cho
bạn thấy mọi `match` trong chương trình giờ đã có lỗ hổng (trừ khi nó kết thúc bằng nhánh `_`, thứ
che giấu vấn đề). Bạn không thể quên một chỗ nào.

Để nói “mọi trường hợp còn lại”, hãy dùng mẫu `_`:

**src/main.rs**

``` rust
fn main() {
    for n in [0, 1, 7, 15, 42] {
        let kind = match n {
            0 => "zero",
            1 | 2 | 3 => "small",
            4..=10 => "medium",
            x if x % 2 == 0 => "big and even",
            _ => "big and odd",
        };
        println!("{n}: {kind}");
    }
}
```

**Kết quả**

``` text
0: zero
1: small
7: medium
15: big and odd
42: big and even
```

Ở đây có vài mẫu mới: `1 | 2 | 3` nghĩa là “1 hoặc 2 hoặc 3”, `4..=10` là một khoảng, còn
`x if x % 2 == 0` gán giá trị vào `x` và thêm một điều kiện (gọi là *điều kiện kèm*, guard). `_`
khớp với mọi thứ.

## Biến thể mang dữ liệu

Sức mạnh thật sự nằm ở chỗ một biến thể có thể chứa giá trị. Mỗi biến thể có thể chứa những thứ khác
nhau.

**src/main.rs**

``` rust
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Say(String),
}

fn run(cmd: Command) {
    match cmd {
        Command::Quit => println!("bye"),
        Command::Move { x, y } => println!("moving by {x},{y}"),
        Command::Say(text) => println!("saying: {text}"),
    }
}

fn main() {
    run(Command::Say(String::from("hello")));
    run(Command::Move { x: 3, y: -1 });
    run(Command::Quit);
}
```

**Kết quả**

``` text
saying: hello
moving by 3,-1
bye
```

Trong nhánh `Command::Say(text)`, mẫu *mở gói* dữ liệu ra và đặt cho nó một cái tên. Bạn chỉ chạm
được vào đoạn văn bản khi giá trị thật sự là một `Say`. Ở nhiều ngôn ngữ, bạn sẽ dùng một hệ thống
phân cấp class, hoặc một struct có trường “loại” cộng với những trường chỉ có nghĩa với một số loại.
Ở đây trình biên dịch bảo đảm bạn không bao giờ đọc nhầm.

Enum cũng có thể có phương thức, trong một khối `impl`, giống hệt struct.

## Option: chấm dứt null

Nhiều ngôn ngữ có một giá trị đặc biệt, `null` hoặc `None` hoặc `nil`, mà biến nào cũng có thể lén
chứa. Dùng nhầm nó là một nguồn gây sập chương trình nổi tiếng. Rust không có `null`. Thay vào đó,
thư viện chuẩn định nghĩa một enum cho ý niệm “có thể có một giá trị, hoặc có thể không”:

``` text
enum Option<T> {
    None,
    Some(T),
}
```

`T` đại diện cho một kiểu bất kỳ. Một `Option<i32>` hoặc là `Some(5)`, một chiếc hộp đựng một con
số, hoặc là `None`, một chiếc hộp rỗng (Hình 12). Bạn không cần viết `Option::` ở phía trước: `Some`
và `None` dùng được ở mọi nơi.

<figure>
<img src="figures/option.svg"
alt="Hình 12. Option là một chiếc hộp có thể rỗng. Rust bắt bạn xử lý cả hai trường hợp trước khi nhìn vào bên trong." />
<figcaption aria-hidden="true"><strong>Hình 12.</strong> Option là một chiếc hộp có thể rỗng. Rust
bắt bạn xử lý cả hai trường hợp trước khi nhìn vào bên trong.</figcaption>
</figure>

Một hàm có thể không tìm ra câu trả lời sẽ trả về một `Option`:

**src/main.rs**

``` rust
fn first_even(numbers: &[i32]) -> Option<i32> {
    for &n in numbers {
        if n % 2 == 0 {
            return Some(n);
        }
    }
    None
}

fn main() {
    match first_even(&[1, 3, 4, 6]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
    match first_even(&[1, 3, 5]) {
        Some(n) => println!("found {n}"),
        None => println!("no even number"),
    }
}
```

**Kết quả**

``` text
found 4
no even number
```

Bên gọi **phải** xử lý `None`, vì `match` là đầy đủ. Và bạn không thể dùng một `Option<i32>` như thể
nó là một `i32`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: Option<i32> = Some(3);
    let c = a + b;
    println!("{c}");
}
```

**Trình biên dịch nói gì**

``` text
error[E0277]: cannot add `Option<i32>` to `i32`
 --> src/main.rs:4:15
  |
4 |     let c = a + b;
  |               ^ no implementation for `i32 + Option<i32>`
```

Toàn bộ mẹo là ở đó. Trường hợp “có thể không có” là một phần của kiểu, nên bạn phải giải quyết nó
trước khi giá trị dùng được. Một `String` không bao giờ có thể là null trong Rust. Nếu một thứ có
thể vắng mặt, kiểu của nó sẽ ghi `Option<String>`, và trình biên dịch buộc bạn tuân theo.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **JavaScript, Python, Java, C#:** ở đó, biến đối tượng nào cũng có thể là `null` hoặc `None`, và
>   bạn chỉ biết khi nó làm sập chương trình. Trong Rust chỉ có `Option` mới có thể rỗng, và trình
>   biên dịch kiểm tra mọi chỗ dùng.
> - **C và C++:** hãy nghĩ `Option<&T>` là một con trỏ hoặc hợp lệ hoặc null, và trình biên dịch bắt
>   buộc bạn kiểm tra null.

## Lối tắt cho Option

Viết một `match` đầy đủ cho mỗi `Option` thì dài dòng. Ba lối tắt xử lý được phần lớn các trường
hợp.

**`if let`** chạy mã cho một mẫu và bỏ qua phần còn lại:

**src/main.rs**

``` rust
fn main() {
    let maybe_name: Option<&str> = Some("Ada");

    if let Some(name) = maybe_name {
        println!("hello, {name}");
    }
}
```

**Kết quả**

``` text
hello, Ada
```

**`unwrap_or`** cho một giá trị mặc định nếu chiếc hộp rỗng:

**src/main.rs**

``` rust
fn main() {
    let scores = [90, 85, 77];
    let best = scores.iter().max().unwrap_or(&0);
    println!("best = {best}");

    let nothing: [i32; 0] = [];
    println!("best = {}", nothing.iter().max().unwrap_or(&0));
}
```

**Kết quả**

``` text
best = 90
best = 0
```

**`unwrap` và `expect`** lấy giá trị ra, và **làm sập chương trình** nếu chiếc hộp rỗng. Chúng ổn
cho những thử nghiệm nhanh, hoặc khi bạn chắc chắn giá trị ở đó. Đừng dùng chúng cho những giá trị
đến từ thế giới bên ngoài. [Chương 9](09-errors.md) sẽ chỉ ra nên dùng gì thay thế.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này in `stop` cho `Red` và `go` cho mọi giá trị khác. Hãy sắp xếp các dòng theo đúng
> thứ tự.
>
> ``` text
>     }
>         _ => "go",
>     match light {
>         Light::Red => "stop",
> fn main() {
>     println!("{}", name(Light::Red));
>     println!("{}", name(Light::Green));
> fn name(light: Light) -> &'static str {
> }
> enum Light { Red, Green }
> }
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Thêm biến thể `Light::Flashing` vào ví dụ đầu tiên, rồi đọc lỗi. Nó chỉ vào dòng nào?
> 2.  Trong ví dụ `Command`, thêm một biến thể `Shout(String)` và xem trình biên dịch buộc bạn cập
>     nhật bao nhiêu chỗ.
> 3.  Dùng `if let Some(n) = first_even(&[2, 4])` để in `n`.
> 4.  Thử `.unwrap()` trên `first_even(&[1, 3])` và đọc thông báo panic.

## Tự làm

> **Tự làm.**
>
> Viết một enum `Shape` với các biến thể `Circle(f64)` (một bán kính), `Rect { w: f64, h: f64 }` và
> `Square(f64)`. Thêm một phương thức `area(&self) -> f64` dùng `match`. Với hình tròn, dùng
> `std::f64::consts::PI * r * r`.
>
> Sau đó viết `fn largest_area(shapes: &[Shape]) -> Option<f64>` trả về diện tích lớn nhất, hoặc
> `None` nếu danh sách rỗng.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Việc `match` là *đầy đủ* có nghĩa là gì? Vì sao điều đó hữu ích?
> 2.  `Some(5)` và `None` khác nhau thế nào?
> 3.  Vì sao bạn không thể cộng một `Option<i32>` với một `i32`?
> 4.  Khi nào bạn chọn `if let` thay vì `match`?
> 5.  `_` có nghĩa là gì trong một mẫu?
> 6.  *Từ [Chương 6](06-structs-and-methods.md):* `&self` và `&mut self` khác nhau thế nào?
> 7.  *Từ [Chương 5](05-borrowing.md):* Có thể có bao nhiêu tham chiếu `&mut` tới cùng một giá trị
>     cùng tồn tại một lúc?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-07-enums-and-match)

> **Tóm tắt.**
>
> - Enum là một giá trị thuộc một trong nhiều biến thể, và một biến thể có thể mang dữ liệu.
> - `match` so sánh một giá trị với các mẫu, và nó phải bao quát mọi trường hợp.
> - `Option<T>` là `Some(value)` hoặc `None`. Rust không có `null`.
> - `if let` xử lý một trường hợp. `unwrap_or` cho một giá trị mặc định. `unwrap` làm sập chương
>   trình khi gặp `None`.
