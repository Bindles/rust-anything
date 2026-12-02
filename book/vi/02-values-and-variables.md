<!-- i18n: source=45a1d5c2 status=draft -->

# Giá trị và biến

<div class="lede">

Một chương trình phần lớn là các giá trị chạy qua chạy lại: số, văn bản, những câu trả lời có hoặc
không. Chương này cho thấy Rust lưu chúng như thế nào, vì sao biến không thể thay đổi trừ khi bạn
nói rõ, và các kiểu cơ bản là gì.

</div>

> **Bạn sẽ học được gì.**
>
> - `let` tạo ra một biến như thế nào, và vì sao mặc định nó cố định.
> - `mut`, che khuất (shadowing) và `const` dùng để làm gì.
> - Các kiểu cơ bản: số nguyên, số thực, `bool`, `char`, tuple và mảng.
> - Cách in giá trị bằng `{}` và `{:?}`.

## Biến mặc định là cố định

Bạn tạo một biến bằng `let`. Một khi nó đã có giá trị, nó giữ nguyên giá trị đó.

> **Đoán trước đã.**
>
> Chương trình này có biên dịch được không? Nếu không, bạn nghĩ trình biên dịch sẽ báo lỗi về điều
> gì?

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

Nó không biên dịch được. Đây là điều trình biên dịch nói, đã rút gọn còn những dòng quan trọng:

**Trình biên dịch nói gì**

``` text
error[E0384]: cannot assign twice to immutable variable `x`
 --> src/main.rs:4:5
2 |     let x = 5;
  |         - first assignment to `x`
4 |     x = 6;
  |     ^^^^^ cannot assign twice to immutable variable
help: consider making this binding mutable
2 |     let mut x = 5;
  |         +++
```

*Bất biến* (immutable) nghĩa là “không thể thay đổi”. Trong Rust, một biến là bất biến trừ khi bạn
thêm từ khóa `mut`. Trình biên dịch còn chỉ sẵn cách sửa cho bạn: `let mut x = 5;`.

**src/main.rs**

``` rust
fn main() {
    let mut x = 5;
    println!("x is {x}");
    x = 6;
    println!("x is {x}");
}
```

**Kết quả**

``` text
x is 5
x is 6
```

Vì sao một ngôn ngữ lại bắt bạn phải xin phép mới được thay đổi? Vì phần lớn biến không bao giờ cần
thay đổi, và khi đọc mã, một biến cố định là một thứ ít phải theo dõi hơn. Một chữ `mut` trong mã
nói với bạn rằng: *hãy để mắt đến biến này.*

## In giá trị

Bạn đã thấy `{x}` bên trong `println!`. Tên biến đặt trong ngoặc nhọn sẽ được thay bằng giá trị của
biến đó. Bạn cũng có thể để trống cặp ngoặc rồi liệt kê các giá trị sau đoạn văn bản.

**src/main.rs**

``` rust
fn main() {
    let name = "Ada";
    let age = 36;
    println!("{name} is {age}");
    println!("{} is {}", name, age);
    println!("{:.2}", 3.14159);
    println!("{:>6}|{:<6}|{:^6}|", "ab", "cd", "ef");
}
```

**Kết quả**

``` text
Ada is 36
Ada is 36
3.14
    ab|cd    |  ef  |
```

`{:.2}` nghĩa là “hai chữ số sau dấu thập phân”. `{:>6}` căn phải trong một trường rộng sáu ký tự,
`{:<6}` căn trái, còn `{:^6}` căn giữa. Bạn không cần học thuộc chúng. Khi cần thì cứ tra cứu.

Với những giá trị không có dạng văn bản thuần, như tuple và danh sách, hãy dùng `{:?}`. Dấu `?`
nghĩa là “định dạng gỡ lỗi” (debug): một dạng dành cho lập trình viên.

**src/main.rs**

``` rust
fn main() {
    let point = (3, 4);
    let primes = [2, 3, 5, 7];
    println!("{:?} and {:?}", point, primes);
}
```

**Kết quả**

``` text
(3, 4) and [2, 3, 5, 7]
```

## Che khuất: một biến mới trùng tên

Bạn có thể tạo một biến mới bằng `let` với một cái tên đã tồn tại. Biến mới *che khuất* (shadow)
biến cũ: từ dòng đó trở đi, cái tên chỉ biến mới.

**src/main.rs**

``` rust
fn main() {
    let spaces = "   ";
    let spaces = spaces.len();
    println!("{spaces}");
}
```

**Kết quả**

``` text
3
```

