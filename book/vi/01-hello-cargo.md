<!-- i18n: source=d3597609 status=draft -->

# Xin chào, Cargo

<div class="lede">

Trong chương này, bạn sẽ cài đặt Rust, chạy chương trình đầu tiên và làm quen với công cụ bạn sẽ
dùng mỗi ngày. Bạn cũng sẽ cố ý làm hỏng chương trình, để thông báo lỗi đầu tiên bạn gặp là một
thông báo thân thiện.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách cài đặt Rust và kiểm tra xem nó có chạy không.
> - `fn main` và `println!` làm gì.
> - `cargo new`, `cargo run` và `cargo check` khớp với nhau như thế nào.
> - Cách đọc những dòng đầu tiên của một lỗi từ trình biên dịch.

## Cài đặt Rust

Rust được cài bằng một công cụ nhỏ tên là `rustup`. Nó cài trình biên dịch (`rustc`) và công cụ dựng
(`cargo`), đồng thời giữ cho chúng luôn được cập nhật.

Trên macOS, Linux, hoặc Windows có WSL, hãy chạy lệnh này trong một terminal:

**Terminal**

``` bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Trên Windows không có WSL, hãy tải và chạy `rustup-init.exe` từ
[rust-lang.org/tools/install](https://www.rust-lang.org/tools/install). Có thể nó sẽ yêu cầu bạn cài
trước các công cụ dựng C++ của Visual Studio. Hãy làm theo hướng dẫn của nó.

Đóng terminal rồi mở một cái mới. Sau đó kiểm tra cả hai công cụ:

**Terminal**

``` bash
rustc --version
cargo --version
```

**Kết quả**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
cargo 1.97.0 (c980f4866 2026-06-30)
```

Nếu thấy hai dòng phiên bản, bạn đã sẵn sàng. Nếu thấy “command not found” (“không tìm thấy lệnh”),
terminal mới chưa nhận ra bản cài đặt. Hãy đóng nó và mở một cái khác.

