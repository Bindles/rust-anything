<!-- i18n: source=73d54996 status=draft -->

# Closure và iterator

<div class="lede">

Vòng lặp có biến đếm và các câu `if` đều dùng được, nhưng nhiều lập trình viên Rust thích một phong
cách ngắn gọn hơn: mô tả từng bước điều gì sẽ xảy ra với một danh sách, rồi để Rust lo việc lặp.
Phong cách đó dựa trên hai ý tưởng: những hàm nhỏ không tên gọi là closure, và iterator.

</div>

> **Bạn sẽ học được gì.**
>
> - Closure là gì, và nó dùng được các biến xung quanh như thế nào.
> - Iterator là gì, và `map`, `filter`, `sum` và `collect` khớp với nhau ra sao.
> - Vì sao mã iterator là “lười”.
> - Sự khác nhau giữa `iter()`, `iter_mut()` và `into_iter()`.

## Closure

Một **closure** là một hàm nhỏ viết ngay giữa đoạn mã khác, không có tên. Các tham số của nó nằm
giữa hai gạch đứng `| |`, và phần thân theo sau.

**src/main.rs**

``` rust
fn main() {
    let add = |a, b| a + b;
    let double = |x: i32| x * 2;

    println!("{}", add(2, 3));
    println!("{}", double(21));
}
```

**Kết quả**

``` text
5
42
```

Bạn có thể bỏ qua các kiểu, vì Rust tự suy ra chúng từ cách closure được dùng. Nếu thân có nhiều hơn
một dòng, hãy dùng dấu ngoặc nhọn, giống như với một hàm.

Một closure còn có thể **dùng các biến xung quanh nó**. Một hàm thông thường thì không.

**src/main.rs**

``` rust
fn main() {
    let factor = 3;
    let times_factor = |x: i32| x * factor;

    println!("{}", times_factor(5));
    println!("{}", times_factor(10));
}
```

**Kết quả**

``` text
15
30
```

Closure *bắt giữ (capture)* `factor` bằng cách mượn nó, nên các quy tắc quen thuộc vẫn áp dụng: khi
closure còn tồn tại, `factor` không thể bị thay đổi. Nếu bạn cần closure lấy quyền sở hữu, hãy đặt
từ `move` trước hai gạch đứng. Bạn sẽ cần điều đó chủ yếu khi bắt đầu dùng luồng (thread), nên chúng
ta để dành cho sau.

Closure thường được truyền cho những hàm khác cần một chút hành vi từ bạn. Nổi tiếng nhất là các
phương thức iterator ở phần tiếp theo.

## Iterator

Một **iterator** là thứ đưa cho bạn từng phần tử một. Bạn đã dùng một cái rồi trong `for x in &v`.
Vòng lặp `for` xin iterator phần tử tiếp theo cho đến khi hết.

Iterator có rất nhiều phương thức hữu ích. Đây là mẫu phổ biến nhất trong Rust, một *chuỗi xử lý
(pipeline)*: bắt đầu với một số phần tử, biến đổi chúng từng bước, và gom kết quả lại (Hình 15).

