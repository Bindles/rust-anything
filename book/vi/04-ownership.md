<!-- i18n: source=5b41a157 status=draft -->

# Quyền sở hữu

<div class="lede">

Đây là ý tưởng khiến Rust khác với mọi ngôn ngữ mà bạn có thể đã biết. Phải mất một chút thời gian
mới nhìn ra nó. Hãy đọc chương này thật chậm, chạy mọi ví dụ, và hãy sẵn sàng đọc nó hai lần. Điều
đó hoàn toàn bình thường, và không có nghĩa là bạn đang học kém.

</div>

> **Bạn sẽ học được gì.**
>
> - Giá trị nằm ở đâu trong bộ nhớ: ngăn xếp (stack) và vùng nhớ heap.
> - Ba quy tắc về quyền sở hữu (ownership).
> - *Phép di chuyển* (move) là gì, và vì sao trình biên dịch không cho bạn dùng một giá trị đã bị di
>   chuyển.
> - Sự khác nhau giữa di chuyển, sao chép và nhân bản.
> - Chuyện gì xảy ra khi bạn truyền một giá trị cho một hàm.

## Vấn đề mà quyền sở hữu giải quyết

Chương trình nào cũng cần bộ nhớ cho dữ liệu của nó. Một phần bộ nhớ đó được lấy ra khi chương trình
đang chạy, ví dụ khi bạn đọc một tệp hoặc dựng một danh sách từ dữ liệu người dùng nhập vào. Phải có
ai đó trả bộ nhớ lại khi không cần nữa. Có ba cách phổ biến để làm việc này.

- **Bộ thu gom rác** (garbage collector), dùng trong Java, Go, JavaScript và, ở một dạng có liên
  quan, Python. Một phần của môi trường chạy của ngôn ngữ tìm dữ liệu không còn dùng và giải phóng
  nó. Bạn đỡ phải lo, nhưng đổi lại nó tốn thời gian và bộ nhớ trong lúc chương trình chạy.
- **Tự tay làm** (C, C++). Bạn tự giải phóng bộ nhớ. Cách này nhanh, và cũng rất dễ sai: giải phóng
  quá sớm thì bạn dùng dữ liệu đã chết, giải phóng hai lần thì làm hỏng bộ nhớ, quên giải phóng thì
  bị rò rỉ.
- **Quyền sở hữu** (Rust). Một bộ quy tắc nhỏ, do trình biên dịch kiểm tra, quyết định khi nào mỗi
  mẩu bộ nhớ được giải phóng. Không có bộ thu gom và không có lệnh `free` thủ công. Nếu mã của bạn
  vi phạm một quy tắc, nó sẽ không biên dịch được.

Cái giá của cách làm trong Rust là bạn phải học các quy tắc đó. Phần còn lại của chương này chính là
các quy tắc ấy.

## Hai nơi chứa dữ liệu: ngăn xếp và heap

Máy tính giữ dữ liệu của bạn ở hai nơi. Bạn chỉ cần hình dung đại khái về mỗi nơi.

**Ngăn xếp** (stack) nhanh và gọn gàng. Hãy nghĩ đến một chồng đĩa. Bạn chỉ có thể đặt thêm một
chiếc đĩa lên trên cùng và lấy một chiếc từ trên cùng. Mọi biến có kích thước biết trước, như `i32`,
đều nằm ở đây. Khi một hàm kết thúc, các chiếc đĩa của nó được lấy đi.

**Vùng nhớ heap** là một khoảng không gian rộng và mở. Khi bạn cần chỗ cho thứ có kích thước không
biết trước, chẳng hạn đoạn văn bản người dùng gõ vào, bạn xin một phần của heap và nhận về địa chỉ
của nó. Địa chỉ đó nhỏ và có kích thước cố định, nên nó có thể nằm trên ngăn xếp. Dữ liệu mà nó trỏ
tới vẫn ở trên heap cho đến khi có ai đó giải phóng nó.

Một `String` dùng cả hai (Hình 6). Trên ngăn xếp, nó giữ ba trường nhỏ: một con trỏ tới các ký tự,
số ký tự hiện có (*độ dài*, length), và lượng chỗ đã dành sẵn (*dung lượng*, capacity). Bản thân các
ký tự nằm trên heap.

<figure>
<img src="figures/stack-heap.svg"
alt="Hình 6. Một String nằm ở hai nơi. Phần nhỏ, có kích thước cố định nằm trên ngăn xếp và trỏ tới văn bản trên heap." />
<figcaption aria-hidden="true"><strong>Hình 6.</strong> Một String nằm ở hai nơi. Phần nhỏ, có kích
thước cố định nằm trên ngăn xếp và trỏ tới văn bản trên heap.</figcaption>
</figure>