`spaces` đầu tiên là văn bản. `spaces` thứ hai là một con số. Che khuất cho phép bạn đổi kiểu mà vẫn
giữ một cái tên hay. `mut` không làm được điều đó, vì một biến `mut` giữ nguyên kiểu của nó suốt
đời.

> **Chú ý.**
>
> `let x = 6;` không giống `x = 6;`. Câu đầu tạo ra một biến **mới**. Câu sau **thay đổi** một biến
> cũ, và chỉ hoạt động với `mut`.

## Hằng số

Một `const` là một giá trị cố định trong suốt chương trình. Theo quy ước, tên của nó viết hoa toàn
bộ, và nó bắt buộc phải có kiểu.

**src/main.rs**

``` rust
const SECONDS_PER_HOUR: u32 = 60 * 60;

fn main() {
    println!("{SECONDS_PER_HOUR}");
}
```

**Kết quả**

``` text
3600
```

Hãy dùng hằng số cho một con số có ý nghĩa, để không ai phải thắc mắc `3600` từ đâu ra.

## Các kiểu

Mỗi giá trị đều có một *kiểu* (type): nó cho biết giá trị đó là loại gì. Rust thường tự suy ra kiểu
cho bạn (*suy luận kiểu*), và bạn cũng có thể viết nó ra bằng dấu hai chấm: `let x: i32 = 5;`.

**Số nguyên** là những số tròn. Tên của kiểu cho biết kích thước: `i8`, `i16`, `i32`, `i64`, `i128`
là kiểu có dấu (có thể âm). `u8`, `u16`, `u32`, `u64`, `u128` là kiểu không dấu (từ không trở lên).
Nếu không có gì khác quyết định kiểu, một số nguyên sẽ là `i32`.

**Số thực** là những số có dấu thập phân: `f32` và `f64`. Mặc định là `f64`.

**`bool`** là `true` hoặc `false`.

**`char`** là một ký tự, đặt trong dấu nháy đơn: `'a'`, `'7'`, `'é'`, `'🦀'`. Một `char` có bốn
byte, nên nó chứa được bất kỳ ký tự Unicode nào.

Các kích thước này là thật, và chúng đã được đo (Hình 5). Một `char` là bốn byte và một `bool` là
một byte. Hãy để ý `String` và `&str`: chúng chiếm nhiều chỗ hơn hầu hết các số đơn lẻ, vì chúng còn
nhớ các ký tự của mình nằm ở đâu và có bao nhiêu ký tự (một `String` còn giữ cả dung lượng). Chúng
ta sẽ xem điều đó ở [Chương 4](04-ownership.md).

<figure>
<img src="figures/type-sizes.svg"
alt="Hình 5. Kích thước của các kiểu thông dụng, tính bằng byte, đo bằng std::mem::size_of. Các kiểu văn bản, màu cam, lớn hơn hầu hết các số vì chúng mang theo một con trỏ và một độ dài." />
<figcaption aria-hidden="true"><strong>Hình 5.</strong> Kích thước của các kiểu thông dụng, tính
bằng byte, đo bằng std::mem::size_of. Các kiểu văn bản, màu cam, lớn hơn hầu hết các số vì chúng
mang theo một con trỏ và một độ dài.</figcaption>
</figure>

### Các kiểu không trộn lẫn

Rust không bao giờ lặng lẽ đổi kiểu số này sang kiểu số khác. Cộng một `i32` với một `i64` là một
lỗi.

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a + b);
}
```

**Trình biên dịch nói gì**

``` text
error[E0308]: mismatched types
 --> src/main.rs:4:24
  |
4 |     println!("{}", a + b);
  |                        ^ expected `i32`, found `i64`