<figure>
<img src="figures/iterator.svg"
alt="Hình 15. Một chuỗi xử lý iterator. Mỗi bước làm một việc nhỏ. Không có gì chạy cho đến khi collect xin kết quả." />
<figcaption aria-hidden="true"><strong>Hình 15.</strong> Một chuỗi xử lý iterator. Mỗi bước làm một
việc nhỏ. Không có gì chạy cho đến khi collect xin kết quả.</figcaption>
</figure>

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];

    let result: Vec<i32> = numbers
        .iter()
        .filter(|n| *n % 2 == 0)
        .map(|n| n * 10)
        .collect();

    println!("{:?}", result);
}
```

**Kết quả**

``` text
[20, 40, 60]
```

Hãy đọc nó từ trên xuống như một câu: *lấy các số, giữ lại những số chẵn, nhân mỗi số với mười, gom
vào một danh sách.*

- `.iter()` bắt đầu một iterator **mượn** từng phần tử (nên mỗi `n` là một `&i32`).
- `.filter(|n| ...)` giữ lại những phần tử mà closure trả về `true`. Ở đây `n` là một `&&i32`. Dấu
  `*n` bỏ bớt một `&`, và Rust vẫn dùng được một `&i32` với `%`. Để lấy con số trơn, hãy viết `**n`,
  như ví dụ tiếp theo.
- `.map(|n| n * 10)` biến mỗi phần tử thành một thứ khác.
- `.collect()` gom các kết quả vào một tập hợp mới. Chú thích kiểu `Vec<i32>` cho nó biết loại nào.

Những phương thức khác bạn sẽ dùng suốt:

**src/main.rs**

``` rust
fn main() {
    let numbers = vec![4, 8, 15, 16, 23, 42];

    let total: i32 = numbers.iter().sum();
    let how_many = numbers.iter().filter(|n| **n > 10).count();
    let first_big = numbers.iter().find(|n| **n > 10);
    let any_odd = numbers.iter().any(|n| n % 2 == 1);
    let all_pos = numbers.iter().all(|n| *n > 0);

    println!("total = {total}");
    println!("over ten: {how_many}");
    println!("first over ten: {:?}", first_big);
    println!("any odd? {any_odd}, all positive? {all_pos}");

    for (i, n) in numbers.iter().enumerate().take(2) {
        println!("item {i} is {n}");
    }

    let names = ["Ada", "Grace"];
    let ages = [36, 45];
    for (name, age) in names.iter().zip(ages.iter()) {
        println!("{name} is {age}");
    }
}
```

**Kết quả**

``` text
total = 108
over ten: 4
first over ten: Some(15)
any odd? true, all positive? true
item 0 is 4
item 1 is 8
Ada is 36
Grace is 45
```

`sum` cộng tất cả lại. `count` đếm. `find` đưa ra phần tử khớp đầu tiên, dưới dạng một `Option` vì
có thể không có phần tử nào. `any` và `all` trả lời các câu hỏi có hoặc không. `enumerate` ghép mỗi
phần tử với vị trí của nó, và `zip` duyệt hai danh sách song song. `take(2)` dừng lại sau hai phần
tử.

### Iterator là “lười”

Các phương thức như `map` và `filter` không làm việc gì khi bạn gọi chúng. Chúng chỉ xây dựng một
*kế hoạch*. Công việc chỉ diễn ra khi có thứ gì đó xin kết quả, như `collect`, `sum` hay một vòng
lặp `for`.

> **Đoán trước đã.**
>
> Chương trình này tạo một iterator có `println!` bên trong, rồi in “before collect”, rồi mới gom
> kết quả. Các dòng xuất hiện theo thứ tự nào?

**src/main.rs**

``` rust
fn main() {
    let v = vec![1, 2, 3];
    let it = v.iter().map(|x| {
        println!("visiting {x}");
        x * 2
    });
    println!("before collect");
    let out: Vec<i32> = it.collect();
    println!("{:?}", out);
}
```

**Kết quả**

``` text
before collect
visiting 1
visiting 2
visiting 3
[2, 4, 6]
```

Không phần tử nào được ghé thăm cho đến khi `collect` chạy. Sự lười biếng là điều tốt: một chuỗi xử
lý duyệt dữ liệu đúng một lượt và không tạo danh sách tạm giữa các bước, nên trong bản dựng phát
hành (release) nó thường chạy nhanh gần bằng vòng lặp bạn tự viết tay.

## Ba cách bắt đầu một iterator

Cách một iterator đối xử với các phần tử rất quan trọng đối với quyền sở hữu. Có ba cách bắt đầu
thông dụng:

| Phương thức                                 | Đưa cho bạn                                  | Danh sách sau đó |
|---------------------------------------------|----------------------------------------------|------------------|
| `.iter()`                                   | `&T`: một lần mượn từng phần tử              | Vẫn là của bạn   |
| `.iter_mut()`                               | `&mut T`: một lần mượn khả biến từng phần tử | Vẫn là của bạn   |
| `.into_iter()` trên một `Vec` mà bạn sở hữu | `T`: chính từng phần tử                      | **Bị dùng hết**  |

(`.into_iter()` trên một danh sách *được mượn*, như trong `for x in &v`, đưa ra `&T` và để yên danh
sách.) Hãy dùng `.iter()` trừ khi bạn có lý do không dùng. `into_iter()` dành cho lúc bạn muốn lấy
các phần tử ra, chẳng hạn để di chuyển các `String` vào một danh sách mới. Sau đó, danh sách cũ
không còn nữa, và đây chính là phép di chuyển bạn đã học ở [Chương 4](04-ownership.md):

**src/main.rs**

``` rust
fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
    println!("{:?}", upper);
    println!("{:?}", names);
}
```

**Trình biên dịch nói gì**

``` text
error[E0382]: borrow of moved value: `names`
 --> src/main.rs:5:22
  |
2 |     let names = vec![String::from("Ada"), String::from("Grace")];
  |         ----- move occurs because `names` has type `Vec<String>`, which does not implement the `Copy` trait
3 |     let upper: Vec<String> = names.into_iter().map(|n| n.to_uppercase()).collect();
  |                                    ----------- `names` moved due to this method call
