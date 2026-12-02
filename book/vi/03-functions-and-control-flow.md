<!-- i18n: source=71eff349 status=draft -->

# Hàm và luồng điều khiển

<div class="lede">

Giờ bạn đã biết lưu giá trị. Chương này nói về việc làm gì với chúng: gom các bước vào hàm, đưa ra
lựa chọn bằng `if`, và lặp lại công việc bằng vòng lặp. Chương này cũng dạy một ý khiến hầu hết
người mới ngạc nhiên: trong Rust, gần như mọi thứ đều là biểu thức.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách viết một hàm có tham số và giá trị trả về.
> - Sự khác nhau giữa câu lệnh và biểu thức.
> - `if`, `loop`, `while` và `for`.
> - Vì sao một dấu chấm phẩy lạc chỗ có thể làm hỏng một hàm.

## Hàm

Bạn đã viết một hàm rồi: `main`. Đây là hàm thứ hai.

**src/main.rs**

``` rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn main() {
    let total = add(2, 3);
    println!("2 + 3 = {total}");
}
```

**Kết quả**

``` text
2 + 3 = 5
```

Hãy đọc dòng đầu tiên theo từng phần:

- `fn add` nghĩa là “một hàm có tên `add`”.
- `(a: i32, b: i32)` liệt kê các *tham số*. Mỗi tham số có một tên và một kiểu. Ở đây Rust luôn bắt
  bạn viết kiểu.
- `-> i32` cho biết hàm *trả về* một `i32`.
- Thân hàm là `a + b`. Không có `return` và không có dấu chấm phẩy. Điều đó là có chủ ý, và phần
  tiếp theo giải thích vì sao.

Một hàm không trả về gì thì không có `->`. Bạn đã thấy điều này với `main`.

## Câu lệnh và biểu thức

Rust có hai loại dòng.

- Một **câu lệnh** làm một việc và không trả về giá trị nào. `let x = 5;` là một câu lệnh.
- Một **biểu thức** tính ra một giá trị. `a + b` là một biểu thức. `5` cũng vậy. Một lời gọi như
  `add(2, 3)` cũng vậy.

Một khối `{ ... }` cũng là một biểu thức. Giá trị của nó là giá trị của dòng cuối cùng, **nếu dòng
đó không có dấu chấm phẩy**.

**src/main.rs**

``` rust
fn main() {
    let y = {
        let x = 3;
        x + 1
    };
    println!("y is {y}");
}
```

**Kết quả**

``` text
y is 4
```

Khối bên trong tạo ra `x`, và dòng cuối của nó, `x + 1`, không có dấu chấm phẩy, nên giá trị của
khối là `4`. Giá trị đó được đưa vào `y`. Thân của một hàm là một khối, nên biểu thức cuối cùng
không có dấu chấm phẩy chính là giá trị mà hàm trả về. Đó là lý do `a + b` ở trên chạy được.

### Cái bẫy dấu chấm phẩy

Thêm một dấu chấm phẩy biến một biểu thức thành một câu lệnh, mà câu lệnh thì không có giá trị.

> **Đoán trước đã.**
>
> Phiên bản `add_one` này có một dấu chấm phẩy sau `x + 1`. Nó có biên dịch được không? Trình biên
> dịch sẽ nói gì?

**src/main.rs**

``` rust
fn add_one(x: i32) -> i32 {
    x + 1;
}

fn main() {
    println!("{}", add_one(1));
}
```

**Trình biên dịch nói gì**

``` text
error[E0308]: mismatched types
 --> src/main.rs:1:23
  |
1 | fn add_one(x: i32) -> i32 {
  |    -------            ^^^ expected `i32`, found `()`
  |    |
  |    implicitly returns `()` as its body has no tail or `return` expression
2 |     x + 1;
  |          - help: remove this semicolon to return this value
```

Hàm đã hứa trả về một `i32` nhưng lại trả về `()`, là cách Rust gọi “không có gì”. Trình biên dịch
chỉ vào dấu chấm phẩy và bảo bạn xóa nó đi. Đây là một trong những lỗi người mới gặp nhiều nhất, và
giờ bạn nhận ra nó ngay từ cái nhìn đầu tiên.

