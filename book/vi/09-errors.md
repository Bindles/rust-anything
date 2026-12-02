<!-- i18n: source=ea6859c1 status=draft -->

# Xử lý lỗi

<div class="lede">

Mọi thứ đều có thể trục trặc: một tệp bị thiếu, người dùng gõ “forty” ở chỗ cần một con số, một lời
gọi mạng thất bại. Rust coi những chuyện này là một phần của kiểu của hàm, nên bạn không thể quên
chúng. Chương này chỉ cách làm.

</div>

> **Bạn sẽ học được gì.**
>
> - Sự khác nhau giữa lỗi lập trình (một panic) và một thất bại nằm trong dự kiến (một `Result`).
> - `Result<T, E>` hoạt động thế nào, và cách xử lý nó bằng `match`.
> - Toán tử `?` chuyển một lỗi lên cho bên gọi như thế nào.
> - Khi nào thì dùng `unwrap` và `expect` là chấp nhận được.

## Hai loại thất bại

Rust chia thất bại thành hai nhóm.

- **Lỗi lập trình (bug).** Chương trình đang ở một trạng thái lẽ ra không thể xảy ra: một chỉ số
  vượt quá cuối danh sách, một giá trị lẽ ra phải có mà lại không có. Cách đáp lại đúng là dừng lại,
  và dừng thật ồn ào. Rust gọi đó là một **panic**.
- **Thất bại nằm trong dự kiến.** Một tệp có thể không tồn tại. Dữ liệu nhập vào có thể không phải
  là một con số. Những chuyện này bình thường, và chương trình phải tự quyết định làm gì. Rust trả
  chúng về dưới dạng một **`Result`**.

Bạn đã gặp panic rồi: `v[99]` trên một danh sách ngắn. Bạn cũng có thể tự gây ra một panic bằng
`panic!("message")`, hoặc bằng cách gọi `unwrap` trên một thứ đã thất bại:

> **Đoán trước đã.**
>
> “forty” không phải là một con số. Bạn nghĩ `parse` sẽ làm gì, và `unwrap` sẽ làm gì với kết quả
> đó?

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "forty".parse().unwrap();
    println!("{n}");
}
```

**Chương trình nói gì**

``` text
called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }
```

Một panic in ra vị trí và lý do, rồi chương trình kết thúc với một mã thoát khác 0. Như vậy là ổn
khi đó là lỗi lập trình. Nhưng không ổn với một chuyện mà người dùng có thể gây ra chỉ bằng cách gõ
phím, và đó là lý do phần tiếp theo quan trọng.

## Result: thành công hay thất bại, dưới dạng một giá trị

`parse` không đoán mò. Nó trả về một `Result`, một enum của thư viện chuẩn:

``` text
enum Result<T, E> {
    Ok(T),
    Err(E),
}
```

`Ok(value)` giữ giá trị thành công, thuộc kiểu `T`. `Err(error)` giữ lỗi, thuộc kiểu `E`. Đây là
cùng một ý tưởng với `Option` ở [Chương 7](07-enums-and-match.md), chỉ có thêm một lý do gắn vào
thất bại. Hãy dùng `match` để xử lý cả hai trường hợp:

**src/main.rs**

``` rust
fn main() {
    for text in ["42", "forty", "-7"] {
        match text.parse::<i32>() {
            Ok(n) => println!("{text:>6} -> number {n}"),
            Err(e) => println!("{text:>6} -> not a number ({e})"),
        }
    }
}
```

**Kết quả**

``` text
    42 -> number 42
 forty -> not a number (invalid digit found in string)
    -7 -> number -7
```

`parse::<i32>()` cho `parse` biết nó phải tạo ra kiểu nào. Cái `::<i32>` nhỏ xíu đó gọi là
*turbofish*, và nó có mặt khi Rust không tự suy ra được kiểu.

## Trả về Result từ hàm của bạn

Khi hàm của bạn có thể thất bại, hãy trả về một `Result`. Ở đây lỗi chỉ là một `String` đơn giản, đủ
dùng cho chương trình đầu tiên:

**src/main.rs**

``` rust
fn parse_age(text: &str) -> Result<u32, String> {
    let age: u32 = match text.trim().parse() {
        Ok(n) => n,
        Err(_) => return Err(format!("'{text}' is not a number")),
    };
    if age > 150 {
        return Err(format!("{age} is too old to be true"));
    }
    Ok(age)
}