4 |     println!("{:?}", upper);
5 |     println!("{:?}", names);
  |                      ^^^^^ value borrowed here after move
```

Trình biên dịch còn chỉ đích danh thủ phạm qua ghi chú *moved due to this method call*. Cách sửa là
dùng `.iter()` và `.map(|n| n.to_uppercase())`, chỉ mượn từng cái tên.

## Sắp xếp bằng một closure

Sắp xếp là một nơi rất hợp để dùng closure:

**src/main.rs**

``` rust
fn main() {
    let mut words = vec!["pear", "fig", "banana", "kiwi"];

    words.sort();
    println!("{:?}", words);

    words.sort_by_key(|w| w.len());
    println!("{:?}", words);

    words.sort_by(|a, b| b.cmp(a));
    println!("{:?}", words);
}
```

**Kết quả**

``` text
["banana", "fig", "kiwi", "pear"]
["fig", "kiwi", "pear", "banana"]
["pear", "kiwi", "fig", "banana"]
```

`sort_by_key` sắp xếp theo một giá trị mà closure tính ra. Các khóa bằng nhau giữ nguyên thứ tự
trước đó (nên `kiwi` vẫn đứng trước `pear`). `sort_by` đưa cho bạn hai phần tử để so sánh, và
`b.cmp(a)` đảo ngược thứ tự.

> **Bạn đến từ ngôn ngữ khác?.**
>
> - **Python:** `filter(...).map(...)` giống một chuỗi generator hoặc một list comprehension:
>   `[n * 10 for n in numbers if n % 2 == 0]`.
> - **JavaScript:** `.iter().filter().map().collect()` tương ứng với `array.filter().map()`. Khác
>   biệt: trong Rust nó lười và không tạo mảng tạm.
> - **Java:** đó là Stream API. **C#:** đó là LINQ. **C++:** đó là ranges.

## Sắp xếp các dòng theo thứ tự

> **Sắp xếp các dòng theo thứ tự.**
>
> Chương trình này bình phương từng số và in ra tổng. Hãy sắp xếp các dòng theo thứ tự.
>
> ``` text
>     println!("{total}");
>         .map(|n| n * n)
> fn main() {
>     let total: i32 = numbers
>     let numbers = vec![1, 2, 3];
>         .iter()
> }
>         .sum();
> ```

## Thử xem

> **Thử xem.**
>
> 1.  Sửa bộ lọc trong chuỗi xử lý đầu tiên để giữ lại các số lớn hơn 3.
> 2.  Biến một danh sách từ thành danh sách độ dài của chúng, bằng `.map(|w| w.len())`.
> 3.  Dùng `.iter().max()` và `.iter().min()` trên một danh sách. Chúng trả về kiểu gì? Vì sao?
> 4.  Viết lại một vòng lặp `for` ở chương trước thành một chuỗi xử lý iterator.

## Tự làm

> **Tự làm.**
>
> Cho `let text = "the quick brown fox jumps over the lazy dog";`, hãy viết một chương trình in ra:
>
> 1.  có bao nhiêu từ dài hơn 3 chữ cái,
> 2.  từ dài nhất, dùng `.split_whitespace().max_by_key(|w| w.len())`,
> 3.  một `Vec<String>` gồm các từ viết hoa.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  `|a, b| a + b` nghĩa là gì?
> 2.  Vì sao một closure dùng được biến định nghĩa bên ngoài nó, còn một hàm thì không?
> 3.  *Lười* nghĩa là gì với iterator? Khi nào công việc thực sự diễn ra?
> 4.  `.iter()` và `.into_iter()` khác nhau thế nào với một `Vec<String>`?
> 5.  `.collect()` cần biết điều gì, và bạn nói cho nó biết bằng cách nào?
> 6.  *Từ [Chương 9](09-errors.md):* `?` làm gì với một `Err`?
> 7.  *Từ [Chương 8](08-collections.md):* `get` trả về gì?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-11-closures-and-iterators)

> **Tóm tắt.**
>
> - Closure là một hàm nhỏ không tên: `|x| x * 2`. Nó dùng được các biến xung quanh.
> - Một chuỗi xử lý iterator bắt đầu bằng `.iter()`, biến đổi phần tử bằng `map` và `filter`, rồi
>   kết thúc bằng `collect`, `sum` hoặc tương tự.
> - Iterator là lười: một lượt duyệt, không có danh sách tạm, và trong bản dựng phát hành thường
>   nhanh ngang một vòng lặp viết tay.
> - `.iter()` mượn, `.iter_mut()` mượn khả biến, `.into_iter()` lấy các phần tử và dùng hết danh
>   sách.