Bạn cũng có thể thoát khỏi hàm sớm bằng `return`. Hãy dùng nó khi bạn muốn dừng ở giữa chừng:

**src/main.rs**

``` rust
fn sign(n: i32) -> &'static str {
    if n < 0 {
        return "negative";
    }
    if n == 0 {
        return "zero";
    }
    "positive"
}

fn main() {
    println!("{}", sign(-4));
    println!("{}", sign(0));
    println!("{}", sign(9));
}
```

**Kết quả**

``` text
negative
zero
positive
```

Tạm thời hãy bỏ qua `&'static str`: đó là kiểu của đoạn văn bản viết giữa hai dấu ngoặc kép ngay
trong mã. Bạn sẽ gặp nó một cách đầy đủ trong hai chương tiếp theo.

## Đưa ra lựa chọn với if

**src/main.rs**

``` rust
fn main() {
    let temperature = 18;

    if temperature > 25 {
        println!("hot");
    } else if temperature > 15 {
        println!("mild");
    } else {
        println!("cold");
    }
}
```

**Kết quả**

``` text
mild
```

Có hai quy tắc khác với nhiều ngôn ngữ:

1.  Bạn không cần dấu ngoặc đơn quanh điều kiện.
2.  Điều kiện phải là một `bool`. Rust không coi một con số là đúng hay sai.

**src/main.rs**

``` rust
fn main() {
    let n = 3;
    if n {
        println!("yes");
    }
}
```

**Trình biên dịch nói gì**

``` text
error[E0308]: mismatched types
 --> src/main.rs:3:8
  |
3 |     if n {
  |        ^ expected `bool`, found integer
```

Vì `if` là một biểu thức, nó có thể cho ra một giá trị. Mỗi nhánh phải có cùng một kiểu:

**src/main.rs**

``` rust
fn main() {
    let n = 7;
    let kind = if n % 2 == 0 { "even" } else { "odd" };
    println!("{n} is {kind}");
}
```

**Kết quả**

``` text
7 is odd
```

Dấu `%` cho phần dư sau phép chia. Một `if` cho ra giá trị làm được việc của toán tử ba ngôi `? :` ở
các ngôn ngữ khác. Nó chỉ là một `if` bình thường.

## Lặp lại công việc

Rust có ba vòng lặp.

**`loop`** lặp mãi mãi, cho đến khi bạn `break`. Bạn có thể đưa cho `break` một giá trị, và vòng lặp
cũng là một biểu thức.

**src/main.rs**

``` rust
fn main() {
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 4 {
            break count * 10;
        }
    };
    println!("result is {result}");
}
```

**Kết quả**

``` text
result is 40
```

`count += 1` là cách viết ngắn của `count = count + 1`.

**`while`** lặp chừng nào một điều kiện còn đúng.

**src/main.rs**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}...");
        n -= 1;
    }
    println!("liftoff");
}
```

**Kết quả**

``` text
3...
2...
1...
liftoff
```

**`for`** đi qua từng phần tử của một thứ gì đó. Đây là vòng lặp bạn sẽ dùng nhiều nhất.

**src/main.rs**

``` rust
fn main() {
    for i in 1..4 {
        println!("i = {i}");
    }

    let names = ["Ada", "Grace", "Linus"];
    for name in names {
        println!("hello, {name}");
    }

    for i in (1..=3).rev() {
        println!("down: {i}");
    }
}
```

**Kết quả**

``` text
i = 1
i = 2
i = 3
hello, Ada
hello, Grace
hello, Linus
down: 3
down: 2
down: 1
```

`1..4` là một *khoảng* (range): nó bắt đầu từ 1 và dừng **trước** 4. `1..=3` bao gồm cả số cuối.
`.rev()` đi ngược lại. Khi bạn lặp qua chính các phần tử, như trong `for name in names`, thì không
có chỉ số nào để bạn đếm sai.

`continue` bỏ qua phần còn lại của vòng này và chuyển sang vòng tiếp theo. `break` thoát khỏi vòng
lặp.

## Ghép tất cả lại

Chương trình này in ra một con số, hoặc một từ cho những số chia hết cho 3 hoặc 5. Nó dùng một hàm,
một vòng lặp và một chuỗi `if`.

**src/main.rs**

``` rust
fn label(n: u32) -> String {
    if n % 15 == 0 {
        String::from("fizzbuzz")
    } else if n % 3 == 0 {
        String::from("fizz")
    } else if n % 5 == 0 {
        String::from("buzz")
    } else {
        n.to_string()
    }
}