fn main() {
    for input in ["36", " 12 ", "abc", "200"] {
        match parse_age(input) {
            Ok(age) => println!("age {age}"),
            Err(msg) => println!("problem: {msg}"),
        }
    }
}
```

**Kết quả**

``` text
age 36
age 12
problem: 'abc' is not a number
problem: 200 is too old to be true
```

Chữ ký `Result<u32, String>` là một lời hứa với mọi bên gọi: *bạn sẽ nhận được một số tuổi, hoặc một
thông báo giải thích vì sao không có.* Bên gọi không thể dùng số tuổi mà không xử lý trường hợp
`Err` trước.

## Toán tử ?

Khi một hàm gọi nhiều thứ có thể thất bại, xử lý từng thứ bằng `match` sẽ trở nên rối mắt. Toán tử
`?` làm giúp bạn việc thường gặp: nếu giá trị là `Ok`, nó lấy giá trị ra và đi tiếp. Nếu là `Err`,
nó **trả lỗi đó về từ hàm hiện tại ngay lập tức** (Hình 14).

<figure>
<img src="figures/result.svg"
alt="Hình 14. Ba bước, mỗi bước đều có thể thất bại. Tại mỗi dấu ?, chương trình hoặc ở lại đường Ok, hoặc rẽ sang đường Err và bỏ qua phần còn lại." />
<figcaption aria-hidden="true"><strong>Hình 14.</strong> Ba bước, mỗi bước đều có thể thất bại. Tại
mỗi dấu ?, chương trình hoặc ở lại đường Ok, hoặc rẽ sang đường Err và bỏ qua phần còn
lại.</figcaption>
</figure>

**src/main.rs**

``` rust
use std::num::ParseIntError;

fn sum_numbers(text: &str) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for part in text.split(',') {
        let n: i32 = part.trim().parse()?;
        total += n;
    }
    Ok(total)
}

fn main() {
    println!("{:?}", sum_numbers("1, 2, 3"));
    println!("{:?}", sum_numbers("1, x, 3"));
}
```

**Kết quả**

``` text
Ok(6)
Err(ParseIntError { kind: InvalidDigit })
```

Dòng `part.trim().parse()?` chính là điểm mấu chốt. Gặp một số sai, `sum_numbers` dừng ngay lúc đó
và đưa lỗi cho bên gọi nó. Không cần `match`, và lỗi không thể bị bỏ qua. Dấu `?` là cách viết tắt
của “hoặc trả lỗi về”. Nó cũng chuyển lỗi sang kiểu lỗi của hàm, và đó là lý do `Box<dyn Error>`
nhận được mọi lỗi chuẩn.

Bạn chỉ dùng được `?` bên trong một hàm mà bản thân nó trả về một `Result` (hoặc một `Option`). Mặc
định `main` không trả về gì, nên đoạn này không biên dịch được:

**src/main.rs**

``` rust
fn main() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

**Trình biên dịch nói gì**

``` text
error[E0277]: the `?` operator can only be used in a function that returns `Result` or `Option` (or another type that implements `FromResidual`)
 --> src/main.rs:2:30
  |
1 | fn main() {
  | --------- this function should return `Result` or `Option` to accept `?`
2 |     let n: i32 = "42".parse()?;
  |                              ^ cannot use the `?` operator in a function that returns `()`
```

Thông báo đầy đủ của trình biên dịch còn gợi ý cách sửa: cho `main` trả về một `Result`. Kiểu thường
dùng cho người mới là `Result<(), Box<dyn Error>>`. Hãy đọc nó như sau: “không có gì nếu thành công,
hoặc *bất kỳ loại lỗi nào* nếu thất bại”. `Box<dyn Error>` là một chiếc hộp chứa được mọi kiểu lỗi,
nên `?` dùng được với tất cả.

**src/main.rs**

``` rust
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let n: i32 = "forty".parse()?;
    println!("{n}");
    Ok(())
}
```

**Chương trình nói gì**

``` text
Error: ParseIntError { kind: InvalidDigit }
```

Khi `main` trả về một `Err`, chương trình in nó ra và thoát với một mã thất bại. Khi mọi thứ suôn
sẻ, `main` kết thúc bằng `Ok(())`: dấu `()` nghĩa là “không có gì để trả về”, và `Ok` bọc nó lại.
Mẫu này là nền tảng của dự án trong [Chương 13](13-project-wordfreq.md).

## Biến một Option thành một Result

Đôi khi bạn có một `Option` và muốn có một lỗi kèm lý do. `ok_or` làm việc đó:

**src/main.rs**

``` rust
fn first_word(text: &str) -> Result<&str, String> {
    text.split_whitespace()
        .next()
        .ok_or(String::from("the text is empty"))
}

fn main() {
    println!("{:?}", first_word("hello there"));
    println!("{:?}", first_word("   "));
}
```

**Kết quả**

``` text
Ok("hello")
Err("the text is empty")
```

## Đọc dữ liệu nhập vào

Một chương trình thực sự lấy văn bản từ người dùng. Chương trình này đọc một dòng và thử biến nó
thành một con số. Bạn không thể chạy nó như một phần của cuốn sách này, vì nó chờ bạn gõ, nhưng bạn
có thể tự chạy bằng `cargo run`:

**src/main.rs**

``` rust
use std::io;

fn main() {
    println!("Type a number:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("could not read the line");

    match input.trim().parse::<i32>() {
        Ok(n) => println!("double is {}", n * 2),
        Err(_) => println!("that was not a number"),
    }
}
```