Đây là hình ảnh cần giữ trong đầu cho phần còn lại của chương. Quyền sở hữu chủ yếu nói về phần nằm
trên heap: *ai chịu trách nhiệm giải phóng nó?*

## Ba quy tắc

> **Hình ảnh cần nhớ.**
>
> 1.  Mỗi giá trị có một **chủ sở hữu**: hiện tại, đó là một biến.
> 2.  Tại một thời điểm chỉ có thể có **một chủ sở hữu**.
> 3.  Khi chủ sở hữu **ra khỏi phạm vi**, giá trị **bị hủy** (dropped): bộ nhớ của nó được giải
>     phóng.

*Phạm vi* (scope) là phần mã nơi một biến tồn tại. Nó bắt đầu từ `let` và kết thúc ở dấu ngoặc nhọn
đóng `}` của khối chứa biến đó.

Bạn có thể xem các quy tắc này hoạt động. Chương trình dưới đây định nghĩa một kiểu nhỏ, in ra một
thông báo khi nó bị hủy. Đừng vội tìm hiểu cách viết kiểu này. Chỉ cần đọc kết quả.

> **Đoán trước đã.**
>
> Ba giá trị được tạo ra: `a`, `b` và `c`. Theo bạn, các dòng “drop” xuất hiện theo thứ tự nào?

**src/main.rs**

``` rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    {
        let _b = Noisy("b");
        println!("inner block ends");
    }
    let _c = Noisy("c");
    println!("main ends");
}
```

**Kết quả**

``` text
inner block ends
drop b
main ends
drop c
drop a
```

`b` bị hủy ngay khi khối của nó kết thúc. Ở cuối `main`, các giá trị bị hủy theo thứ tự **ngược
lại** với thứ tự chúng được tạo: `c` trước, rồi đến `a`. Bạn chưa hề viết dòng nào để giải phóng thứ
gì. Rust đã chèn lời gọi đó giúp bạn, ở dấu ngoặc nhọn đóng.

## Di chuyển một giá trị

Bây giờ đến phần làm nhiều người ngạc nhiên. Đây là một chương trình dùng số:

**src/main.rs**

``` rust
fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");
}
```

**Kết quả**

``` text
x = 5, y = 5
```

Cả hai biến đều dùng được. Bây giờ là cùng hình dạng đó, nhưng với một `String`.

> **Đoán trước đã.**
>
> Chương trình này có biên dịch được không? Chỉ có hai đáp án khả dĩ, và bạn đã biết ba quy tắc.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1;

    println!("{s1}, world!");
}
```

**Trình biên dịch nói gì**

``` text
error[E0382]: borrow of moved value: `s1`
 --> src/main.rs:5:16
  |
2 |     let s1 = String::from("hello");
  |         -- move occurs because `s1` has type `String`, which does not implement the `Copy` trait
3 |     let s2 = s1;
  |              -- value moved here
4 |
5 |     println!("{s1}, world!");
  |                ^^ value borrowed here after move
  |
help: consider cloning the value if the performance cost is acceptable
  |
3 |     let s2 = s1.clone();
  |                ++++++++