```

(Trình biên dịch còn in ra một thông báo thứ hai, tương tự, về `i32 + i64`. Hãy đọc thông báo đầu
tiên.) Để chuyển đổi, bạn nói rõ bằng `as`:

**src/main.rs**

``` rust
fn main() {
    let a: i32 = 5;
    let b: i64 = 10;
    println!("{}", a as i64 + b);

    let big = 300_i32;
    println!("{}", big as u8);

    let pi = 3.99_f64;
    println!("{}", pi as i32);
}
```

**Kết quả**

``` text
15
44
3
```

Hãy nhìn hai dòng cuối. `as` có thể làm mất thông tin. `300` không vừa trong một `u8`, nên kết quả
bị quay vòng thành `44`. `3.99` trở thành `3`: phần thập phân bị cắt bỏ. Hãy chuyển đổi có chủ ý, và
biết mình đang bỏ đi điều gì.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **JavaScript:** ở đó chỉ có một kiểu `number`. Rust có nhiều kiểu, và bạn chọn. `x | 0` của
>   JavaScript ép một số vào 32 bit, nhưng giá trị vẫn là một `number` bình thường, và bạn phải lặp
>   lại mẹo đó sau mỗi phép tính. Một `i32` của Rust luôn là 32 bit.
> - **Python:** ở đó số nguyên không bao giờ tràn. Trong Rust, một `i32` có phạm vi cố định. Trong
>   bản dựng gỡ lỗi (debug), vượt quá phạm vi sẽ dừng chương trình bằng một panic. Trong bản dựng
>   `--release`, nó quay vòng một cách âm thầm, nên hãy tự kiểm tra phạm vi khi điều đó quan trọng.
> - **C và C++:** Rust không có chuyển đổi tự động giữa các kiểu số. Nó cũng không cho bạn đọc một
>   biến trước khi biến đó có giá trị.

## Tuple và mảng

Một **tuple** (một nhóm giá trị có kích thước cố định) gom vài giá trị có thể thuộc các kiểu khác
nhau. Kích thước của nó là cố định. Bạn truy cập một phần bằng dấu chấm và một vị trí, đếm từ 0.

**src/main.rs**

``` rust
fn main() {
    let person = ("Ada", 36, true);
    println!("{} is {}", person.0, person.1);

    let (name, age, _) = person;
    println!("{name} / {age}");
}
```

**Kết quả**

``` text
Ada is 36
Ada / 36
```

Dòng `let (name, age, _) = person;` *mở gói* tuple thành ba phần. Dấu `_` nghĩa là “mình không cần
phần này”.

Một **mảng** (array) chứa nhiều giá trị **cùng** một kiểu, cũng có kích thước cố định. Bạn truy cập
một phần tử bằng dấu ngoặc vuông, cũng đếm từ 0.

**src/main.rs**

``` rust
fn main() {
    let days = ["Mon", "Tue", "Wed"];
    println!("{}", days[0]);
    println!("{}", days.len());

    let zeros = [0; 5];
    println!("{:?}", zeros);
}
```

**Kết quả**

``` text
Mon
3
[0, 0, 0, 0, 0]
```

`[0; 5]` nghĩa là “năm bản sao của 0”. Mảng không thể lớn thêm. Khi cần một danh sách có thể lớn
dần, bạn sẽ dùng một `Vec`, ở [Chương 8](08-collections.md).

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Những dòng này tạo thành một chương trình in ra `area = 12`. Hãy sắp chúng theo đúng thứ tự.
>
> ``` text
> println!("area = {area}");
> let width = 3;
> fn main() {
> let area = width * height;
> let height = 4;
> }
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Cho `x` trong ví dụ đầu tiên thành `mut`, rồi thay đổi `x` ba lần.
> 2.  Che khuất `x` sao cho cái đầu là một số và cái thứ hai là văn bản `"five"`. In cả hai.
> 3.  Thử `let n: u8 = 256;` và đọc lỗi.
> 4.  Đổi `{:.2}` thành `{:.0}` và `{:.5}`. Điều gì xảy ra với `3.14159`?

## Tự làm

> **Tự làm.**
>
> Viết một chương trình đổi nhiệt độ từ độ Celsius sang độ Fahrenheit. Dùng
> `f = c * 9.0 / 5.0 + 32.0`. In ra `100 C = 212 F`, dùng biến cho cả hai số.
>
> Gợi ý: hãy dùng `f64` và viết các số có dấu thập phân (`9.0`, không phải `9`), vì Rust không trộn
> số nguyên với số thực.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Từ khóa nào cho phép bạn thay đổi một biến?
> 2.  `mut` và che khuất khác nhau ở điểm nào? Khi nào bạn dùng che khuất?
> 3.  Kiểu của `let x = 2.5;` là gì? Kiểu của `let y = 7;` là gì?
> 4.  `let total: i32 = 5 + 2.5;` có biên dịch được không? Vì sao có hoặc vì sao không?
> 5.  *Từ [Chương 1](01-hello-cargo.md):* Lệnh nào kiểm tra mã của bạn mà không tạo ra chương trình?
> 6.  `{:?}` làm gì trong `println!`?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-02-values-and-variables)

> **Tóm tắt.**
>
> - `let` tạo một biến. Nó cố định trừ khi bạn thêm `mut`.
> - Che khuất tạo một biến mới với tên cũ, và nó có thể đổi kiểu.
> - Số nguyên (`i32`, `u8`…), số thực (`f64`), `bool`, `char`, tuple và mảng là các kiểu cơ bản.
> - Rust không bao giờ tự trộn các kiểu số. Hãy dùng `as` và biết mình mất gì.
> - `{}` in văn bản thuần. `{:?}` in dạng gỡ lỗi.
