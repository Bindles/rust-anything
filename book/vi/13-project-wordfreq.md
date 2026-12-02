<!-- i18n: source=ab0214e4 status=draft -->

# Dự án: bộ đếm từ

<div class="lede">

Giờ bạn đã biết đủ Rust để xây một công cụ thực sự. Trong chương này, chúng ta viết `wordfreq`: một
chương trình dòng lệnh đọc một tệp văn bản và in ra những từ xuất hiện nhiều nhất. Chúng ta xây nó
từng bước nhỏ, kiểm thử nó, và dùng gần như mọi ý tưởng trong cuốn sách.

</div>

> **Bạn sẽ học được gì.**
>
> - Cách lên kế hoạch cho một chương trình thành những phần nhỏ, kiểm thử được.
> - Cách kết hợp `HashMap`, `Vec`, closure, `Result` và `?` trong một chương trình.
> - Cách đọc đối số dòng lệnh, tệp và đầu vào chuẩn.
> - Cách kiểm thử phần logic tách riêng khỏi đầu vào và đầu ra.

## Chúng ta đang xây gì

**Terminal**

``` bash
wordfreq story.txt 3
```

**Kết quả**

``` text
   8  the
   4  fox
   3  was
```

Đối số đầu tiên là một tệp, còn đối số thứ hai là số từ cần hiển thị. Nếu bạn không đưa tệp nào,
chương trình đọc từ đầu vào chuẩn (standard input), nên nó cũng dùng được trong một đường ống
(pipe). Nếu bạn không đưa số lượng, nó hiển thị năm từ.

Trước khi viết bất kỳ dòng mã nào, hãy chia công việc thành các phần. Đây là thói quen quan trọng
nhất trong lập trình:

1.  **Đếm các từ** trong một văn bản. Việc này không cần tệp nào, nên dễ kiểm thử.
2.  **Chọn ra vài từ đứng đầu** từ các kết quả đếm.
3.  **Lấy văn bản** từ một tệp hoặc từ đầu vào chuẩn.
4.  **In** kết quả, và báo lỗi.

Hai phần đầu là logic thuần túy: văn bản vào, dữ liệu ra. Các phần còn lại chạm tới thế giới bên
ngoài. Chúng ta giữ hai nhóm tách biệt, để phần logic có thể được kiểm thử mà không cần tệp nào.

## Bước 1: đếm các từ

Bắt đầu một dự án:

**Terminal**

``` bash
cargo new wordfreq
cd wordfreq
```

Mở `src/main.rs`. Chúng ta cần một hàm nhận văn bản và trả về một bảng ánh xạ từ mỗi từ sang số lần
nó xuất hiện. Thế nào thì được tính là một từ? Hãy làm đơn giản: tách theo khoảng trắng, bỏ dấu câu
ở hai đầu, và bỏ qua chữ hoa chữ thường. Vậy `The`, `the,` và `THE!` đều là `the`.

> **Đoán trước đã.**
>
> Trước khi đọc mã, hãy nghĩ: tập hợp nào trong [Chương 8](08-collections.md) phù hợp cho việc “đếm
> xem mỗi thứ xuất hiện bao nhiêu lần”? Chúng ta đã dùng phương thức nào của nó cho đúng việc này?

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn main() {
    let counts = count_words("The cat, the HAT. The end!");
    let mut words: Vec<_> = counts.iter().collect();
    words.sort();
    println!("{:?}", words);
}
```

**Kết quả**

``` text
[("cat", 1), ("end", 1), ("hat", 1), ("the", 3)]
```

Hãy đọc phần thân vòng lặp như một câu chuyện:

- `raw` là một mẩu văn bản như `"HAT."`. Nó là một `&str` mượn từ `text`, nên chưa có gì bị sao
  chép.
- `trim_matches(...)` bỏ các ký tự ở cả hai đầu. Closure `|c: char| !c.is_alphanumeric()` đúng với
  mọi ký tự không phải chữ cái hay chữ số, chẳng hạn dấu câu ([Chương
  11](11-closures-and-iterators.md)).
- `.to_lowercase()` tạo ra một `String` mới mà chúng ta sở hữu. Chúng ta cần sở hữu nó, vì bảng sẽ
  lưu nó.
- `if word.is_empty() { continue; }` bỏ qua một “từ” chỉ gồm dấu câu, chẳng hạn `...`.
- `*counts.entry(word).or_insert(0) += 1;` là dòng đếm từ [Chương 8](08-collections.md). Ở đây
  `word` được **di chuyển** vào bảng. Sau dòng này, nó không còn là của chúng ta nữa ([Chương
  4](04-ownership.md)).

Hãy để ý hàm nhận `&str`, không phải `String`. Nó chỉ đọc văn bản, nên nó mượn ([Chương
5](05-borrowing.md)). Bên gọi có thể truyền một literal, một `String` được mượn bằng `&`, hoặc một
phần của nó.

## Bước 2: chọn ra vài từ đứng đầu

Một `HashMap` không có thứ tự, nên chúng ta biến nó thành một `Vec` các cặp rồi sắp xếp `Vec` đó.
Chúng ta muốn số lần đếm lớn nhất đứng trước, và với các từ có cùng số lần, xếp theo thứ tự A đến Z,
để đầu ra luôn giống nhau.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() {
    let counts = count_words("b a b c a b");
    for (word, count) in top_n(counts, 2) {
        println!("{count:>4}  {word}");
    }
}
```