```

Nó không biên dịch được. Hãy đọc lỗi như một câu chuyện (Hình 7): `s1` ra đời ở dòng 2, bị *di
chuyển* ở dòng 3, và được dùng ở dòng 5, khi nó đã không còn nữa.

<figure>
<img src="figures/error-anatomy.svg"
alt="Hình 7. Các phần của một lỗi biên dịch, lấy từ lỗi ở trên. Các dòng dài được rút ngắn. Hãy đọc các con số theo thứ tự: lỗi gì, ở đâu, nó bắt đầu thế nào, nó bị di chuyển ở đâu, dòng nào phá vỡ quy tắc, và một gợi ý sửa lỗi." />
<figcaption aria-hidden="true"><strong>Hình 7.</strong> Các phần của một lỗi biên dịch, lấy từ lỗi ở
trên. Các dòng dài được rút ngắn. Hãy đọc các con số theo thứ tự: lỗi gì, ở đâu, nó bắt đầu thế nào,
nó bị di chuyển ở đâu, dòng nào phá vỡ quy tắc, và một gợi ý sửa lỗi.</figcaption>
</figure>

Vì sao `s1` không còn nữa? Hãy xem `let s2 = s1;` làm gì với bộ nhớ (Hình 8). Rust sao chép ba
trường nhỏ trên ngăn xếp: con trỏ, độ dài, dung lượng. Nó **không** sao chép văn bản trên heap, vì
việc đó có thể chậm nếu văn bản lớn. Bây giờ `s1` và `s2` cùng trỏ tới một dữ liệu trên heap. Nếu cả
hai đều được phép tồn tại, thì đến cuối cả hai sẽ cùng cố giải phóng nó, và bộ nhớ sẽ bị giải phóng
hai lần, một lỗi nghiêm trọng.

Quy tắc 1 và 2 ngăn điều đó xảy ra. Chỉ có thể có một chủ sở hữu, nên sau dòng `let s2 = s1;`, chủ
sở hữu là `s2`, còn `s1` không còn hợp lệ. Chúng ta nói giá trị đã được **di chuyển** (moved) từ
`s1` sang `s2`.

<figure>
<img src="figures/move.svg"
alt="Hình 8. Điều mà let s2 = s1 làm. Chỉ phần nhỏ trên ngăn xếp được sao chép. Biến cũ bị gạch bỏ, nên chỉ có một chủ sở hữu sẽ giải phóng văn bản trên heap." />
<figcaption aria-hidden="true"><strong>Hình 8.</strong> Điều mà let s2 = s1 làm. Chỉ phần nhỏ trên
ngăn xếp được sao chép. Biến cũ bị gạch bỏ, nên chỉ có một chủ sở hữu sẽ giải phóng văn bản trên
heap.</figcaption>
</figure>

Một phép di chuyển thay đổi người chịu trách nhiệm dọn dẹp. Văn bản trên heap không bị sao chép và
không có gì được giải phóng. Chỉ phần nhỏ trên ngăn xếp được sao chép (Hình 9).

<figure>
<img src="figures/ownership-timeline.svg"
alt="Hình 9. Ai sở hữu văn bản, từng dòng một. Quyền sở hữu chuyển từ s1 sang s2 ở dòng thứ hai của ví dụ, và dấu ngoặc nhọn đóng của s2 giải phóng bộ nhớ." />
<figcaption aria-hidden="true"><strong>Hình 9.</strong> Ai sở hữu văn bản, từng dòng một. Quyền sở
hữu chuyển từ s1 sang s2 ở dòng thứ hai của ví dụ, và dấu ngoặc nhọn đóng của s2 giải phóng bộ
nhớ.</figcaption>
</figure>

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Python và JavaScript:** `s2 = s1` tạo ra hai cái tên cho cùng một đối tượng, và cả hai tên đều
>   còn hợp lệ. Rust không cho phép điều đó với dữ liệu mà một biến sở hữu, vì khi ấy nó sẽ không
>   biết ai giải phóng bộ nhớ.
> - **C++:** trong C++, `s2 = s1` tạo ra một bản sao. `let s2 = s1;` của Rust hoạt động giống
>   `s2 = std::move(s1)`, chỉ khác là không có hàm khởi tạo di chuyển nào chạy, và trình biên dịch
>   **cấm** dùng `s1` sau đó.
> - **Java và Go:** bạn không bao giờ phải nghĩ đến chuyện này, vì bộ thu gom rác lo hết. Rust đòi
>   bạn suy nghĩ một chút ngay từ đầu, và đổi lại, lúc chạy không có bộ thu gom nào.

## Copy: khi di chuyển không thật sự là di chuyển

Vì sao ví dụ với `i32` chạy được? Vì một số nguyên nằm hoàn toàn trên ngăn xếp. Nó không có dữ liệu
trên heap, nên không có ai cần giải phóng và không có gì để nhầm lẫn. Kiểu như vậy được đánh dấu là
`Copy`: gán nó tạo ra một bản sao thật sự, độc lập, và cả hai biến đều còn hợp lệ.

Trong các kiểu bạn đã gặp, những kiểu sau là `Copy`: mọi số nguyên, số thực, `bool`, `char`, các
tham chiếu `&`, cùng các tuple và mảng chỉ gồm các kiểu `Copy`. `String` thì không, vì nó sở hữu dữ
liệu trên heap.

## Clone: một bản sao do bạn yêu cầu

Nếu bạn thật sự muốn có hai `String` riêng biệt, hãy nói rõ bằng `.clone()`. Nó sao chép cả dữ liệu
trên heap.

**src/main.rs**

``` rust
fn main() {
    let s1 = String::from("hello");
    let s2 = s1.clone();

    println!("s1 = {s1}, s2 = {s2}");
}
```

**Kết quả**

``` text
s1 = hello, s2 = hello
```

Bây giờ có hai chủ sở hữu của hai mẩu dữ liệu riêng biệt trên heap. Từ `.clone()` trong mã là một
tín hiệu nhỏ: *việc này có thể tốn kém.* Rust không bao giờ sao chép dữ liệu trên heap sau lưng bạn,
và từ `.clone()` chính là tín hiệu cho bạn biết việc đó đang xảy ra.

> **Chú ý.**
>
> Đừng sửa mọi lỗi về quyền sở hữu bằng cách thêm `.clone()`. Cách này chạy được, nhưng nó che đi
> câu hỏi thật sự: *phần mã này nên sở hữu dữ liệu, hay chỉ nhìn nó?* Chương tiếp theo cho bạn một
> câu trả lời tốt hơn.

## Quyền sở hữu và hàm

Truyền một giá trị cho một hàm hoạt động y hệt `let`. Nó di chuyển.

> **Đoán trước đã.**
>
> `takes` nhận một `String`. Sau lời gọi, `main` in `name`. Chương trình có chạy được không?

**src/main.rs**

``` rust
fn takes(s: String) {
    println!("{s}");
}

