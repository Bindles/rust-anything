# Đáp án

<a id="answers-01-hello-cargo"></a>

## Chương 1: Xin chào, Cargo

1.  `rustc` là trình biên dịch cho một tệp. `cargo` là công cụ dựng: nó tạo dự án, chạy `rustc` thay
    bạn, tải thư viện và chạy kiểm thử.
2.  `cargo check`.
3.  Rằng đó là một macro, không phải một hàm thông thường.
4.  Dòng 7, cột 5 của `src/main.rs`.
5.  Rust kiểm tra một chương trình trước khi nó chạy, để một lỗi chỉ tốn của bạn vài giây ngay bây
    giờ thay vì một lần sập chương trình về sau. Nếu có lỗi, thì không có chương trình nào để chạy.

<a id="answers-02-values-and-variables"></a>

## Chương 2: Giá trị và biến

1.  `mut`, như trong `let mut x = 1;`.
2.  `mut` cho phép một biến đổi giá trị, và kiểu vẫn giữ nguyên. Che khuất tạo ra một biến mới trùng
    tên, nên kiểu có thể thay đổi. Hãy dùng che khuất để biến một giá trị sang dạng khác, chẳng hạn
    từ văn bản thành số.
3.  `x` là `f64`. `y` là `i32`.
4.  Không. `5` là một số nguyên còn `2.5` là một số thực, và Rust không trộn chúng. Hãy viết
    `let total: f64 = 5.0 + 2.5;` để các con số và kiểu đã khai báo đều là số thực.
5.  `cargo check`.
6.  Nó in một giá trị theo định dạng gỡ lỗi, dùng được cho tuple, mảng và nhiều kiểu khác.

**Sắp xếp các dòng theo thứ tự.** `width` và `height` đứng trước `area`, vì `area` dùng chúng. Mọi
dòng còn lại nằm giữa `fn main() {` và `}`.

``` rust
fn main() {
    let width = 3;
    let height = 4;
    let area = width * height;
    println!("area = {area}");
}
```

**Kết quả**

``` text
area = 12
```

<a id="answers-03-functions-and-control-flow"></a>

## Chương 3: Hàm và luồng điều khiển

1.  Trình biên dịch nói `mismatched types`: nó mong đợi `i32` nhưng thấy `()`. Hãy xóa dấu chấm phẩy
    để `a * b` là biểu thức được trả về.
2.  `3`. Dòng cuối không có dấu chấm phẩy, nên nó là giá trị của khối.
3.  Không. Khoảng `1..5` dừng trước 5. Hãy dùng `1..=5` để bao gồm nó.
4.  Điều kiện của một `if` phải là một `bool`. Rust không coi con số là đúng hay sai, nên một lỗi
    như `if x = 5` không thể lọt qua.
5.  Nó che khuất `x`: câu `let` thứ hai tạo một biến mới, và biến cũ bị che đi. Nó chạy được vì che
    khuất tạo ra một biến mới, và biến mới được phép có kiểu khác.
6.  Viết `let mut x = ...;`.

**Sắp xếp các dòng theo thứ tự.**

``` rust
fn main() {
    let mut n = 3;
    while n > 0 {
        println!("{n}");
        n -= 1;
    }
    println!("go!");
}
```

**Kết quả**

``` text
3
2
1
go!
```

<a id="answers-04-ownership"></a>

## Chương 4: Quyền sở hữu

1.  Mỗi giá trị có một chủ sở hữu. Tại một thời điểm chỉ có một chủ sở hữu. Khi chủ sở hữu ra khỏi
    phạm vi, giá trị bị hủy.
2.  Bạn vẫn dùng được `a` nếu kiểu của nó là `Copy`, như số nguyên, số thực, `bool` hoặc `char`. Bạn
    không dùng được nếu nó sở hữu dữ liệu trên heap, như `String`, vì nó đã được di chuyển sang `b`.
3.  `.clone()` tạo ra một bản sao đầy đủ, độc lập, kể cả dữ liệu trên heap. Một phép di chuyển chỉ
    đổi chủ sở hữu và không sao chép dữ liệu nào trên heap.
4.  Khi chủ sở hữu của nó ra khỏi phạm vi, tức là ở dấu ngoặc nhọn đóng của khối chứa chủ sở hữu đó.
    Nếu nó đã được di chuyển, thì phạm vi của chủ sở hữu mới quyết định.
5.  `String` di chuyển vào trong hàm. `name` không thể dùng được nữa trong `main`, và văn bản bị hủy
    khi `takes` kết thúc, trừ khi nó được trả về.
6.  `()`, nghĩa là “không có gì”. Dấu chấm phẩy biến dòng cuối thành một câu lệnh.

**Sắp xếp các dòng theo thứ tự.** `a` phải tồn tại trước khi được nhân bản, và `b` phải tồn tại (và
phải là `mut`) trước `push`.