`read_line` cũng trả về một `Result`, vì việc đọc có thể thất bại. Ở đây chúng ta dùng `expect`, nó
làm chương trình sập kèm thông báo của chúng ta. Với một chương trình rất nhỏ thì chấp nhận được.
Một công cụ mà người khác phụ thuộc vào sẽ dùng `?`. Dòng `read_line(&mut input)` cho mượn `String`
của chúng ta dưới dạng `&mut`, và `read_line` nối văn bản vừa gõ vào đó (lại là [Chương
5](05-borrowing.md)).

## Khi nào thì unwrap ổn?

`unwrap()` và `expect("why this cannot fail")` biến một lỗi thành một panic. Hãy dùng chúng:

- **trong các ví dụ và thử nghiệm nhanh**, nơi việc sập chương trình không sao,
- **trong bài kiểm thử**, nơi panic chính là cách một bài kiểm thử thất bại,
- **khi bạn biết thất bại là không thể xảy ra**, chẳng hạn khi phân tích một literal bạn vừa viết:
  `"42".parse::<i32>().unwrap()`.

Nếu dùng `expect`, hãy viết *lý do* khiến lời gọi này phải chạy được. Khi nó thất bại, bạn sẽ biết
tác giả đã tin điều gì:

``` text
the list should not be empty
```

Đừng dùng chúng cho bất cứ thứ gì mà người dùng, một tệp hay mạng có thể làm sai. Với những thứ đó,
hãy trả về một `Result` và dùng `?`.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **JavaScript, Python, Java, C#:** ngoại lệ bay ngược lên qua ngăn xếp lời gọi, và trong Python,
>   JavaScript và C# thì chữ ký hàm không cảnh báo bạn. (Ngoại lệ bắt buộc xử lý của Java thì có,
>   nhưng chỉ một số loại.) Trong Rust, khả năng thất bại nằm ngay trong kiểu trả về, và `?` là cách
>   chuyển nó lên một cách dễ thấy, chỉ với một ký tự.
> - **Go:** `Result` và `?` là cùng một ý tưởng với `val, err := ...; if err != nil { return err }`,
>   nhưng việc kiểm tra được tích hợp sẵn vào kiểu.
> - **C:** không còn những mã trả về `-1` mà chẳng ai kiểm tra. Một `Result` bị bỏ qua sẽ cho một
>   cảnh báo của trình biên dịch.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Hàm này đọc một số từ văn bản và nhân đôi nó, hoặc trả về lỗi phân tích. Hãy sắp xếp các dòng theo
> thứ tự.
>
> ``` text
>     Ok(n * 2)
> }
> use std::num::ParseIntError;
>     let n: i32 = text.parse()?;
> fn double(text: &str) -> Result<i32, ParseIntError> {
> fn main() {
> }
>     println!("{:?}", double("21"));
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Trong `parse_age`, thêm quy tắc thứ hai: tuổi nhỏ hơn 1 cũng là một lỗi.
> 2.  Trong `sum_numbers`, thêm một số quá lớn so với `i32`, như `99999999999`, rồi đọc lỗi. Nó có
>     cùng loại với `InvalidDigit` không?
> 3.  Thay `?` bằng `.unwrap()` trong `sum_numbers` và gọi nó với `"1, x"`. Điều gì thay đổi?
> 4.  Cho `main` trả về `Result<(), Box<dyn Error>>` và dùng `?` trên một trong các lời gọi.

## Tự làm

> **Tự làm.**
>
> Viết `fn divide(a: f64, b: f64) -> Result<f64, String>` trả về một lỗi khi `b` bằng không. Gọi nó
> với vài cặp số và in ra từng kết quả hoặc thông báo lỗi.
>
> Sau đó viết `fn average(numbers: &[f64]) -> Result<f64, String>` trả về một lỗi với một slice
> rỗng, còn nếu không thì trả về giá trị trung bình. Gợi ý: `numbers.iter().sum::<f64>()`.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Một panic khác một `Result` ở điểm nào? Mỗi loại cho một ví dụ.
> 2.  Hai biến thể của `Result<T, E>` là gì?
> 3.  `?` làm gì với một `Err`? Với một `Ok`?
> 4.  Vì sao `?` không biên dịch được bên trong một `main` không trả về gì?
> 5.  Hãy nêu một nơi dùng `unwrap` là ổn và một nơi thì không.
> 6.  *Từ [Chương 7](07-enums-and-match.md):* `Option` khác `Result` ở điểm nào?
> 7.  *Từ [Chương 8](08-collections.md):* `v.get(99)` trả về gì với một danh sách ngắn?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-09-errors)

> **Tóm tắt.**
>
> - Panic dành cho lỗi lập trình. `Result<T, E>` dành cho những thất bại bạn dự kiến trước.
> - `match` xử lý `Ok` và `Err`. `?` chuyển một `Err` lên cho bên gọi và mở một `Ok` ra lấy giá trị.
> - Một hàm dùng `?` thì bản thân nó phải trả về một `Result`. Với `main`, hãy dùng
>   `Result<(), Box<dyn Error>>`.
> - `unwrap` và `expect` gây panic. Hãy để dành chúng cho bài kiểm thử, thử nghiệm và những trường
>   hợp không thể xảy ra.
