<!-- i18n: source=768e7a61 status=draft -->

# Bảng tóm tắt nhanh

<div class="lede">

Toàn bộ nội dung của cuốn sách, gói trong vài trang. Hãy dùng nó để tra cứu. Nó không thay thế các
chương.

</div>

## Biến và kiểu

| Bạn muốn                           | Bạn viết                                                 |
|------------------------------------|----------------------------------------------------------|
| Một biến cố định                   | `let x = 5;`                                             |
| Một biến có thể thay đổi           | `let mut x = 5;`                                         |
| Một hằng số                        | `const MAX: u32 = 100;`                                  |
| Một biến mới, cùng tên (che khuất) | `let x = x + 1;`                                         |
| Một kiểu ghi rõ                    | `let x: i64 = 5;`                                        |
| Chuyển đổi giữa các số             | `x as f64`                                               |
| Số nguyên                          | `i8 i16 i32 i64 i128 isize`, `u8 u16 u32 u64 u128 usize` |
| Số thực                            | `f32 f64`                                                |
| Các kiểu khác                      | `bool`, `char` (`'a'`), `&str` (`"text"`), `String`      |
| Một tuple, và các phần của nó      | `let t = (1, "a");` `t.0` `t.1`                          |
| Một mảng ba phần tử, năm số không  | `[1, 2, 3]`, `[0; 5]`                                    |

## Hàm và luồng điều khiển

| Bạn muốn                 | Bạn viết                                               |
|--------------------------|--------------------------------------------------------|
| Một hàm                  | `fn add(a: i32, b: i32) -> i32 { a + b }`              |
| Trả về sớm               | `return x;`                                            |
| If / else                | `if a > b { ... } else if a == b { ... } else { ... }` |
| If như một giá trị       | `let v = if ok { 1 } else { 2 };`                      |
| Lặp mãi, kèm một giá trị | `let r = loop { break 5; };`                           |
| While                    | `while n > 0 { n -= 1; }`                              |
| For trên một khoảng      | `for i in 0..5 { }`, `for i in 0..=5 { }`              |
| For trên một danh sách   | `for x in &list { }`, `for x in &mut list { }`         |
| Đi ngược                 | `for i in (0..5).rev() { }`                            |
| Một chú thích            | `// text`                                              |

## Quyền sở hữu và việc mượn

| Quy tắc                  | Nói bằng lời                                                                           |
|--------------------------|----------------------------------------------------------------------------------------|
| Chủ sở hữu               | Mỗi giá trị có đúng một chủ sở hữu.                                                    |
| Di chuyển                | Gán hoặc truyền một giá trị mà bạn sở hữu sẽ di chuyển nó. Tên cũ không còn dùng được. |
| Hủy                      | Khi chủ sở hữu ra khỏi phạm vi, giá trị bị hủy.                                        |
| Sao chép                 | Số, `bool`, `char` và các tuple gồm chúng được sao chép, không bị di chuyển.           |
| Nhân bản                 | `x.clone()` tạo ra một bản sao thật khi bạn yêu cầu.                                   |
| Mượn chia sẻ             | `&x`. Cho phép nhiều cái. Chỉ đọc.                                                     |
| Mượn khả biến            | `&mut x`. Chỉ một cái, và không có `&` nào đi cùng.                                    |
| Một lần mượn kéo dài     | Từ chỗ nó được tạo ra đến lần dùng cuối cùng.                                          |
| Không có tham chiếu treo | Một tham chiếu không thể sống lâu hơn giá trị nó trỏ tới.                              |

| Tham số          | Ý nghĩa                                                         |
|------------------|-----------------------------------------------------------------|
| `s: String`      | Nhận quyền sở hữu.                                              |
| `s: &str`        | Chỉ nhìn vào văn bản. Nên dùng cái này cho văn bản bạn chỉ đọc. |
| `s: &mut String` | Mượn để thay đổi.                                               |
| `xs: &[i32]`     | Nhìn vào một danh sách hoặc mảng.                               |

## Struct, enum và match

| Bạn muốn            | Bạn viết                                                             |
|---------------------|----------------------------------------------------------------------|
| Một struct          | `struct P { x: i32, y: i32 }`                                        |
| Tạo một cái         | `let p = P { x: 1, y: 2 };`                                          |
| Một phương thức     | `impl P { fn len(&self) -> i32 { self.x } }`                         |
| Một hàm liên kết    | `impl P { fn new() -> P { P { x: 0, y: 0 } } }`, gọi bằng `P::new()` |
| In để gỡ lỗi        | `#[derive(Debug)]`, rồi `{:?}` hoặc `{:#?}`                          |
| Một enum            | `enum Shape { Circle(f64), Rect { w: f64, h: f64 }, Empty }`         |
| Match               | `match v { Shape::Empty => 0.0, Shape::Circle(r) => r, _ => 1.0 }`   |
| Các mẫu trong match | `1 \| 2`, `3..=9`, `x if x > 5`, `_`                                  |
| Chỉ một trường hợp  | `if let Some(x) = opt { }`                                           |

## Option và Result