``` rust
fn main() {
    let a = String::from("hi");
    let mut b = a.clone();
    b.push('!');
    println!("{a} {b}");
}
```

**Kết quả**

``` text
hi hi!
```

<a id="answers-05-borrowing"></a>

## Chương 5: Tham chiếu và việc mượn

1.  `&` là một lần mượn chỉ đọc, và có thể có nhiều cái. `&mut` cho phép bạn thay đổi giá trị, và
    tại một thời điểm chỉ có thể có một cái, đồng thời không có `&` nào khác còn sống.
2.  Tại bất kỳ thời điểm nào, bạn có thể có nhiều người đọc (`&`) hoặc một người ghi (`&mut`), không
    bao giờ cả hai.
3.  `first` là một người đọc, `push` là một người ghi, và `first` được dùng sau khi người ghi bắt
    đầu. `push` có thể chuyển dữ liệu đi nơi khác, khiến `first` trỏ vào bộ nhớ đã được giải phóng.
4.  `&str`, một tham chiếu tới văn bản nằm bên trong chương trình.
5.  Tham số `&str` chấp nhận các chuỗi literal, các slice của chuỗi và cả `String` (được mượn bằng
    `&`). Tham số `&String` chỉ chấp nhận một `String`.
6.  `String` đã được di chuyển từ `a` sang `b`. Bây giờ `b` là chủ sở hữu, và `a` không còn hợp lệ.
7.  `()`, vì dấu chấm phẩy biến nó thành một câu lệnh. Đó là một lỗi kiểu khi hàm đã hứa trả về thứ
    khác.

**Sắp xếp các dòng theo thứ tự.** Hàm đứng trước. Bên trong `main`, `text` phải được khai báo với
`mut` trước khi được cho mượn bằng `&mut`.

``` rust
fn add_world(s: &mut String) {
    s.push_str(" world");
}

fn main() {
    let mut text = String::from("hello");
    add_world(&mut text);
    println!("{text}");
}
```

**Kết quả**

``` text
hello world
```

<a id="answers-06-structs-and-methods"></a>

## Chương 6: Struct và phương thức

1.  Phương thức có `self` (ở một dạng nào đó) làm tham số đầu tiên và được gọi bằng dấu chấm, như
    `r.area()`. Hàm liên kết không có `self` và được gọi bằng `::`, như `Rectangle::new(3, 4)`.
2.  `&self` mượn để đọc, `&mut self` mượn để thay đổi, còn `self` lấy quyền sở hữu, nên bên gọi
    không dùng được giá trị đó nữa.
3.  `#[derive(Debug)]`.
4.  Không. Hoặc cả biến là `mut`, hoặc không.
5.  `grow` cần một tham chiếu khả biến, mà điều đó đòi hỏi `let mut big`. Một `let` thường làm biến
    chỉ đọc.
6.  Nó được di chuyển vào hàm, và biến của bạn không dùng được nữa, trừ khi struct là `Copy` hoặc
    hàm trả nó lại.

**Sắp xếp các dòng theo thứ tự.** Struct đứng đầu, rồi đến `impl` của nó, rồi đến `main`.

``` rust
struct Counter {
    count: u32,
}

impl Counter {
    fn increment(&mut self) {
        self.count += 1;
    }
}

fn main() {
    let mut c = Counter { count: 0 };
    c.increment();
    println!("{}", c.count);
}
```

**Kết quả**

``` text
1
```

<a id="answers-07-enums-and-match"></a>

## Chương 7: Enum, Option và match

1.  Mọi giá trị có thể có đều phải có một nhánh, nếu không mã sẽ không biên dịch được. Điều này hữu
    ích vì khi sau này bạn thêm một biến thể, trình biên dịch chỉ ra mọi `match` cần cập nhật.
2.  `Some(5)` là một chiếc hộp đựng con số 5. `None` là một chiếc hộp rỗng. Cả hai đều có kiểu
    `Option<i32>`.
3.  Chúng là hai kiểu khác nhau. `Option` có thể rỗng, và Rust bắt bạn quyết định làm gì trong
    trường hợp đó trước khi dùng được con số bên trong.
4.  Khi bạn chỉ quan tâm đến một mẫu và muốn bỏ qua phần còn lại.
5.  “Mọi trường hợp còn lại”. Nó khớp với mọi giá trị và không gán giá trị đó cho một cái tên nào.
6.  `&self` mượn giá trị để đọc nó. `&mut self` mượn nó để thay đổi.
7.  Một, và khi đó không được có tham chiếu `&` nào cùng tồn tại.

**Sắp xếp các dòng theo thứ tự.**

``` rust
enum Light { Red, Green }

fn name(light: Light) -> &'static str {
    match light {
        Light::Red => "stop",
        _ => "go",
    }
}

fn main() {
    println!("{}", name(Light::Red));
    println!("{}", name(Light::Green));
}
```

