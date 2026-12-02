<!-- i18n: source=698390e4 status=draft -->

# Đọc phần này trước

<div class="lede">

Rust là một ngôn ngữ bắt được cả những nhóm lỗi lập trình ngay từ trước khi chương trình của bạn
chạy. Cuốn sách này dạy phần Rust bạn cần để viết những chương trình thật, bằng ngôn ngữ giản dị,
từng ý một.

</div>

## Cuốn sách này dành cho ai

Cuốn sách này dành cho hai kiểu độc giả.

- **Bạn mới học lập trình.** Ở đây không giả định rằng bạn đã từng viết mã. Mỗi từ mới đều được giải
  thích ngay lần đầu xuất hiện, và cuối sách có một bảng thuật ngữ.
- **Bạn đã biết lập trình bằng một ngôn ngữ khác.** Bạn sẽ đi nhanh hơn. Hãy tìm những hộp có tên
  *Bạn đến từ ngôn ngữ khác?*. Chúng so sánh Rust với Python, JavaScript, Java và C hoặc C++.

Chúng ta dừng lại trước phần nâng cao. Bạn sẽ không gặp mã `unsafe`, lập trình bất đồng bộ (async),
những macro do chính bạn viết, luồng (thread), hay đầy đủ các quy tắc về thời gian sống (lifetime).
Những thứ đó có thật và rất hữu ích, nhưng sẽ dễ hơn nhiều khi phần cơ bản đã thấm. [Phụ lục
D](a4-next-steps.md) liệt kê chúng như những bước tiếp theo của bạn.

Khi học xong, bạn sẽ đọc được phần lớn mã Rust ở mức người mới bắt đầu, viết được những chương trình
dòng lệnh nhỏ, và hiểu các thông báo lỗi mà trình biên dịch đưa ra. Kỹ năng cuối cùng này quan trọng
nhất. Trong Rust, trình biên dịch là một người thầy nghiêm khắc, và bạn sẽ dành nhiều thời gian trò
chuyện với nó.

## Vì sao phải học Rust?

Phần lớn chương trình được viết bằng những ngôn ngữ kiểm tra rất ít trước khi chạy. Bạn phát hiện
lỗi muộn hơn, khi một người dùng tìm ra chúng. Rust kiểm tra nhiều hơn ngay từ đầu. Nó từ chối dựng
một chương trình có thể đọc bộ nhớ đã được giải phóng, hay thay đổi một giá trị trong lúc người khác
đang đọc nó. Vì vậy những tuần đầu sẽ khó hơn, còn những năm sau đó sẽ yên ả hơn.

