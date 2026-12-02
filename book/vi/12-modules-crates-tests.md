<!-- i18n: source=611137c1 status=draft -->

# Mô-đun, crate và kiểm thử

<div class="lede">

Một chương trình chỉ có một tệp và năm mươi hàm thì rất khó đọc. Chương này chỉ cho bạn cách chia mã
thành các mô-đun và các tệp, cách dùng thư viện của người khác, và cách viết bài kiểm thử để bạn có
thể sửa mã mà không lo sợ.

</div>

> **Bạn sẽ học được gì.**
>
> - `mod`, `pub` và `use` sắp xếp mã như thế nào.
> - Cách chia một chương trình thành nhiều tệp.
> - Cách thêm một thư viện (một *crate*) bằng `cargo add`.
> - Cách viết và chạy bài kiểm thử bằng `cargo test`.

## Những từ bạn sẽ nghe thấy

- Một **gói** (package) là thứ `cargo new` tạo ra: một thư mục có tệp `Cargo.toml`.
- Một **crate** là một đơn vị biên dịch: có thể là một chương trình (*crate nhị phân*, bắt đầu từ
  `src/main.rs`) hoặc một thư viện (*crate thư viện*, bắt đầu từ `src/lib.rs`). Một gói chứa một
  hoặc nhiều crate.
- Một **mô-đun** (module) là một nhóm mã có tên bên trong một crate.

## Mô-đun

Một mô-đun gom các thành phần liên quan lại với nhau và quyết định thành phần nào được nhìn thấy từ
bên ngoài. Bạn viết một mô-đun bằng `mod`:

**src/main.rs**

``` rust
mod garden {
    pub fn plant(seed: &str) -> String {
        format!("planted {seed}")
    }

    pub mod vegetables {
        pub fn best() -> &'static str {
            "carrot"
        }
    }
}

fn main() {
    println!("{}", garden::plant("beans"));
    println!("{}", garden::vegetables::best());
}
```

**Kết quả**

``` text
planted beans
carrot
```

Các mô-đun tạo thành một cái cây (Hình 16). Bạn đi dọc theo cây bằng `::`, giống như các thư mục
trong một đường dẫn.

<figure>
<img src="figures/module-tree.svg"
alt="Hình 16. Một crate là một cây các mô-đun. Bản thân crate là gốc. Một đường dẫn như crate::kitchen::cook gọi tên một hàm bằng cách đi xuống dọc theo cây." />
<figcaption aria-hidden="true"><strong>Hình 16.</strong> Một crate là một cây các mô-đun. Bản thân
crate là gốc. Một đường dẫn như crate::kitchen::cook gọi tên một hàm bằng cách đi xuống dọc theo
cây.</figcaption>
</figure>

### Mọi thứ mặc định là riêng tư

> **Đoán trước đã.**
>
> `plant` được viết không có `pub`. `main` nằm ngoài mô-đun `garden` và gọi nó. Mã này có biên dịch
> được không?

**src/main.rs**

``` rust
mod garden {
    fn plant() {
        println!("planting");
    }
}

fn main() {
    garden::plant();
}
```

**Trình biên dịch nói gì**

``` text
error[E0603]: function `plant` is private
 --> src/main.rs:8:13
  |
8 |     garden::plant();
  |             ^^^^^ private function
  |
note: the function `plant` is defined here
 --> src/main.rs:2:5
  |
2 |     fn plant() {
  |     ^^^^^^^^^^
```

Mọi thứ bên trong một mô-đun đều là riêng tư: mã ở bên ngoài không với tới được. Thêm `pub` để chia
sẻ một thành phần. Đây là mặc định tốt. Một mô-đun có thể giấu các hàm phụ trợ của mình đi và chỉ
cho phần còn lại của chương trình thấy một nhóm hàm nhỏ, gọn gàng.

### Tên ngắn hơn với use

Viết đường dẫn dài mãi rất mệt. `use` đưa một cái tên vào phạm vi:

**src/main.rs**

``` rust
mod shapes {
    pub fn square(n: u32) -> u32 {
        n * n
    }

    pub fn cube(n: u32) -> u32 {
        n * square(n)
    }
}

use shapes::cube;

fn main() {
    println!("{}", cube(3));
    println!("{}", shapes::square(4));
}
```

**Kết quả**

``` text
27
16
```

Bạn đã dùng `use` cho `std::collections::HashMap` rồi. Bên trong một mô-đun, `super::` nghĩa là
“mô-đun ở trên mình”, còn `crate::` nghĩa là “gốc của crate này”.

