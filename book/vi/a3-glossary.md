<!-- i18n: source=d013b583 status=draft -->

# Bảng thuật ngữ

<div class="lede">

Định nghĩa ngắn gọn cho các từ trong cuốn sách này, xếp theo thứ tự bảng chữ cái. Con số cho bạn
biết nên đọc thêm ở đâu.

</div>

| Thuật ngữ                              | Ý nghĩa                                                                                                            | Chương                                                          |
|----------------------------------------|--------------------------------------------------------------------------------------------------------------------|-----------------------------------------------------------------|
| **Bất biến (Immutable)**               | Không thể thay đổi. Biến là bất biến trừ khi được đánh dấu `mut`.                                                  | [2](02-values-and-variables.md)                                 |
| **Biến thể (Variant)**                 | Một trong các lựa chọn của một enum.                                                                               | [7](07-enums-and-match.md)                                      |
| **Biểu thức (Expression)**             | Đoạn mã tính ra một giá trị, như `a + b`.                                                                          | [3](03-functions-and-control-flow.md)                           |
| **Cargo**                              | Công cụ dựng, trình quản lý gói và trình chạy kiểm thử của Rust.                                                   | [1](01-hello-cargo.md)                                          |
| **Câu lệnh (Statement)**               | Đoạn mã làm một việc gì đó và không cho ra giá trị, như `let x = 5;`.                                              | [3](03-functions-and-control-flow.md)                           |
| **Che khuất (Shadowing)**              | Tạo một biến mới mang tên của một biến cũ.                                                                         | [2](02-values-and-variables.md)                                 |
| **Chủ sở hữu (Owner)**                 | Biến duy nhất chịu trách nhiệm về một giá trị và việc hủy nó.                                                      | [4](04-ownership.md)                                            |
| **Closure**                            | Một hàm nhỏ không tên, viết như `\|x\| x + 1`, có thể dùng các biến xung quanh nó.                                   | [11](11-closures-and-iterators.md)                              |
| **Crate**                              | Một đơn vị biên dịch: một chương trình hoặc một thư viện.                                                          | [12](12-modules-crates-tests.md)                                |
| **Dẫn xuất (Derive)**                  | `#[derive(...)]`: nhờ trình biên dịch viết giúp bạn một trait thông dụng.                                          | [6](06-structs-and-methods.md), [10](10-traits-and-generics.md) |
| **Di chuyển (Move)**                   | Chuyển quyền sở hữu từ biến này sang biến khác. Biến cũ không còn dùng được.                                       | [4](04-ownership.md)                                            |
| **Enum**                               | Một kiểu là một trong nhiều biến thể.                                                                              | [7](07-enums-and-match.md)                                      |
| **Gói (Package)**                      | Thứ mà `cargo new` tạo ra: một thư mục có tệp `Cargo.toml`.                                                        | [12](12-modules-crates-tests.md)                                |
| **Hàm liên kết (Associated function)** | Một hàm trong khối `impl` không có `self`, được gọi bằng `::`, như `String::from`.                                 | [6](06-structs-and-methods.md)                                  |
| **Heap**                               | Vùng bộ nhớ dành cho dữ liệu mà kích thước không biết trước.                                                       | [4](04-ownership.md)                                            |
| **Hủy (Drop)**                         | Dọn một giá trị và giải phóng bộ nhớ của nó khi chủ sở hữu của nó ra khỏi phạm vi.                                 | [4](04-ownership.md)                                            |
| **Iterator**                           | Thứ đưa ra từng phần tử một.                                                                                       | [11](11-closures-and-iterators.md)                              |
| **Khả biến (Mutable)**                 | Có thể thay đổi. Được đánh dấu bằng `mut`.                                                                         | [2](02-values-and-variables.md)                                 |
| **Macro**                              | Mã viết ra mã. Các macro giống hàm kết thúc bằng `!`, như `println!`.                                              | [1](01-hello-cargo.md)                                          |
| **Mảng (Array)**                       | Một danh sách kích thước cố định gồm các giá trị cùng một kiểu: `[1, 2, 3]`.                                       | [2](02-values-and-variables.md)                                 |
| **Mẫu (Pattern)**                      | Một hình dạng mà một giá trị được đem ra so sánh, trong `match`, `if let` và `let`.                                | [7](07-enums-and-match.md)                                      |
| **Mô-đun (Module)**                    | Một nhóm mã có tên bên trong một crate.                                                                            | [12](12-modules-crates-tests.md)                                |
| **Mượn (Borrow)**                      | Dùng một giá trị qua một tham chiếu mà không sở hữu nó.                                                            | [5](05-borrowing.md)                                            |
| **Ngăn xếp (Stack)**                   | Vùng bộ nhớ nhanh dành cho dữ liệu có kích thước cố định và các lời gọi hàm.                                       | [4](04-ownership.md)                                            |
| **Nhánh (Arm)**                        | Một dòng của `match`: một mẫu, `=>` và một biểu thức.                                                              | [7](07-enums-and-match.md)                                      |
| **Nhân bản (Clone)**                   | Tạo một bản sao đầy đủ, độc lập của một giá trị, bằng `.clone()`.                                                  | [4](04-ownership.md)                                            |
| **Option**                             | Một enum là `Some(value)` hoặc `None`. Thứ Rust dùng thay cho `null`.                                              | [7](07-enums-and-match.md)                                      |
| **Panic**                              | Một vụ sập làm chương trình dừng lại, dùng cho các lỗi lập trình.                                                  | [8](08-collections.md), [9](09-errors.md)                       |
| **Phạm vi (Scope)**                    | Phần mã nơi một biến tồn tại, cho đến dấu `}` đóng nó lại.                                                         | [4](04-ownership.md)                                            |
| **Phương thức (Method)**               | Một hàm thuộc về một kiểu và được gọi bằng dấu chấm.                                                               | [6](06-structs-and-methods.md)                                  |
| **Ràng buộc trait (Trait bound)**      | Một điều kiện đặt lên một kiểu tổng quát, như `T: PartialOrd`.                                                     | [10](10-traits-and-generics.md)                                 |
| **Result**                             | Một enum là `Ok(value)` hoặc `Err(error)`.                                                                         | [9](09-errors.md)                                               |
| **Sao chép (Copy)**                    | Một kiểu được sao chép thay vì bị di chuyển, chẳng hạn một số nguyên.                                              | [4](04-ownership.md)                                            |
| **Slice**                              | Một tham chiếu tới một phần của danh sách hoặc văn bản: `&s[0..3]`.                                                | [5](05-borrowing.md)                                            |
| **`&str`**                             | Một đoạn văn bản được mượn. Chuỗi literal có kiểu này.                                                             | [5](05-borrowing.md)                                            |
| **String**                             | Văn bản bạn sở hữu, có thể lớn dần.                                                                                | [8](08-collections.md)                                          |
| **Struct**                             | Một kiểu gom các trường có tên lại với nhau.                                                                       | [6](06-structs-and-methods.md)                                  |
| **Suy luận kiểu (Type inference)**     | Việc trình biên dịch tự tìm ra một kiểu giúp bạn.                                                                  | [2](02-values-and-variables.md)                                 |
| **Tham chiếu (Reference)**             | Một địa chỉ cho phép bạn với tới một giá trị mà không sở hữu nó. Viết là `&x`.                                     | [5](05-borrowing.md)                                            |
| **Thời gian sống (Lifetime)**          | Một tham chiếu còn hợp lệ trong bao lâu. Một nhãn như `'a` nối các tham chiếu đi vào một hàm với tham chiếu đi ra. | [10](10-traits-and-generics.md)                                 |
| **Tổng quát (Generic)**                | Mã hoạt động với nhiều kiểu, dùng một tham số kiểu như `T`.                                                        | [10](10-traits-and-generics.md)                                 |
| **Trait**                              | Một tập hợp phương thức mà một kiểu hứa sẽ có.                                                                     | [10](10-traits-and-generics.md)                                 |
| **Trình biên dịch (Compiler)**         | Chương trình (`rustc`) kiểm tra mã của bạn và biến nó thành một chương trình.                                      | [1](01-hello-cargo.md)                                          |
| **Tuple**                              | Một nhóm giá trị có kích thước cố định, có thể thuộc các kiểu khác nhau.                                           | [2](02-values-and-variables.md)                                 |
| **Vec**                                | Một danh sách có thể lớn dần, nằm trên heap.                                                                       | [8](08-collections.md)                                          |