fn main() {
    for n in 1..=15 {
        println!("{}", label(n));
    }
}
```

**Kết quả**

``` text
1
2
fizz
4
buzz
fizz
7
8
fizz
buzz
11
fizz
13
14
fizzbuzz
```

Hàm trả về một `String`, một đoạn văn bản tự sở hữu dữ liệu của nó, có thể được tạo ra lúc chạy.
(`String::from("fizz")` tạo ra một cái từ một chuỗi literal nằm trong ngoặc kép.) Chúng ta sẽ giải
thích vì sao có hai loại văn bản ở [Chương 4](04-ownership.md). Còn bây giờ, hãy để ý rằng mọi nhánh
của `if` đều trả về một `String`, và không nhánh nào kết thúc bằng dấu chấm phẩy.

## Chú thích

Mọi thứ sau `//` đều bị trình biên dịch bỏ qua. Hãy dùng chú thích để nói **vì sao**, chứ không phải
để nói mã làm **gì**.

**src/main.rs**

``` rust
fn main() {
    // This line is a comment.
    let seconds = 90; // and so is this part
    println!("{seconds}");
}
```

**Kết quả**

``` text
90
```

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Những dòng này tạo thành một chương trình in ra `3`, `2`, `1`, rồi `go!`. Hãy sắp chúng theo đúng
> thứ tự.
>
> ``` text
>         n -= 1;
>     println!("go!");
>     while n > 0 {
> fn main() {
>     }
>         println!("{n}");
> }
>     let mut n = 3;
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Trong chương trình fizzbuzz, đổi vòng lặp thành `1..=30`.
> 2.  Cho `label` trả về thêm `"bang"` với những số chia hết cho 7.
> 3.  Đặt một dấu chấm phẩy sau biểu thức cuối cùng của `label` và đọc lỗi.
> 4.  Viết một vòng `for` in ra các số chẵn từ 2 đến 10. Dùng `.step_by(2)`:
>     `for i in (2..=10).step_by(2)`.

## Tự làm

> **Tự làm.**
>
> Viết một hàm `fn is_leap(year: u32) -> bool`. Một năm là năm nhuận nếu nó chia hết cho 4, trừ
> những năm chia hết cho 100, trừ khi chúng cũng chia hết cho 400. Sau đó in ra mỗi năm từ 1896 đến
> 1912 có phải năm nhuận hay không.
>
> Gợi ý: bạn có thể kết hợp các điều kiện bằng `&&` (và), `||` (hoặc) và `!` (không).

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Một hàm kết thúc bằng `a * b;`, có dấu chấm phẩy, và có `-> i32`. Trình biên dịch nói gì, và
>     cách sửa là gì?
> 2.  Giá trị của khối này là gì? `{ let a = 2; a + 1 }`
> 3.  `for i in 1..5` có bao gồm 5 không?
> 4.  Vì sao Rust từ chối `if 1 { ... }`?
> 5.  *Từ [Chương 2](02-values-and-variables.md):* `let x = 5;` theo sau là `let x = "five";` làm
>     gì, và vì sao nó chạy được?
> 6.  *Từ [Chương 2](02-values-and-variables.md):* Làm thế nào để tạo một biến mà bạn có thể thay
>     đổi?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-03-functions-and-control-flow)

> **Tóm tắt.**
>
> - Một hàm liệt kê các tham số có kiểu và `->` một kiểu trả về. Biểu thức cuối cùng, không có dấu
>   chấm phẩy, là giá trị của nó.
> - Một dấu chấm phẩy biến một biểu thức thành một câu lệnh không có giá trị.
> - Điều kiện của `if` phải là `bool`, và bản thân `if` có thể cho ra một giá trị.
> - `loop`, `while` và `for` lặp lại công việc. `for` trên một khoảng là lựa chọn thường dùng.