**Kết quả**

``` text
   3  b
   2  a
```

Hàm mới là `top_n`. Hãy xem từng phần của nó.

- `counts: HashMap<...>` nhận bảng **theo giá trị**. Hàm này là nơi dùng bảng cuối cùng, nên nó nhận
  quyền sở hữu, và `into_iter()` di chuyển các cặp ra ngoài mà không sao chép chúng.
- `.sort_by(|a, b| ...)` sắp xếp bằng một closure. `b.1.cmp(&a.1)` so sánh các số lần đếm với `b`
  đứng trước, điều này đảo ngược thứ tự, nên số lần lớn nhất đứng đầu. `.then(...)` chỉ được dùng
  khi hai số lần bằng nhau, và lúc đó nó so sánh các từ, `a` trước `b`.
- `truncate(n)` cắt danh sách xuống còn nhiều nhất `n` phần tử. Nếu có ít hơn, nó không làm gì cả.

Các cặp là tuple `(String, usize)`. `.0` là từ và `.1` là số lần đếm ([Chương
2](02-values-and-variables.md)).

## Bước 3: kiểm thử phần logic

Cả hai hàm đều thuần túy, nên việc kiểm thử rất dễ. Chúng ta thêm một mô-đun kiểm thử ở cuối tệp
([Chương 12](12-modules-crates-tests.md)). Mỗi bài kiểm thử gọi một hàm với một đầu vào nhỏ và kiểm
tra câu trả lời.

**src/main.rs**

``` rust
use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

**Terminal**

``` bash
cargo test
```

**Kết quả**

``` text
running 3 tests
test tests::counts_words_ignoring_case_and_punctuation ... ok
test tests::empty_text_has_no_words ... ok
test tests::top_n_sorts_by_count_then_name ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Tất cả đều xanh. Bài ở giữa là bài thú vị nhất: nó kiểm tra một trường hợp rất dễ bị quên, một đầu
vào chỉ gồm dấu câu. Khi sau này bạn tìm ra một lỗi, hãy thêm một bài kiểm thử như thế này trước.

## Bước 4: tệp, đối số và lỗi

Giờ đến thế giới bên ngoài. Chúng ta cần đọc các đối số dòng lệnh, lấy văn bản từ một tệp hoặc từ
đầu vào chuẩn, và báo vấn đề một cách lịch sự. Mỗi việc này đều có thể thất bại, nên chúng ta trả về
một `Result` từ `main` và dùng `?` ([Chương 9](09-errors.md)).

Hãy thay `main` bằng hàm này:

**src/main.rs**

``` rust
fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}
```

Hãy đọc chậm. Nó dùng nhiều thứ bạn đã biết.

- `env::args()` cho một iterator duyệt qua các từ trên dòng lệnh. Từ đầu tiên là tên của chính
  chương trình, nên `.skip(1)` bỏ nó đi. `args.next()` lấy từ kế tiếp dưới dạng một
  `Option<String>`: `Some` nếu người dùng đã gõ, `None` nếu không.
- `match args.next() { Some(text) => text.parse()?, None => 5 }` đọc số lượng tùy chọn. Nếu người
  dùng gõ thứ gì đó không phải là số, `?` trả lỗi ra khỏi `main`. Nếu họ không gõ gì, giá trị mặc
  định là 5.