**Kết quả**

``` text
stop
go
```

<a id="answers-08-collections"></a>

## Chương 8: Tập hợp: Vec, String và HashMap

1.  `v.get(i)` trả về một `Option`: `Some(&item)` hoặc `None`. `v[i]` trả về chính phần tử, hoặc gây
    panic nếu `i` nằm ngoài phạm vi.
2.  Một vòng `for` duyệt một `Vec` theo giá trị sẽ lấy nó đi (một phép di chuyển). Hãy viết
    `for x in &v` để mượn nó.
3.  Văn bản là UTF-8, và một ký tự có thể dùng nhiều byte, nên một chỉ số đơn lẻ sẽ không có nghĩa
    là một ký tự. Hãy dùng `.chars()`, hoặc một khoảng byte nếu bạn chắc chắn.
4.  Nó cộng một vào số đếm của `word`, bắt đầu từ không nếu từ đó mới.
5.  `HashMap` không có thứ tự cố định, nên kết quả in ra có thể thay đổi giữa các lần chạy.
6.  `Some(value)` và `None`.
7.  `push` có thể di chuyển các phần tử sang một khối bộ nhớ lớn hơn, nên tham chiếu có thể trỏ tới
    vùng nhớ đã được giải phóng. Rust thực thi quy tắc người đọc/người ghi ngay lúc biên dịch.

**Sắp xếp các dòng theo thứ tự.**

``` rust
fn main() {
    let mut passed = Vec::new();
    for s in [30, 80, 55, 10] {
        if s > 50 {
            passed.push(s);
        }
    }
    println!("{}", passed.len());
}
```

**Kết quả**

``` text
2
```

<a id="answers-09-errors"></a>

## Chương 9: Xử lý lỗi

1.  Panic dành cho lỗi lập trình, và kết thúc chương trình: một chỉ số vượt quá cuối một `Vec`.
    `Result` dành cho những thất bại nằm trong dự kiến mà bên gọi nên xử lý: phân tích một văn bản
    không phải là số.
2.  `Ok(T)` cho thành công và `Err(E)` cho thất bại.
3.  Với `Err`, nó trả lỗi đó về từ hàm hiện tại ngay lập tức. Với `Ok`, nó đưa cho bạn giá trị bên
    trong và hàm đi tiếp.
4.  `?` cần một nơi để trả lỗi về. Mặc định `main` trả về `()`, không chứa được một lỗi. Hãy sửa nó
    để trả về một `Result`.
5.  Ổn: trong một bài kiểm thử, trong một thử nghiệm nhanh, hoặc trên một literal mà bạn biết là hợp
    lệ. Không ổn: trên dữ liệu người dùng nhập, nội dung tệp hay dữ liệu mạng.
6.  `Option` nói “một giá trị hoặc không có gì” (`Some` / `None`). `Result` nói “một giá trị hoặc
    một lỗi giải thích điều gì đã sai” (`Ok` / `Err`).
7.  `None`. Phương thức `get` trả về một `Option`, và không có phần tử nào ở chỉ số 99.

**Sắp xếp các dòng theo thứ tự.**

``` rust
use std::num::ParseIntError;

fn double(text: &str) -> Result<i32, ParseIntError> {
    let n: i32 = text.parse()?;
    Ok(n * 2)
}

fn main() {
    println!("{:?}", double("21"));
}
```

**Kết quả**

``` text
Ok(42)
```

<a id="answers-10-traits-and-generics"></a>

## Chương 10: Trait và kiểu tổng quát, một cách nhẹ nhàng

1.  `T` đại diện cho một kiểu bất kỳ. `: PartialOrd` giới hạn nó ở những kiểu có thể so sánh bằng
    `<` và `>`, nhờ đó hàm mới so sánh được hai giá trị của kiểu ấy.
2.  Một danh sách có tên gồm các phương thức mà một kiểu hứa sẽ cung cấp, để có thể viết mã cho “bất
    kỳ kiểu nào có những thứ này”.
3.  `Debug` in ra dạng dành cho lập trình viên (`{:?}`), và bạn có thể dẫn xuất nó. `Display` in ra
    dạng dành cho người dùng (`{}`), và bạn phải tự viết.
4.  Struct được sao chép khi gán và khi truyền vào hàm, thay vì bị di chuyển, nên biến cũ vẫn dùng
    được. Mọi trường của nó cũng phải là `Copy`.
5.  Tham chiếu được trả về mượn từ những đầu vào nào, để nó kiểm tra được rằng kết quả không sống
    lâu hơn chúng. Nó không làm thay đổi việc bất cứ thứ gì sống bao lâu.
