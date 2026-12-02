<!-- i18n: source=b9eac050 status=draft -->

# Sổ tay về lỗi của trình biên dịch

<div class="lede">

Bạn sẽ gặp lỗi của trình biên dịch (compiler) mỗi ngày, và chúng là người thầy nhanh nhất của Rust.
Trang này chỉ cách đọc một lỗi, rồi liệt kê những lỗi người mới học gặp nhiều nhất, bằng lời đơn
giản, kèm cách sửa thường dùng.

</div>

## Năm bước cho mọi lỗi

1.  **Đọc dòng tiêu đề.** Đó là dòng đầu tiên, bắt đầu bằng `error[E....]`. Mã trong ngoặc vuông,
    chẳng hạn `E0382`, là tên của lỗi. Bạn có thể tìm kiếm nó, hoặc chạy `rustc --explain E0382` để
    có một lời giải thích dài kèm ví dụ.
2.  **Tìm vị trí.** Dòng bắt đầu bằng `-->` cho biết tệp, dòng và cột.
3.  **Đọc các nhãn bên dưới đoạn mã.** Rust vẽ các dấu (`^^^` và `---`) kèm ghi chú ngắn. Gộp lại,
    chúng kể một câu chuyện: điều gì bắt đầu ở đâu, thay đổi ở đâu, được dùng ở đâu.
4.  **Tìm các dòng `help:` và `note:`.** Nhiều khi cách sửa đã được viết sẵn cho bạn. Hãy đọc nó
    trước khi chép theo. Đó chỉ là một gợi ý, và đôi khi nó không phải thiết kế đúng.
5.  **Sửa lỗi đầu tiên, rồi chạy lại.** Các lỗi phía sau thường do lỗi đầu gây ra. Sửa nó có thể làm
    biến mất năm lỗi khác.

Hãy chạy `cargo check` sau mỗi thay đổi nhỏ. Đó là cách nhanh nhất để hỏi trình biên dịch xem nó
nghĩ gì.

## Những lỗi bạn sẽ gặp nhiều nhất

| Mã      | Tiêu đề, nói bằng lời đơn giản                                                | Cách sửa thường dùng                                                                                                   | Chương                                                                 |
|---------|-------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------|
| `E0382` | Bạn dùng một giá trị sau khi nó đã bị di chuyển.                              | Mượn nó (`&x`) thay vì di chuyển, hoặc dùng `.clone()` nếu bạn thật sự cần một bản sao thứ hai.                        | [4](04-ownership.md)                                                   |
| `E0502` | Bạn cố thay đổi một thứ trong lúc nó đang được đọc.                           | Dùng xong phần đang đọc trước, hoặc đổi thứ tự các dòng.                                                               | [5](05-borrowing.md)                                                   |
| `E0499` | Hai `&mut` tới cùng một thứ cùng lúc.                                         | Chỉ dùng một cái tại một thời điểm. Kết thúc cái thứ nhất trước khi bắt đầu cái thứ hai.                               | [5](05-borrowing.md)                                                   |
| `E0596` | Bạn cố thay đổi một thứ qua tham chiếu `&`, hoặc qua một biến không có `mut`. | Viết `let mut x`, hoặc nhận `&mut` trong chữ ký hàm và truyền `&mut x`.                                                | [2](02-values-and-variables.md), [5](05-borrowing.md)                  |
| `E0384` | Bạn gán giá trị cho một biến không có `mut`.                                  | Viết `let mut x`.                                                                                                      | [2](02-values-and-variables.md)                                        |
| `E0308` | Kiểu không khớp: trình biên dịch mong đợi một kiểu nhưng thấy kiểu khác.      | Chuyển đổi (`as`, `.to_string()`, `.parse()`), hoặc sửa lại kiểu. Kiểm tra xem có dấu chấm phẩy thừa ở cuối hàm không. | [2](02-values-and-variables.md), [3](03-functions-and-control-flow.md) |
| `E0597` | Một tham chiếu sống lâu hơn thứ nó trỏ tới.                                   | Giữ chủ sở hữu sống lâu hơn, hoặc trả về giá trị mà bạn sở hữu, thay vì một tham chiếu.                                | [5](05-borrowing.md)                                                   |
| `E0004` | Một `match` chưa bao phủ mọi trường hợp.                                      | Thêm nhánh còn thiếu, hoặc `_ =>`.                                                                                     | [7](07-enums-and-match.md)                                             |
| `E0277` | Một kiểu không có khả năng mà đoạn mã cần (thiếu trait).                      | Thêm ràng buộc, dùng `derive` cho trait, hoặc đổi sang kiểu khác. Với `?`: trả về một `Result`.                        | [9](09-errors.md), [10](10-traits-and-generics.md)                     |
| `E0106` | Thiếu chỉ định thời gian sống (lifetime).                                     | Thêm `'a` mà trình biên dịch gợi ý.                                                                                    | [10](10-traits-and-generics.md)                                        |
| `E0603` | Bạn dùng một thứ ở chế độ riêng tư.                                           | Thêm `pub` cho nó.                                                                                                     | [12](12-modules-crates-tests.md)                                       |