## Chia thành nhiều tệp

Khi một mô-đun lớn lên, hãy cho nó một tệp riêng. Đặt mã vào `src/garden.rs`, rồi trong
`src/main.rs` viết `mod garden;` với dấu chấm phẩy thay cho cặp ngoặc nhọn. Rust sẽ tự nạp tệp đó
cho bạn.

``` text
my_project/
├── Cargo.toml
└── src/
    ├── main.rs      có dòng  mod garden;
    └── garden.rs    chứa mã của mô-đun garden
```

**src/garden.rs**

``` rust
pub fn plant(seed: &str) -> String {
    format!("planted {seed}")
}
```

**src/main.rs**

``` rust
mod garden;

fn main() {
    println!("{}", garden::plant("beans"));
}
```

Mã vẫn y hệt như khi nằm trong `mod garden { ... }`, chỉ là được chuyển đi chỗ khác. Cặp ngoặc nhọn
trở thành chính tệp, và `garden::plant` vẫn dùng được.

## Dùng một thư viện

Các thư viện của Rust được gọi là crate, và chúng được chia sẻ trên [crates.io](https://crates.io).
Bạn thêm một crate bằng `cargo add`. Ví dụ, hãy lấy `itertools`, một thư viện chứa thêm nhiều phương
thức cho iterator.

**Terminal**

``` bash
cargo new greeter
cd greeter
cargo add itertools
```

Cargo sửa `Cargo.toml` giúp bạn:

**Cargo.toml**

``` toml
[dependencies]
itertools = "0.15.0"
```

Khi bạn đọc, số phiên bản có thể đã mới hơn, và điều đó không sao. Giờ hãy dùng nó trong
`src/main.rs`:

**src/main.rs**

``` rust
use itertools::Itertools;

fn main() {
    let numbers = [1, 2, 3];
    println!("{}", numbers.iter().join(", "));
}
```

**Terminal**

``` bash
cargo run
```

**Kết quả**

``` text
   Compiling either v1.19.0
   Compiling itertools v0.15.0
   Compiling greeter v0.1.0 (/home/you/greeter)
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 2.76s
     Running `target/debug/greeter`
1, 2, 3
```

Cargo đã tải crate đó và crate mà nó phụ thuộc vào, biên dịch chúng, rồi chạy chương trình của bạn.
Lần dựng đầu tiên mất nhiều thời gian hơn, còn các lần sau dùng lại phần đã làm. Cargo cũng ghi ra
một tệp tên là `Cargo.lock`, tệp này lưu đúng các phiên bản đã dùng để ngày mai bản dựng của bạn vẫn
giống hệt hôm nay.

> **Chú ý.**
>
> Một crate là mã của người khác, và nó chạy với cùng quyền như mã của bạn. Hãy ưu tiên các crate
> được nhiều người dùng và còn được bảo trì, đọc tài liệu của chúng trên [docs.rs](https://docs.rs),
> và giữ danh sách phần phụ thuộc của bạn thật ngắn.

## Bài kiểm thử

Một bài kiểm thử là một hàm kiểm tra xem mã khác có chạy đúng không. Rust có sẵn tính năng kiểm thử,
không cần thư viện nào thêm. Bạn đánh dấu một hàm bằng `#[test]`, và dùng `assert_eq!(left, right)`
để so sánh. Một bài kiểm thử đạt nếu nó chạy xong, và thất bại nếu nó bị panic.

Thường người ta đặt các bài kiểm thử trong một mô-đun ở cuối cùng tệp, đánh dấu bằng `#[cfg(test)]`
để mô-đun đó chỉ được dựng khi bạn kiểm thử:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -5);
    }
}
```

`use super::*;` đưa mọi thứ từ mô-đun ở trên vào các bài kiểm thử. Chạy chúng bằng:

**Terminal**

``` bash
cargo test
```

**Kết quả**

``` text
running 2 tests
test tests::adds_two_numbers ... ok
test tests::adds_negative_numbers ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

(`cargo test` còn in thêm vài dòng về việc biên dịch và vị trí của các bài kiểm thử. Đây là những
dòng quan trọng.) Giờ hãy cố tình làm hỏng một bài. Đổi giá trị mong đợi của bài kiểm thử thứ hai
thành `-6`:

**src/lib.rs**