- `match path { ... }` chọn nơi lấy văn bản. `fs::read_to_string(path)?` đọc cả một tệp vào một
  `String`, và `?` xử lý trường hợp tệp không tồn tại. Khi không có tệp,
  `io::read_to_string(io::stdin())?` đọc mọi thứ được đưa vào qua đường ống.
- Vòng lặp `for` in từng cặp. `{count:>4}` căn phải số lần đếm trong bốn cột.
- `Ok(())` nói rằng: mọi thứ đã chạy xong, và không có gì để trả về.

Thêm các dòng `use` ở đầu tệp, và đây là toàn bộ chương trình:

**src/main.rs**

``` rust
use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::io;

/// Counts how many times each word appears. Words are lower-cased and
/// stripped of punctuation at both ends.
fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw in text.split_whitespace() {
        let word = raw
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if word.is_empty() {
            continue;
        }
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
}

/// The `n` most common words, most common first. Ties are sorted A to Z.
fn top_n(counts: HashMap<String, usize>, n: usize) -> Vec<(String, usize)> {
    let mut list: Vec<(String, usize)> = counts.into_iter().collect();
    list.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    list.truncate(n);
    list
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args().skip(1);
    let path = args.next();
    let n: usize = match args.next() {
        Some(text) => text.parse()?,
        None => 5,
    };

    let text = match path {
        Some(path) => fs::read_to_string(path)?,
        None => io::read_to_string(io::stdin())?,
    };

    for (word, count) in top_n(count_words(&text), n) {
        println!("{count:>4}  {word}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_ignoring_case_and_punctuation() {
        let counts = count_words("The cat, the HAT. The end!");
        assert_eq!(counts["the"], 3);
        assert_eq!(counts["cat"], 1);
        assert_eq!(counts.len(), 4);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(count_words("  ...  ").is_empty());
    }

    #[test]
    fn top_n_sorts_by_count_then_name() {
        let counts = count_words("b a b c a b");
        let top = top_n(counts, 2);
        assert_eq!(top, vec![("b".to_string(), 3), ("a".to_string(), 2)]);
    }
}
```

Các chú thích `///` là *chú thích tài liệu* (doc comment): chúng mô tả thành phần ngay bên dưới, và
các công cụ có thể biến chúng thành tài liệu.

## Bước 5: chạy thử

Hãy tạo một tệp văn bản nhỏ tên là `story.txt` trong thư mục dự án:

``` text
The fox jumped over the fence. The dog, the cat and the fox were friends.
Was the fox quick? The fox was very quick, and the dog was not.
```

Giờ hãy chạy nó với một số lượng, không có số lượng, và qua một đường ống:

**Terminal**

``` bash
cargo run -- story.txt 3
```

**Kết quả**

``` text
   8  the
   4  fox
   3  was
```

(Dấu `--` báo cho `cargo` biết phần theo sau thuộc về chương trình *của bạn* chứ không phải của
`cargo`.)

**Terminal**

``` bash
cargo run -- story.txt
```

**Kết quả**

``` text
   8  the
   4  fox
   3  was
   2  and
   2  dog
```

**Terminal**

``` bash
echo "to be or not to be" | cargo run --
```

**Kết quả**

``` text
   2  be
   2  to
   1  not
   1  or
```

Các từ cùng số lần được xếp từ A đến Z, nên `be` đứng trước `to`, và `not` đứng trước `or`. Đó chính
là hành vi chúng ta đã kiểm thử.

Giờ hãy xem một lỗi trông thế nào, với một số lượng sai và với một tệp không tồn tại:

**Terminal**

``` bash
cargo run -- story.txt abc
cargo run -- missing.txt
```

**Kết quả**