Một ví dụ gần đây đến từ Anthropic. Nhóm kỹ sư của họ đã chuyển Messages API, dịch vụ đứng sau
Claude, từ Python sang Rust. Nhóm báo cáo rằng bản Rust giảm khoảng 70% CPU và hơn 80% bộ nhớ cho
mỗi yêu cầu, còn thời gian trung vị đến token đầu tiên giảm khoảng 20% (Hình 1). Bài viết đáng đọc
trọn vẹn: [Migrating the Claude API to
Rust](https://www.anthropic.com/research/migrating-api-to-rust).

<figure>
<img src="figures/anthropic-results.svg"
alt="Hình 1. Kết quả được báo cáo của việc Anthropic chuyển từ Python sang Rust. Các hàng được đo trong những khoảng thời gian khác nhau và ở những nơi khác nhau, vì vậy hãy đọc chúng như ba kết quả riêng biệt, không phải một điểm số chung." />
<figcaption aria-hidden="true"><strong>Hình 1.</strong> Kết quả được báo cáo của việc Anthropic
chuyển từ Python sang Rust. Các hàng được đo trong những khoảng thời gian khác nhau và ở những nơi
khác nhau, vì vậy hãy đọc chúng như ba kết quả riêng biệt, không phải một điểm số
chung.</figcaption>
</figure>

Hãy thận trọng với câu chuyện này. Nó mô tả một dịch vụ rất lớn, được viết và kiểm tra bởi một nhóm
lớn, và chính nhóm đó nói rằng phần khó không phải là viết Rust. Phần khó là chứng minh rằng mã mới
hoạt động y hệt mã cũ. Với phần lớn bạn đọc của cuốn sách này, tốc độ không phải lý do chính để học
Rust. Những lý do chính đơn giản hơn:

- **Ít bất ngờ hơn.** Cả những nhóm lỗi lập trình không thể xảy ra trong Rust an toàn.
- **Thông báo lỗi tốt.** Trình biên dịch cho bạn biết điều gì sai và thường là cách sửa.
- **Một công cụ cho mọi việc.** `cargo` dựng, chạy, kiểm thử và quản lý thư viện.
- **Chạy ở khắp nơi.** Công cụ dòng lệnh, máy chủ web, trò chơi, điện thoại và cả trình duyệt.

Cũng công bằng khi nói rằng Rust khó học hơn Python hay JavaScript. Các nghiên cứu về người học
Rust, trong đó có một nghiên cứu trên hơn 60 000 độc giả của cuốn sách Rust chính thức, cho thấy
quyền sở hữu (ownership) và việc mượn (borrowing), chủ đề của Phần II, là chỗ nhiều người dừng lại
hoặc gặp khó khăn. Vì thế cuốn sách này dành sự chăm chút nhiều nhất cho phần đó.

## Cuốn sách này dạy như thế nào

Chúng ta không đoán mò về phương pháp giảng dạy. Chúng ta đọc những gì nghiên cứu cho là hiệu quả
với người mới bắt đầu và áp dụng chúng. Đây là bản tóm tắt ngắn. Danh sách đầy đủ, kèm nguồn và mức
độ chắc chắn của từng điểm, nằm ở [Phụ lục E](a5-about.md).

1.  **Đoán trước khi nhìn.** Bạn dự đoán chương trình làm gì, rồi mới chạy nó. Ngay cả một lần đoán
    sai cũng giúp đáp án đúng ở lại trong trí nhớ. Các nhà giáo dục gọi cách này là *Dự đoán, Chạy,
    Tìm hiểu, Sửa đổi, Tự làm* (*Predict, Run, Investigate, Modify, Make*, viết tắt PRIMM).
2.  **Học từ ví dụ mẫu, rồi giảm dần.** Người mới học được nhiều hơn từ một ví dụ hoàn chỉnh có chú
    thích từng bước so với một trang giấy trắng. Khi bạn tiến bộ, các ví dụ ngắn dần và các bài tập
    dài ra.
3.  **Tự kiểm tra, và quay lại những ý cũ.** Nhớ lại một điều từ trí nhớ dạy bạn nhiều hơn là đọc
    lại nó. Mỗi bộ câu hỏi đều trộn ý mới với ý cũ.
4.  **Vẽ ra chiếc máy.** Nhiều lỗi đến từ một hình dung sai về những gì máy tính đang làm. Chúng ta
    vẽ bộ nhớ ngay từ sớm và tiếp tục dùng đi dùng lại những hình đó.
5.  **Xem lỗi là thông tin.** Bạn sẽ thấy những lỗi thật của trình biên dịch, sao chép nguyên từ
    trình biên dịch, với từng phần được giải thích.

Mỗi ý đều đi qua cùng sáu bước (Hình 2).

<figure>
<img src="figures/learning-loop.svg"
alt="Hình 2. Vòng lặp được dùng trong mọi phần. Bước 1 và bước 5 yêu cầu bạn nhớ lại hoặc đoán trước khi thấy đáp án. Điều đó là có chủ ý." />
<figcaption aria-hidden="true"><strong>Hình 2.</strong> Vòng lặp được dùng trong mọi phần. Bước 1 và
bước 5 yêu cầu bạn nhớ lại hoặc đoán trước khi thấy đáp án. Điều đó là có chủ ý.</figcaption>
</figure>

## Cách đọc một chương

Mỗi chương bắt đầu bằng một danh sách ngắn những gì bạn sẽ học. Sau đó, các hộp cho bạn biết cần làm
gì.

| Hộp                           | Hộp yêu cầu gì ở bạn                                                     |
|-------------------------------|--------------------------------------------------------------------------|
| **Đoán trước đã**             | Dừng lại. Nói ra hoặc viết ra điều bạn nghĩ sẽ xảy ra. Rồi hãy đọc tiếp. |
| **Thử xem**                   | Sửa ví dụ rồi chạy lại. Được phép làm hỏng nó.                           |
| **Tự làm**                    | Viết một chương trình nhỏ từ một tệp trống. Có kèm gợi ý.                |
| **Tự kiểm tra**               | Trả lời từ trí nhớ. Đáp án nằm ở cuối sách.                              |
| **Chú ý**                     | Một lỗi mà nhiều người học hay mắc.                                      |
| **Bạn đến từ ngôn ngữ khác?** | Một so sánh dành cho bạn đọc đã biết lập trình.                          |
| **Tóm tắt**                   | Một danh sách ngắn để ghi nhớ, và thường có một hình minh họa.           |

Một số chương còn có *Sắp xếp các dòng theo thứ tự*: một chương trình ngắn với các dòng bị xáo trộn.
Bạn tự tìm ra thứ tự đúng. Không có mẹo lắt léo và không có dòng thừa.

Đừng bỏ qua các hộp. Chỉ đọc thì thấy dễ mà học được ít. Các hộp thì thấy khó hơn, và đó là nơi bạn
thật sự học.

## Chạy các ví dụ

Mọi ví dụ mã trong cuốn sách này đều đã được biên dịch và chạy bằng một trình biên dịch Rust thật
(phiên bản 1.97, edition 2024) trước khi được in ra. Nếu một ví dụ có kèm kết quả, đó là kết quả
chương trình đã tạo ra. Nếu nó hiện một lỗi, đó là lỗi mà trình biên dịch đã in.

Bạn có thể sao chép bất kỳ ví dụ nào bằng chuột, nhưng không bắt buộc. Trong bản web, mọi khối mã
đều có một nút Sao chép. Thư mục `code/` đi kèm cuốn sách này chứa mọi chương trình dưới dạng tệp,
nên bạn có thể mở chúng trong trình soạn thảo của mình.

Các lệnh terminal được hiển thị riêng, không có dấu `$` phía trước, để bạn dán thẳng vào terminal.
Kết quả của chúng nằm trong một hộp riêng ngay bên dưới.

**Terminal**

``` bash
rustc --version
```

**Kết quả**

``` text
rustc 1.97.0 (2d8144b78 2026-07-07)
```

Số phiên bản của bạn sẽ khác, và điều đó không sao. Bất kỳ bản phát hành nào từ 1.85 trở đi đều dùng
được với cuốn sách này.

## Lộ trình

Có mười ba chương chia thành bốn phần (Hình 3). Bạn đã có thể viết những chương trình hữu ích sau
[Chương 7](07-enums-and-match.md). [Các chương 8](08-collections.md) đến
[13](13-project-wordfreq.md) biến những ý đó thành công cụ thật, và [Chương
13](13-project-wordfreq.md) xây một công cụ từ đầu đến cuối.

<figure>
<img src="figures/book-map.svg"
alt="Hình 3. Lộ trình đi qua cuốn sách này. Chương 4 và 5 là những chương nên học thật chậm." />
<figcaption aria-hidden="true"><strong>Hình 3.</strong> Lộ trình đi qua cuốn sách này. Chương 4 và 5
là những chương nên học thật chậm.</figcaption>
</figure>

> **Mẹo.**
>
> Hãy lên kế hoạch học một buổi ngắn mỗi ngày thay vì một buổi dài mỗi tuần. Việc nhớ lại hiệu quả
> nhất khi bạn để một khoảng thời gian giữa các lần thử. Hai mươi đến bốn mươi phút mỗi ngày là đủ.

Khi bạn sẵn sàng, hãy lật trang và cài đặt Rust.