``` rust
pub fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn adds_negative_numbers() {
        assert_eq!(add(-2, -3), -6);
    }
}
```

**Trình biên dịch nói gì**

``` text
test tests::adds_negative_numbers ... FAILED
assertion `left == right` failed
left: -5
right: -6
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Một thông báo thất bại tốt cho bạn biết tên bài kiểm thử, dòng nào, và cả hai giá trị. Hãy để ý rằng
một bài kiểm thử thất bại không làm các bài khác dừng lại. Sửa lại con số, chạy lần nữa, và dòng đó
lại xanh.

> **Mẹo.**
>
> Hãy viết một bài kiểm thử mỗi khi bạn tìm ra một lỗi: trước hết viết một bài kiểm thử thất bại vì
> lỗi đó, rồi sửa mã cho đến khi nó đạt. Như vậy lỗi không thể lặng lẽ quay lại. Ở phần sau của cuốn
> sách, ví dụ lớn nhất là [Chương 13](13-project-wordfreq.md), nơi các bài kiểm thử cho chúng ta sự
> tự tin để sửa mã.

Bạn cũng có thể kiểm thử rằng một điều gì đó sẽ đi sai, bằng `#[should_panic]`, và các bài kiểm thử
có thể trả về một `Result` để bạn dùng được `?` bên trong. Còn bây giờ, `assert_eq!` và `assert!` đã
đáp ứng phần lớn nhu cầu.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **JavaScript:** `cargo test` giống Jest hay Vitest, nhưng có sẵn. **Python:** giống `pytest`,
>   với bài kiểm thử nằm ngay cạnh mã.
> - **Java:** `mod tests` giống một lớp JUnit nằm trong cùng tệp. **Go:** cùng ý tưởng với
>   `go test`.
> - **npm, pip, Maven:** `Cargo.toml` là `package.json`, và `Cargo.lock` là `package-lock.json`.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này có một mô-đun với một hàm công khai, và `main` gọi hàm đó thông qua một câu
> `use`. Hãy sắp xếp các dòng theo thứ tự.
>
> ``` text
>     pub fn hello() -> &'static str {
> mod greet {
> use greet::hello;
> }
>     }
> fn main() {
>         "hello"
> }
>     println!("{}", hello());
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Xóa `pub` khỏi `garden::vegetables` và đọc lỗi.
> 2.  Thêm một `#[test]` cho `cube` (trong ví dụ về mô-đun), rồi chạy `cargo test`.
> 3.  Chạy `cargo add fastrand` trong một dự án mới và xem `Cargo.toml` đã thay đổi thế nào.
> 4.  Viết một bài kiểm thử mà bạn chắc là sẽ thất bại, và đọc toàn bộ thông báo thất bại.

## Tự làm

> **Tự làm.**
>
> Tạo một dự án với một mô-đun `temperature` có hai hàm công khai, `c_to_f` và `f_to_c`, từ [Chương
> 2](02-values-and-variables.md). Chuyển mô-đun đó sang một tệp riêng. Thêm một mô-đun kiểm thử để
> kiểm tra `c_to_f(100.0) == 212.0` và kiểm tra rằng chuyển đi rồi chuyển lại cho ra cùng một giá
> trị (với một giá trị biểu diễn chính xác được trong số thực dấu phẩy động, chẳng hạn `0.0`).

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Gói, crate và mô-đun khác nhau thế nào?
> 2.  Các thành phần trong một mô-đun mặc định là công khai hay riêng tư? Làm sao để thay đổi?
> 3.  `use` làm gì?
> 4.  Lệnh nào thêm một thư viện vào dự án của bạn?
> 5.  `#[cfg(test)]` làm gì?
> 6.  *Từ [Chương 10](10-traits-and-generics.md):* Ràng buộc trait (trait bound) là gì?
> 7.  *Từ [Chương 11](11-closures-and-iterators.md):* `.collect()` làm gì?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-12-modules-crates-tests)

> **Tóm tắt.**
>
> - Một gói chứa các crate. Một crate là một cây các mô-đun. Đường dẫn dùng `::`.
> - Mọi thứ đều riêng tư cho đến khi bạn viết `pub`. `use` rút ngắn đường dẫn.
> - `mod name;` nạp một mô-đun từ `name.rs`.
> - `cargo add` thêm một thư viện. `Cargo.lock` ghim đúng các phiên bản.
> - `#[test]` và `assert_eq!` tạo nên một bài kiểm thử. `cargo test` chạy tất cả.