Còn bốn lỗi nữa cũng hay gặp, và nguyên nhân của chúng đơn giản. Dưới đây là từng lỗi, kèm đoạn mã
gây ra nó.

### E0425: cannot find value

Một cái tên bị viết sai chính tả. Trình biên dịch còn đoán được bạn muốn viết gì.

**src/main.rs**

``` rust
fn main() {
    let total = 5;
    println!("{}", totl);
}
```

**Trình biên dịch nói gì**

``` text
error[E0425]: cannot find value `totl` in this scope
 --> src/main.rs:3:20
  |
3 |     println!("{}", totl);
  |                    ^^^^
  |
help: a local variable with a similar name exists
  |
3 |     println!("{}", total);
```

### E0599: no method named …

Bạn gọi một phương thức mà kiểu đó không có. Hãy kiểm tra chính tả, và xem trong tài liệu để biết
kiểu đó cung cấp những gì. Chẳng hạn, số nguyên có `abs` và `pow`, nhưng không có `length`.

**src/main.rs**

``` rust
fn main() {
    let n = 5;
    println!("{}", n.length());
}
```

**Trình biên dịch nói gì**

``` text
error[E0599]: no method named `length` found for type `{integer}` in the current scope
 --> src/main.rs:3:22
  |
3 |     println!("{}", n.length());
  |                      ^^^^^^ method not found in `{integer}`
```

### E0433: use of undeclared type

Bạn dùng một cái tên chưa được nhập vào. Hãy thêm dòng `use` mà trình biên dịch gợi ý.

**src/main.rs**

``` rust
fn main() {
    let mut m = HashMap::new();
    m.insert(1, 2);
}
```

**Trình biên dịch nói gì**

``` text
error[E0433]: cannot find type `HashMap` in this scope
 --> src/main.rs:2:17
  |
2 |     let mut m = HashMap::new();
  |                 ^^^^^^^ use of undeclared type `HashMap`
  |
help: consider importing this struct
  |
1 + use std::collections::HashMap;
```

### E0282: type annotations needed

Rust không suy ra được một kiểu từ đoạn mã. Hãy nói cho nó biết, bằng chú thích kiểu hoặc turbofish.

**src/main.rs**

``` rust
fn main() {
    let items = Vec::new();
    println!("{}", items.len());
}
```

**Trình biên dịch nói gì**

``` text
error[E0282]: type annotations needed for `Vec<_>`
 --> src/main.rs:2:9
  |
2 |     let items = Vec::new();
  |         ^^^^^   ---------- type must be known at this point
```

Trong chương trình này, danh sách không bao giờ nhận thêm phần tử nào, nên Rust không có cách nào
biết kiểu của nó. Hãy viết `let items: Vec<i32> = Vec::new();`, hoặc thêm một phần tử.

## Vài thói quen giúp tiết kiệm thời gian

- **Đừng đấu với trình biên dịch bằng cách đoán mò.** Hãy hỏi xem lỗi nói về ý tưởng nào. Gần như
  mọi lỗi đều là một trong các loại: *dùng sau khi di chuyển* ([Chương 4](04-ownership.md)), *mượn
  hai lần* hoặc *mượn trong lúc thay đổi* ([Chương 5](05-borrowing.md)).
- **Hãy vẽ ra.** Viết các biến thành những chiếc hộp và vẽ một mũi tên cho mỗi tham chiếu. Hình ở
  [Chương 4](04-ownership.md) giải thích được phần lớn các lỗi.
- **Làm cho ví dụ nhỏ lại.** Xóa mã đi cho đến khi chỉ còn lại lỗi. Hình dạng của vấn đề sẽ hiện rõ,
  và đó cũng là cách tốt nhất để nhờ người khác giúp.
- **Tin dòng `help:`, nhưng hãy kiểm tra.** Thêm `.clone()` hay `mut` đúng chỗ trình biên dịch bảo
  thường là đúng, và đôi khi che đi một vấn đề trong thiết kế.
- **Ngày mai hãy đọc lại lỗi đó.** Một lỗi chẳng hiểu gì hôm thứ Hai thường đọc lên như tiếng thường
  ngày vào thứ Sáu.
