<!-- i18n: source=8bdb175a status=draft -->

# Đi tiếp từ đây

<div class="lede">

Bạn đã nắm phần cốt lõi của Rust. Trang này liệt kê những gì cuốn sách cố ý bỏ qua, theo thứ tự mà
đa số mọi người gặp chúng, và nơi để học từng phần.

</div>

## Những gì cuốn sách này đã bỏ qua

| Chủ đề                                    | Nó là gì                                                                             | Khi nào bạn cần đến                                                 |
|-------------------------------------------|--------------------------------------------------------------------------------------|---------------------------------------------------------------------|
| **Thời gian sống (lifetime), chuyên sâu** | Các struct giữ tham chiếu, và nhiều hơn một `'a`.                                    | Khi một struct cần mượn thay vì sở hữu.                             |
| **Con trỏ thông minh (smart pointer)**    | `Box<T>`, `Rc<T>`, `RefCell<T>`: những cách bổ sung để sở hữu và chia sẻ giá trị.    | Cho cây, đồ thị và trạng thái dùng chung.                           |
| **Trait object**                          | `Box<dyn Trait>`: chọn kiểu ở lúc chạy.                                              | Một danh sách gồm các kiểu khác nhau cùng chia sẻ một trait.        |
| **Luồng (thread)**                        | `std::thread`, kênh, `Arc`, `Mutex`.                                                 | Làm nhiều việc cùng lúc trên một máy.                               |
| **Bất đồng bộ (async)**                   | `async` / `await` và một runtime như Tokio.                                          | Máy chủ mạng và nhiều tác vụ đang chờ.                              |
| **Macro do bạn tự viết**                  | `macro_rules!` và macro thủ tục.                                                     | Loại bỏ mã lặp lại mà hàm không làm được.                           |
| **`unsafe`**                              | Mã mà *bạn* hứa những điều trình biên dịch không thể kiểm tra.                       | Giao tiếp với các thư viện C, và những công việc cấp thấp hiếm gặp. |
| **Thư viện xử lý lỗi**                    | `thiserror`, `anyhow`.                                                               | Các chương trình lớn hơn có nhiều loại lỗi.                         |
| **Các crate hữu ích**                     | `serde` (đọc và ghi dữ liệu), `clap` (tùy chọn dòng lệnh), `reqwest` (HTTP), `rand`. | Hầu hết các dự án thực tế.                                          |

Không chủ đề nào trong số này cần nhiều hơn những gì bạn đã biết để *bắt đầu*. Đây là những chủ đề
tiếp theo thông thường, và bạn có thể học theo thứ tự nào mà dự án của bạn đòi hỏi.

## Chuyển một ứng dụng có sẵn sang Rust

Nếu bạn đã có một ứng dụng viết bằng TypeScript, JavaScript, Python, C, Go, Ruby hoặc Java và muốn
chuyển nó sang Rust, thì đó chính là việc [Rust Anything](https://rustanything.ai) sinh ra để làm.
Nó lập kế hoạch nên chuyển phần nào trước, ghi lại những gì bản gốc làm, và kiểm tra rằng mỗi phần
Rust cho ra cùng đáp án trước khi bạn chuyển sang dùng nó. Cuốn sách này dạy ngôn ngữ. Rust Anything
giúp bạn áp dụng nó vào một codebase thật. Bài viết được nhắc đến trong *Đọc phần này trước* mô tả
cùng ý tưởng ấy ở quy mô lớn hơn nhiều: giữ bản cũ và bản mới song song, và chứng minh rằng chúng
khớp nhau.

## Sách và khóa học

- **[The Rust Programming Language](https://doc.rust-lang.org/book/)**, cuốn sách chính thức, thường
  được gọi là “the book”. Bản chính thức đã được đọc trong lúc viết cuốn này, và nó trình bày chuyên
  sâu về thời gian sống, con trỏ thông minh và luồng.
- **[The Rust Book, Brown University edition](https://rust-book.cs.brown.edu/)**. Cũng là cuốn sách
  đó nhưng có các câu đố tương tác và thêm sơ đồ về quyền sở hữu. Nghiên cứu đằng sau nó được mô tả
  trong [Phụ lục E](a5-about.md). (Trang này không mở được lúc viết sách, nên liên kết tới nó được
  dẫn mà chưa đọc.)
- **[Rust by Example](https://doc.rust-lang.org/rust-by-example/)**. Những ví dụ ngắn có thể chạy
  được cho mọi tính năng.
- **[Rustlings](https://github.com/rust-lang/rustlings)**. Những chương trình nhỏ bị hỏng để bạn
  sửa, rất tốt để luyện đọc lỗi của trình biên dịch.
- **[Tài liệu thư viện chuẩn](https://doc.rust-lang.org/std/)**. Hãy tập đọc nó sớm. Mọi kiểu và
  phương thức đều có ở đó, kèm ví dụ.
- **[docs.rs](https://docs.rs)**. Tài liệu của mọi crate trên crates.io.
- **[The Cargo Book](https://doc.rust-lang.org/cargo/)**. Mọi điều về `Cargo.toml` và các lệnh.
- **[The Rust Playground](https://play.rust-lang.org)**. Chạy một đoạn mã ngay trong trình duyệt,
  không cần cài gì.

## Ý tưởng cho dự án

Mỗi tuần hãy làm một thứ nhỏ. Một dự án là người thầy tốt nhất, và mỗi dự án dưới đây chỉ dùng những
gì bạn đã biết:

1.  **Một danh sách việc cần làm** lưu các công việc vào một tệp. (Struct, `Vec`, tệp, `Result`.)
2.  **Một công cụ đổi đơn vị** với nhiều đơn vị. (Enum, `match`, hàm.)
3.  **Một trò chơi đoán số** chọn ra một con số. (Một crate cho số ngẫu nhiên, vòng lặp, đầu vào.)
4.  **Một công cụ tóm tắt nhật ký** đếm các dòng lỗi theo loại. (`HashMap`, iterator, tệp.)
5.  **Một ngân hàng thu nhỏ** có tài khoản và chuyển khoản. (Struct, `Result`, kiểm thử.)

## Những cách để tiếp tục học

- **Đọc mã Rust của người khác.** Chọn một crate nhỏ trên [docs.rs](https://docs.rs), bấm *source*,
  rồi đọc.
- **Luôn chạy `cargo clippy`.** Các gợi ý của nó dạy bạn những cách viết quen thuộc.
- **Đọc lại [Chương 4](04-ownership.md) và [5](05-borrowing.md) sau một tháng.** Bạn sẽ ngạc nhiên
  vì chúng rõ ràng hơn nhiều.
- **Viết kiểm thử trước** cho các lỗi bạn tìm ra.
- **Nhờ giúp đỡ bằng một ví dụ nhỏ.** Cắt bớt vấn đề của bạn cho đến khi chỉ còn lại lỗi của trình
  biên dịch ([Phụ lục A](a1-reading-errors.md)), rồi đăng nó cùng toàn bộ thông báo lỗi.

Bạn không cần biết mọi thứ để viết được Rust hữu ích. Bạn cần đọc được lỗi, và bây giờ bạn đã làm
được.