``` text
Error: ParseIntError { kind: InvalidDigit }
Error: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

Cả hai đều thất bại gọn gàng, với một thông báo và một mã thoát khác không, và không có gì bị panic.
Các thông báo này chưa thân thiện lắm, và đó là một cải tiến đầu tiên rất hay để bạn tự làm (xem
phần *Tự làm* bên dưới).

## Những nét hoàn thiện

Hai công cụ giúp mã của bạn trông giống mã của mọi người. Hãy chạy chúng trước khi chia sẻ một dự
án:

**Terminal**

``` bash
cargo fmt
cargo clippy
```

`cargo fmt` định dạng mã của bạn theo cách chuẩn. `cargo clippy` là một linter: nó đọc mã của bạn và
gợi ý các cải tiến, thường kèm lời giải thích. Chương trình trong chương này vượt qua cả hai mà
không có một thông báo nào.

Khi bạn muốn có một chương trình nhanh hơn để chia sẻ với người khác, hãy dựng nó ở chế độ phát hành
(release):

**Terminal**

``` bash
cargo build --release
```

Kết quả nằm ở `target/release/wordfreq`. Bạn có thể sao chép đúng một tệp đó sang một máy tính khác
cùng loại (cùng hệ điều hành và cùng CPU), mà không cần cài Rust.

## Nhìn lại những gì bạn đã dùng

Chương trình nhỏ này đã dùng một phần lớn của cuốn sách:

| Ý tưởng                         | Nó xuất hiện ở đâu                                   | Chương |
|---------------------------------|------------------------------------------------------|--------|
| Hàm, `if`, `for`, `continue`    | `count_words`                                        | 3      |
| Mượn bằng `&str`                | tham số `text`                                       | 5      |
| Quyền sở hữu và phép di chuyển  | `word` được di chuyển vào bảng, `counts` vào `top_n` | 4      |
| Tuple                           | `(String, usize)`                                    | 2      |
| `HashMap`, `Vec`, `String`      | dữ liệu                                              | 8      |
| `Option` và `match`             | các đối số                                           | 7      |
| `Result`, `?`, `Box<dyn Error>` | `main`                                               | 9      |
| Closure, sắp xếp                | `trim_matches`, `sort_by`                            | 11     |
| `mod tests`, `assert_eq!`       | các bài kiểm thử                                     | 12     |

## Tự làm

> **Tự làm.**
>
> Hãy chọn một hoặc nhiều việc, làm từng việc một, và chạy các bài kiểm thử sau mỗi việc.
>
> 1.  **Một thông báo lỗi thân thiện hơn.** Nếu không mở được tệp, hãy in
>     `could not read 'missing.txt'` thay cho lỗi thô. (Gợi ý: dùng `match` trên
>     `fs::read_to_string(&path)`, và `std::process::exit(1)` sau khi in ra lỗi chuẩn bằng
>     `eprintln!`.)
> 2.  **Độ dài tối thiểu.** Thêm một đối số thứ ba, độ dài tối thiểu của từ, và bỏ qua các từ ngắn
>     hơn. Hãy viết bài kiểm thử trước.
> 3.  **Hiển thị phần trăm.** Với mỗi từ, in thêm xem nó chiếm bao nhiêu phần trăm tổng số từ. Bạn
>     cần tính tổng.
> 4.  **Những từ dài nhất.** Thêm một hàm `longest_words(counts, n)` và một bài kiểm thử cho nó.
> 5.  **Một struct.** Thay các tuple bằng `struct WordCount { word: String, count: usize }`, với
>     `#[derive(Debug, PartialEq)]`. Cập nhật các bài kiểm thử.

## Tự kiểm tra

> **Tự kiểm tra.**
>
> 1.  Vì sao `count_words` là một hàm tốt để kiểm thử, so với `main`?
> 2.  Vì sao `count_words` nhận `&str` mà không phải `String`?
> 3.  `.then(...)` làm gì trong closure của `sort_by`?
> 4.  `Ok(())` ở cuối `main` có nghĩa là gì?
> 5.  Điều gì sẽ xảy ra nếu người dùng đưa một tệp không tồn tại? Dòng nào quyết định điều đó?
> 6.  *Từ [Chương 5](05-borrowing.md):* Một hàm mượn một giá trị nghĩa là gì?
> 7.  *Từ [Chương 4](04-ownership.md):* Sau `*counts.entry(word).or_insert(0) += 1;`, bạn còn dùng
>     được `word` không? Vì sao có hoặc vì sao không?
>
> [Đáp án nằm ở cuối sách.](answers.md#answers-13-project-wordfreq)

> **Tóm tắt.**
>
> - Hãy chia một chương trình thành logic thuần túy (dễ kiểm thử) và đầu vào/đầu ra (giữ thật mỏng).
> - Lên kế hoạch theo từng bước nhỏ, và chạy mã sau mỗi bước.
> - `main` có thể trả về `Result<(), Box<dyn Error>>` để `?` dùng được với tệp và số.
> - Các bài kiểm thử bảo vệ phần logic. `cargo fmt` và `cargo clippy` giữ cho mã gọn gàng.
> - Giờ bạn đã biết phần cốt lõi của Rust. Các phụ lục cho bạn một sổ tay về lỗi, một bảng tóm tắt,
>   một bảng thuật ngữ và những bước tiếp theo.