Bạn cũng cần một trình soạn thảo văn bản. [Visual Studio Code](https://code.visualstudio.com/) với
tiện ích mở rộng *rust-analyzer* là một lựa chọn tốt và miễn phí. Nó gạch chân các lỗi ngay khi bạn
gõ. Trình soạn thảo nào cũng dùng được cho cuốn sách này.

## Chương trình đầu tiên của bạn

> **Đoán trước đã.**
>
> Hãy đọc chương trình này. Chưa chạy vội. Bạn nghĩ nó sẽ in ra gì? Kết quả có bao nhiêu dòng?

**main.rs**

``` rust
fn main() {
    println!("Hello, Rust!");
    println!("This is my first program.");
}
```

Hãy lưu nó vào một tệp tên là `main.rs`. Sau đó biên dịch và chạy:

**Terminal**

``` bash
rustc main.rs
./main
```

Trên Windows, hãy chạy `main.exe` thay cho `./main`.

**Kết quả**

``` text
Hello, Rust!
This is my first program.
```

Hai dòng, mỗi `println!` một dòng. Nếu bạn đoán đúng, bạn đã đọc Rust đúng rồi đấy. Sau đây là việc
mà từng phần làm.

**`fn main() { ... }`** định nghĩa một *hàm* có tên `main`. Hàm là một khối mã có tên. Mọi chương
trình Rust đều bắt đầu chạy từ `main`. Cặp ngoặc nhọn `{ }` đánh dấu nơi thân hàm bắt đầu và kết
thúc.

**`println!("...")`** in ra một đoạn văn bản, rồi xuống dòng. Dấu `!` rất quan trọng. Nó cho biết
`println!` là một *macro*, không phải một hàm thông thường. Tạm thời, hãy nghĩ về macro như một hàm
được phép làm những việc đặc biệt. Macro này nhận một đoạn văn bản có những “lỗ” `{}` trong đó, và
bạn sẽ sớm dùng đến chúng.

**`;`** kết thúc một câu lệnh. Hầu như mọi dòng bên trong một hàm đều kết thúc bằng dấu chấm phẩy.

**Thụt lề** là bốn dấu cách. Rust không bắt buộc thụt lề, nhưng ai cũng dùng, và công cụ `rustfmt`
sẽ làm việc đó thay bạn.

## Cargo lo phần còn lại

Chạy `rustc` bằng tay thì được với một tệp. Chương trình thật có nhiều tệp và dùng thư viện của
người khác. Với những việc đó, bạn dùng `cargo`. Nó là công cụ dựng, trình quản lý gói và trình chạy
kiểm thử của Rust, gộp trong một chương trình (Hình 4).

<figure>
<img src="figures/compile-flow.svg"
alt="Hình 4. Từ tệp nguồn đến chương trình đang chạy. rustc kiểm tra mã của bạn trước khi tạo ra bất cứ thứ gì. Nếu các bước kiểm tra qua, bạn có một chương trình. Nếu không qua, bạn nhận được các thông báo và không có chương trình." />
<figcaption aria-hidden="true"><strong>Hình 4.</strong> Từ tệp nguồn đến chương trình đang chạy.
rustc kiểm tra mã của bạn trước khi tạo ra bất cứ thứ gì. Nếu các bước kiểm tra qua, bạn có một
chương trình. Nếu không qua, bạn nhận được các thông báo và không có chương trình.</figcaption>
</figure>

Hãy tạo một dự án mới:

**Terminal**

``` bash
cargo new hello
cd hello
```

**Kết quả**

``` text
    Creating binary (application) `hello` package
```

Cargo đã tạo một thư mục có dạng như sau:

``` text
hello/
├── Cargo.toml     tên, phiên bản và các thư viện của dự án
└── src/
    └── main.rs    mã của bạn; nó đã in sẵn "Hello, world!"
```

Giờ hãy chạy nó:

**Terminal**

``` bash
cargo run
```

**Kết quả**

``` text
   Compiling hello v0.1.0 (/home/you/hello)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.32s
     Running `target/debug/hello`
Hello, world!
```

Cargo đã biên dịch mã, đặt chương trình vào một thư mục tên là `target`, và chạy nó. Đường dẫn sau
`Compiling` sẽ là thư mục của riêng bạn. Bạn sẽ dùng ba lệnh này suốt:

| Lệnh                    | Việc nó làm                                                                                    | Khi nào dùng                                                      |
|-------------------------|------------------------------------------------------------------------------------------------|-------------------------------------------------------------------|
| `cargo run`             | Dựng, rồi chạy.                                                                                | Để xem chương trình của bạn hoạt động.                            |
| `cargo check`           | Kiểm tra mã nhưng không dựng chương trình.                                                     | Trong lúc bạn viết. Nhanh hơn nhiều.                              |
| `cargo build --release` | Dựng một chương trình mất nhiều thời gian dựng hơn nhưng chạy nhanh hơn, vào `target/release`. | Khi bạn muốn chia sẻ hoặc đo thời gian chạy của một chương trình. |

> **Mẹo.**
>
> Hãy tập thói quen chạy `cargo check` sau mỗi vài dòng. Trình biên dịch phản hồi cho bạn gần như
> ngay lập tức, khi thay đổi vừa rồi còn mới trong đầu bạn.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Python và JavaScript:** Rust được biên dịch *trước khi chạy*. Bạn dựng trước, rồi chạy kết
>   quả. Không có vòng lặp đọc-và-chạy, nhưng `cargo check` cho bạn một câu trả lời nhanh tương tự.
> - **Java và C#:** Không có máy ảo. Chương trình của bạn là mã máy gốc.
> - **C và C++:** `cargo` thay thế cùng lúc `make`, `cmake` và một trình quản lý gói. Rust không có
>   tệp tiêu đề (header).

## Lỗi đầu tiên của bạn

Trình biên dịch của Rust rất nghiêm khắc. Lúc đầu điều đó gây khó chịu. Sau một tuần, nó giống như
có một người bạn cẩn thận ngồi đọc qua vai bạn. Hãy làm quen nhé.

> **Đoán trước đã.**
>
> Đây là một chương trình có một lỗi. Bạn nghĩ lỗi nằm ở đâu? Bạn nghĩ trình biên dịch sẽ nói gì?

**src/main.rs**

``` rust
fn main() {
    println!("one")
    println!("two");
}
```

Hãy chạy `cargo run`, hoặc `cargo check`. Bạn nhận được thế này:

**Trình biên dịch nói gì**

``` text
error: expected `;`, found `println`
 --> src/main.rs:2:20
  |
2 |     println!("one")
  |                    ^ help: add `;` here
3 |     println!("two");
  |     ------- unexpected token
```

Hãy đọc một lỗi từ trên xuống dưới. Mọi lỗi của Rust đều có cùng bốn phần:

1.  **Một tiêu đề.** `error: expected ';', found 'println'`. Nó cho biết điều gì đã sai.
2.  **Một vị trí.** `--> src/main.rs:2:20` nghĩa là tệp `src/main.rs`, dòng 2, cột 20.
3.  **Đoạn mã, với các dấu bên dưới.** Dấu `^` chỉ đúng chỗ. Ở đây nó nằm ngay sau
    `println!("one")`, nơi lẽ ra phải có một dấu chấm phẩy.
4.  **Một gợi ý.** `help: add ';' here`. Trình biên dịch thường cho bạn biết cách sửa.

Hãy sửa bằng cách thêm dấu chấm phẩy. Xong. Kỹ năng không phải là tránh lỗi. Kỹ năng là đọc dòng
đầu, tìm ra vị trí, và xem các dấu hiệu nói gì. Chúng ta sẽ luyện điều này trong mọi chương.

## Thử xem

> **Thử xem.**
>
> 1.  Đổi nội dung của câu `println!` đầu tiên và chạy lại.
> 2.  Thêm một dòng thứ ba in ra tên của bạn.
> 3.  Cố ý xóa một dấu ngoặc kép đóng `"` rồi chạy `cargo check`. Đọc lỗi. Nó có rõ ràng như lỗi dấu
>     chấm phẩy không?
> 4.  Xóa dấu `!` sau một `println`. Trình biên dịch gợi ý gì?

## Tự làm

> **Tự làm.**
>
> Viết một chương trình in ra một tấm thẻ ba dòng:
>
> ``` text
> Tên: <tên của bạn>
> Đang học: Rust
> Vì: <một lý do>
> ```
>
> Hãy bắt đầu bằng `cargo new card`. Bạn chỉ cần `println!`. Nếu nó không biên dịch được, hãy đọc
> dòng đầu tiên của lỗi và nhìn số dòng.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  `rustc` và `cargo` khác nhau ở điểm nào?
> 2.  Lệnh nào kiểm tra mã của bạn thật nhanh mà không tạo ra chương trình?
> 3.  Dấu `!` trong `println!` cho bạn biết điều gì?
> 4.  Một lỗi của trình biên dịch kết thúc bằng `--> src/main.rs:7:5`. `7` và `5` nghĩa là gì?
> 5.  Vì sao Rust từ chối dựng một chương trình có lỗi, dù chỉ là lỗi nhỏ?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-01-hello-cargo)

> **Tóm tắt.**
>
> - `rustup` cài Rust. `cargo new` tạo một dự án. `cargo run` chạy nó.
> - Mọi chương trình đều bắt đầu từ `fn main`. `println!` in ra một dòng.
> - `cargo check` là cách nhanh để hỏi trình biên dịch xem nó nghĩ gì.
> - Một lỗi của trình biên dịch có tiêu đề, vị trí, đoạn mã được đánh dấu, và thường có cả cách sửa.
>   Hãy đọc từ trên xuống dưới.