| Bạn có                                                   | Bạn viết                                              |
|----------------------------------------------------------|-------------------------------------------------------|
| Một giá trị có thể bị thiếu                              | `Option<T>`: `Some(x)` hoặc `None`                    |
| Giá trị mặc định nếu thiếu                               | `opt.unwrap_or(0)`                                    |
| Một kết quả có thể thất bại                              | `Result<T, E>`: `Ok(x)` hoặc `Err(e)`                 |
| Chuyển lỗi lên trên                                      | `let x = thing()?;` (hàm phải trả về `Result`)        |
| Phân tích văn bản                                        | `"42".parse::<i32>()`                                 |
| Option thành Result                                      | `opt.ok_or("missing")`                                |
| Một vụ sập chương trình (chỉ cho kiểm thử và thử nghiệm) | `.unwrap()`, `.expect("why")`                         |
| Một `main` có thể thất bại                               | `fn main() -> Result<(), Box<dyn std::error::Error>>` |

## Tập hợp

| Bạn muốn                 | Bạn viết                                                                     |
|--------------------------|------------------------------------------------------------------------------|
| Một danh sách            | `let mut v = vec![1, 2, 3]; v.push(4);`                                      |
| Truy cập phần tử an toàn | `v.get(i)` trả về `Option<&T>`                                               |
| Độ dài, phần tử cuối     | `v.len()`, `v.pop()`                                                         |
| Văn bản                  | `let mut s = String::from("hi"); s.push_str("!");`                           |
| Tạo văn bản              | `format!("{a}-{b}")`                                                         |
| Các ký tự của văn bản    | `s.chars()` (không bao giờ là `s[0]`)                                        |
| Một bảng băm             | `use std::collections::HashMap; let mut m = HashMap::new(); m.insert(k, v);` |
| Tra cứu                  | `m.get(&k)` trả về `Option<&V>`                                              |
| Đếm bằng bảng băm        | `*m.entry(k).or_insert(0) += 1;`                                             |
| Sắp xếp                  | `v.sort()`, `v.sort_by_key(\|x\| x.len())`                                     |

## Iterator và closure

| Bạn muốn                                            | Bạn viết                                                              |
|-----------------------------------------------------|-----------------------------------------------------------------------|
| Một closure                                         | `\|x\| x * 2`                                                           |
| Duyệt bằng mượn / bằng mượn khả biến / bằng giá trị | `.iter()` / `.iter_mut()` / `.into_iter()`                            |
| Biến đổi                                            | `.map(\|x\| x * 2)`                                                     |
| Giữ lại một số                                      | `.filter(\|x\| **x > 3)` (trên `.iter()`, là tham chiếu của tham chiếu) |
| Gom lại                                             | `.collect::<Vec<_>>()`                                                |
| Cộng lại, đếm                                       | `.sum::<i32>()`, `.count()`                                           |
| Phần tử khớp đầu tiên                               | `.find(\|x\| ...)` trả về `Option`                                      |
| Có bất kỳ / tất cả                                  | `.any(\|x\| ...)`, `.all(\|x\| ...)`                                      |
| Vị trí và phần tử                                   | `.enumerate()`                                                        |
| Ghép hai danh sách                                  | `a.iter().zip(b.iter())`                                              |

## Trait và kiểu tổng quát

| Bạn muốn                         | Bạn viết                                                   |
|----------------------------------|------------------------------------------------------------|
| Một hàm tổng quát                | `fn largest<T: PartialOrd>(xs: &[T]) -> &T`                |
| Một trait                        | `trait Speak { fn speak(&self) -> String; }`               |
| Triển khai nó                    | `impl Speak for Dog { fn speak(&self) -> String { ... } }` |
| Nhận mọi kiểu như vậy            | `fn f(x: &impl Speak)` hoặc `fn f<T: Speak>(x: &T)`        |
| Các trait thông dụng bằng derive | `#[derive(Debug, Clone, Copy, PartialEq)]`                 |
| In cho người dùng xem            | `impl std::fmt::Display for T { ... }`                     |
| Một nhãn thời gian sống          | `fn longest<'a>(a: &'a str, b: &'a str) -> &'a str`        |

## In ra

| Định dạng                           | In ra                                           |
|-------------------------------------|-------------------------------------------------|
| `{}`                                | Văn bản thường (cần `Display`)                  |
| `{:?}` / `{:#?}`                    | Dạng gỡ lỗi / trải ra nhiều dòng                |
| `{x}`                               | Biến `x`, viết ngay trong chuỗi                 |
| `{:.2}`                             | Hai chữ số thập phân                            |
| `{:>6}` `{:<6}` `{:^6}`             | Căn phải, căn trái, căn giữa trong sáu cột      |
| `{:04}`                             | Đệm số không cho đủ bốn chữ số                  |
| `println!` / `print!` / `eprintln!` | Có xuống dòng / không xuống dòng / ra lỗi chuẩn |

## Mô-đun và Cargo

| Bạn muốn                               | Bạn viết hoặc chạy                             |
|----------------------------------------|------------------------------------------------|
| Một mô-đun                             | `mod garden { pub fn plant() {} }`             |
| Một mô-đun trong một tệp               | `mod garden;` và mã nằm trong `src/garden.rs`  |
| Tên ngắn hơn                           | `use garden::plant;`                           |
| Một dự án mới                          | `cargo new name`                               |
| Kiểm tra nhanh / chạy / kiểm thử       | `cargo check` / `cargo run` / `cargo test`     |
| Truyền đối số cho chương trình của bạn | `cargo run -- arg1 arg2`                       |
| Bản dựng phát hành                     | `cargo build --release`                        |
| Thêm một thư viện                      | `cargo add name`                               |
| Định dạng / linter                     | `cargo fmt` / `cargo clippy`                   |
| Giải thích một lỗi                     | `rustc --explain E0382`                        |
| Một bài kiểm thử                       | `#[test] fn works() { assert_eq!(1 + 1, 2); }` |