6.  Một enum tổng quát có hai biến thể, `Some(T)` và `None`.
7.  Phép di chuyển đổi chủ sở hữu và làm biến cũ không dùng được nữa. Phép sao chép nhân đôi một giá
    trị nhỏ chỉ nằm trên ngăn xếp, và cả hai vẫn dùng được.

**Sắp xếp các dòng theo thứ tự.**

``` rust
trait Area {
    fn area(&self) -> u32;
}

struct Square(u32);

impl Area for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }
}

fn main() {
    let s = Square(4);
    println!("{}", s.area());
}
```

**Kết quả**

``` text
16
```

<a id="answers-11-closures-and-iterators"></a>

## Chương 11: Closure và iterator

1.  Một closure có hai tham số, `a` và `b`, trả về tổng của chúng.
2.  Một closure bắt giữ các biến từ nơi nó được tạo ra, thường là bằng cách mượn chúng. Một hàm
    không có môi trường xung quanh như vậy.
3.  Các phương thức như `map` và `filter` chỉ xây dựng một kế hoạch. Công việc diễn ra khi có thứ gì
    đó xin kết quả, như `collect`, `sum` hay một vòng lặp `for`.
4.  `.iter()` mượn từng `String` (`&String`) và để yên danh sách. `.into_iter()` lấy từng `String`
    ra khỏi danh sách và dùng hết danh sách.
5.  Nó cần biết phải xây dựng loại tập hợp nào. Hãy nói cho nó biết bằng một chú thích kiểu
    (`let v: Vec<i32> = ...`) hoặc turbofish (`.collect::<Vec<i32>>()`).
6.  Nó trả lỗi đó về từ hàm hiện tại ngay lập tức.
7.  Một `Option`: `Some(&item)` nếu chỉ số hoặc khóa tồn tại, `None` nếu không.

**Sắp xếp các dòng theo thứ tự.**

``` rust
fn main() {
    let numbers = vec![1, 2, 3];
    let total: i32 = numbers
        .iter()
        .map(|n| n * n)
        .sum();
    println!("{total}");
}
```

**Kết quả**

``` text
14
```

<a id="answers-12-modules-crates-tests"></a>

## Chương 12: Mô-đun, crate và kiểm thử

1.  Một gói là thứ Cargo dựng: một thư mục có `Cargo.toml`. Một crate là một chương trình hoặc một
    thư viện bên trong gói đó. Một mô-đun là một nhóm mã có tên bên trong một crate.
2.  Riêng tư. Thêm `pub` trước một thành phần để nó được nhìn thấy từ bên ngoài mô-đun.
3.  Nó đưa một cái tên vào phạm vi để bạn dùng tên ngắn thay cho đường dẫn đầy đủ.
4.  `cargo add <name>`.
5.  Nó đánh dấu mã chỉ được biên dịch khi bạn chạy các bài kiểm thử, nên các hàm phụ trợ của kiểm
    thử không lọt vào chương trình bình thường của bạn.
6.  Một điều kiện đặt lên một kiểu tổng quát, như `T: PartialOrd`, cho biết kiểu đó phải làm được
    những gì.
7.  Nó chạy chuỗi xử lý của iterator và gom các phần tử vào một tập hợp mới, chẳng hạn một `Vec`.

**Sắp xếp các dòng theo thứ tự.**

``` rust
mod greet {
    pub fn hello() -> &'static str {
        "hello"
    }
}

use greet::hello;

fn main() {
    println!("{}", hello());
}
```

**Kết quả**

``` text
hello
```

<a id="answers-13-project-wordfreq"></a>

## Chương 13: Dự án: bộ đếm từ

1.  Nó nhận văn bản và trả về một giá trị, không có tệp hay đầu vào nào, nên một bài kiểm thử có thể
    gọi nó với một chuỗi nhỏ và so sánh kết quả. `main` đọc tệp và in ra, nên khó kiểm tra hơn.
2.  Nó chỉ đọc văn bản. Một `&str` là một phép mượn, nên bên gọi giữ quyền sở hữu và có thể truyền
    một literal, một `String` hoặc một slice.
3.  Nó phá thế hòa. Nếu hai phần tử bằng nhau về số lần đếm, `then` so sánh chúng theo từ.
4.  Mọi thứ đã chạy xong, và không có giá trị nào để trả về. `Ok` là biến thể thành công, còn `()`
    nghĩa là “không có gì”.
5.  `fs::read_to_string(path)?` trả về một `Err`, và `?` trả lỗi đó ra khỏi `main`, nên chương trình
    in nó ra và thoát với một mã thất bại.
6.  Nó dùng được giá trị mà không sở hữu nó. Chủ sở hữu vẫn giữ giá trị, và phép mượn kết thúc khi
    hàm trả về.
7.  Không. `word` đã được di chuyển vào bảng, nên giờ bảng sở hữu nó. `String` không phải là `Copy`.