fn main() {
    let name = String::from("Ada");
    takes(name);
    println!("{name}");
}
```

**Trình biên dịch nói gì**

``` text
error[E0382]: borrow of moved value: `name`
 --> src/main.rs:8:16
  |
6 |     let name = String::from("Ada");
  |         ---- move occurs because `name` has type `String`, which does not implement the `Copy` trait
7 |     takes(name);
  |           ---- value moved here
8 |     println!("{name}");
  |                ^^^^ value borrowed here after move
  |
note: consider changing this parameter type in function `takes` to borrow instead if owning the value isn't necessary
```

`takes(name)` đã trao `String` cho hàm. Tham số `s` của hàm trở thành chủ sở hữu, và khi `takes` kết
thúc, `s` ra khỏi phạm vi và văn bản bị hủy. Đến dòng 8, không còn gì để in nữa.

Hãy nhìn vào `note` của trình biên dịch: *consider changing this parameter type to borrow instead*
(hãy cân nhắc đổi kiểu của tham số này để mượn thay vì sở hữu). Đó chính là ý tưởng của chương tiếp
theo.

Một cách thoát là trao giá trị lại, bằng cách trả nó về:

**src/main.rs**

``` rust
fn shout(s: String) -> String {
    let mut s = s;
    s.push('!');
    s
}

fn main() {
    let name = String::from("Ada");
    let name = shout(name);
    println!("{name}");
}
```

**Kết quả**

``` text
Ada!
```

Cách này chạy được: `name` di chuyển vào, và một chủ sở hữu mới di chuyển ra. Nhưng nó cũng vụng về.
Nếu bạn chỉ muốn hỏi “văn bản này dài bao nhiêu?” thì bạn không muốn phải trao nó đi rồi nhận lại.
Cho việc đó, Rust có *tham chiếu*.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này tạo một `String`, tạo một bản sao độc lập, thêm `!` vào bản sao và in cả hai. Hãy
> sắp xếp các dòng theo thứ tự.
>
> ``` text
> println!("{a} {b}");
> let mut b = a.clone();
> }
> let a = String::from("hi");
> fn main() {
> b.push('!');
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Xóa `.clone()` khỏi ví dụ về clone và đọc lỗi.
> 2.  Biến `x` và `y` trong ví dụ về số thành các `String`, và xem trình biên dịch báo lỗi ở dòng
>     nào.
> 3.  Trong ví dụ `Noisy`, thêm một giá trị thứ tư `_d` trong một khối bên trong mới, và dự đoán kết
>     quả trước khi chạy.
> 4.  Đổi `takes(name)` thành `takes(name.clone())`. Nó biên dịch được. Đó có phải là cách sửa đúng
>     không, hay có cách nào tốt hơn? (Hãy giữ câu trả lời của bạn; [Chương 5](05-borrowing.md) sẽ
>     quay lại câu này.)

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Hãy nêu ba quy tắc về quyền sở hữu.
> 2.  Sau `let b = a;`, khi nào bạn vẫn dùng được `a`, và khi nào thì không?
> 3.  `.clone()` làm được điều gì mà một phép di chuyển không làm?
> 4.  Khi nào một giá trị bị hủy?
> 5.  Chuyện gì xảy ra với `name` khi bạn gọi `takes(name)`, nếu `takes` có một tham số `String`?
> 6.  *Từ [Chương 3](03-functions-and-control-flow.md):* Giá trị của một khối mà dòng cuối kết thúc
>     bằng dấu chấm phẩy là gì?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-04-ownership)

> **Tóm tắt.**
>
> - Mỗi giá trị có một chủ sở hữu. Khi chủ sở hữu ra khỏi phạm vi, giá trị bị hủy.
> - Gán hoặc truyền một giá trị mà bạn sở hữu sẽ **di chuyển** nó. Biến cũ không dùng được nữa.
> - Các kiểu đơn giản, chỉ nằm trên ngăn xếp, như số, là `Copy`, nên chúng được sao chép thay vì di
>   chuyển.
> - `.clone()` tạo một bản sao thật khi bạn yêu cầu.
> - **Hình ảnh cần nhớ:** một `String` là một thứ nhỏ trên ngăn xếp, trỏ tới văn bản trên heap, và
>   có đúng một biến sở hữu nó.
