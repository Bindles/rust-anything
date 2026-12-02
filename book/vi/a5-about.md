<!-- i18n: source=3a447e01 status=draft -->

# Về cuốn sách này

<div class="lede">

“Rust cho mọi người” được làm ra như thế nào, dựa trên những gì, mức độ chắc chắn đến đâu, và những
gì không kiểm tra được. Quan điểm ở đây là: một cuốn sách dạy học cũng nên cho thấy cách nó làm
việc.

</div>

## Cuốn sách dựa trên những gì

- **Tài liệu chính thức của Rust.** *The Rust Programming Language* (bản đi kèm Rust 1.97) được dùng
  để lên kế hoạch về thứ tự và phạm vi nội dung. Mục lục và các đề mục của mọi chương từ 1 đến 10 đã
  được xem qua, còn các chương về quyền sở hữu và việc mượn được đọc kỹ, vì đó là chỗ người mới học
  vấp nhiều nhất. Không phải trang nào cũng được đọc. Các ví dụ trong cuốn sách này là tự viết, và
  mỗi ví dụ đều đã được chạy.
- **Bài viết [Migrating the Claude API to
  Rust](https://www.anthropic.com/research/migrating-api-to-rust) của Anthropic** (tháng 11 năm
  2026). Bài viết được dùng theo hai cách. Các kết quả trong *Đọc phần này trước* lấy từ đó, và các
  con số (giảm khoảng 70% CPU cho mỗi yêu cầu, giảm hơn 80% bộ nhớ cho mỗi yêu cầu, thời gian đến
  token đầu tiên ở mức trung vị thấp hơn khoảng 20%) đã được đối chiếu với trang gốc hai lần. Cuốn
  sách cũng học từ cách bài viết ấy được viết: các đề mục đơn giản, mỗi ý một hình, các hình được
  đánh số và được nhắc đến trong văn bản, chú thích nêu thẳng điều rút ra được, những ghi chú trung
  thực về việc một hình không cho thấy điều gì, và một giọng điệu điềm tĩnh với những con số thật.
- **Nghiên cứu về cách người mới học.** Được mô tả bên dưới.

“Rust cho mọi người” là một cuốn sách của [Rust Anything](https://rustanything.ai), bộ công cụ
chuyển một ứng dụng sang Rust từng phần một và kiểm tra rằng nó vẫn hoạt động như cũ. Nó không liên
kết với Anthropic, Rust Foundation, dự án Rust hay Brown University.

## Phương pháp dạy, và bằng chứng

Một phương pháp được chọn trước khi viết, dựa trên các nghiên cứu dưới đây. Chỗ nào bằng chứng còn
mỏng, điều đó được nói rõ.

| Nguyên tắc                                                                        | Cuốn sách làm gì                                                                                                                | Nguồn chính                                                                                                                | Mức độ vững chắc                                                                                                                                                                                                                                                                                             |
|-----------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Tự kiểm tra và học giãn cách tốt hơn đọc lại.                                     | Phần *Tự kiểm tra* ở mỗi chương, có xen các câu hỏi từ những chương trước. Đáp án nằm ở cuối sách, không nằm ngay dưới câu hỏi. | Dunlosky, Rawson, Marsh, Nathan và Willingham (2013), *Psychological Science in the Public Interest*                       | Tự kiểm tra và học giãn cách được xếp loại “hữu ích cao” trong bài tổng quan đó. Nó chủ yếu nghiên cứu các dữ kiện, không phải lập trình. Xen câu hỏi cũ vào là học xen kẽ (interleaving), có sự ủng hộ yếu hơn.                                                                                             |
| Đọc và dự đoán mã trước khi viết.                                                 | Các hộp *Đoán trước đã*, rồi *Thử xem*, rồi *Tự làm*.                                                                           | Sentance, Waite và Kallia (2019), cách tiếp cận PRIMM, *Computer Science Education*                                        | Một khung làm việc có động cơ tốt. Các đánh giá trong lớp học là tích cực, nhưng theo những gì đã thấy thì chúng không phải thử nghiệm đối chứng.                                                                                                                                                            |
| Người mới học từ các ví dụ có lời giải, và lợi ích này giảm dần khi kỹ năng tăng. | Ví dụ đầy đủ ở đầu sách, bài tập mở dài hơn ở phần sau.                                                                         | Lý thuyết tải nhận thức của Sweller (chưa kiểm tra lại nên trích bài nào); Kalyuga (2007), *Educational Psychology Review* | Đã được xác lập vững chắc cho người mới, và lợi ích đảo ngược khi kỹ năng tăng lên. Chỉ có phần tóm tắt được đọc.                                                                                                                                                                                            |
| Gắn nhãn cho các bước của một ví dụ giúp người ta giải các bài toán mới.          | Các phần hướng dẫn từng bước gọi tên từng phần của mã theo thứ tự.                                                              | Margulieux, Catrambone và Guzdial (2016), *Computer Science Education*                                                     | Đầy triển vọng cho người mới học lập trình.                                                                                                                                                                                                                                                                  |
| Hãy dạy mô hình trong đầu, không chỉ cú pháp.                                     | Các hình ngăn xếp và heap, và cùng những hình về quyền sở hữu được dùng lại ở mọi chương.                                       | Sorva (2013), *ACM Transactions on Computing Education*, về “notional machines”                                            | Một bài tổng quan được trích dẫn nhiều, lập luận cho quan điểm này. Nó không phải một thí nghiệm. Chỉ có phần tóm tắt được đọc.                                                                                                                                                                              |
| Quyền sở hữu cần một mô hình, và góc nhìn theo quyền hạn có ích.                  | [Chương 5](05-borrowing.md) giải thích việc mượn như những quyền hạn mà một lần mượn lấy đi rồi trả lại.                        | Crichton, Gray và Krishnamurthi (2023), OOPSLA                                                                             | Một nghiên cứu do chính các tác giả của mô hình thực hiện, báo cáo điểm bài kiểm tra về quyền sở hữu tốt hơn (mức ảnh hưởng vừa) ở những người đọc chương đã viết lại. Theo những gì hiểu được từ các bản tóm tắt, nó so sánh người đọc hai phiên bản của cuốn sách và không phải một thử nghiệm ngẫu nhiên. |
| Nhiều người đọc cuốn sách Rust chính thức dừng lại ở quyền sở hữu.                | [Các chương 4](04-ownership.md) và [5](05-borrowing.md) được chăm chút nhất, có nhiều hình nhất và nhiều bài luyện tập nhất.    | Crichton và Krishnamurthi (2024), OOPSLA, một nghiên cứu trên hơn 60 000 người đọc                                         | Một nghiên cứu lớn. Zhu và cộng sự (2022), ICSE, nghiên cứu những gì lập trình viên Rust thấy khó, nhưng các phát hiện của nó không đọc được, nên cuốn sách không dựa vào nó ở đây.                                                                                                                          |
| Sắp xếp lại mã là cách luyện tập hiệu quả.                                        | *Sắp xếp các dòng theo thứ tự*, không có dòng thừa.                                                                             | Hou, Ericson và Wang (2023), ITiCSE; Harms, Chen và Kelleher (2016), ICER                                                  | Các bài Parsons cho kết quả học như nhau nhưng nhanh hơn, không phải học được nhiều hơn, ở sinh viên đại học. Các dòng “gây nhiễu” thừa làm giảm hiệu quả ở người mới còn nhỏ tuổi, dù các nghiên cứu sau này không đồng ý. Các dòng đó được bỏ đi cho đơn giản.                                             |
| Lỗi của trình biên dịch có thể dạy được, nhưng bằng chứng không thống nhất.       | Mỗi lỗi đều là lỗi thật, rồi được giải thích cùng ý tưởng đằng sau nó, không chỉ thông báo lỗi.                                 | Becker (2016); Pettit và Homer (2017)                                                                                      | Không thống nhất: một nghiên cứu thấy ít lỗi hơn, nghiên cứu kia không thấy lợi ích, cả hai đều với người mới học Java. Không tìm thấy nghiên cứu nào về việc này với Rust.                                                                                                                                  |

### Những gì không kiểm tra được

Môi trường sandbox dùng để viết cuốn sách này đọc được kết quả tìm kiếm và một số trang web, nhưng
không đọc được toàn văn của phần lớn các bài báo, cũng không đọc được bản Brown của cuốn sách Rust.
Vì vậy:

- Với các bài báo ở trên, chỉ **phần tóm tắt và bản tổng hợp** được đọc, chứ không phải toàn bộ từng
  bài. Các con số từ chúng là qua tay thứ hai, và cuốn sách này không trích dẫn con số nào.
- **Bản Brown** của cuốn sách chưa được đọc. Những gì được nói về nó đến từ các bài nghiên cứu mô tả
  nó.
- **Chưa có nghiên cứu nào thử đúng sự kết hợp các phương pháp này.** Mô hình của mỗi chương là
  thiết kế riêng, ghép từ các phần ở trên. Nếu nó hiệu quả với bạn, hoặc không, xin hãy cho tác giả
  biết.
- Nhận định rằng Rust khó học hơn một số ngôn ngữ khác đến từ các khảo sát người học. Đó là một cảm
  nhận, và có thể khác với bạn.

## Mã đã được kiểm tra như thế nào

Mọi chương trình trong cuốn sách này đều được biên dịch bằng một trình biên dịch thật và, nếu nó kết
thúc bình thường, được chạy, rồi kết quả được so với văn bản. Chính chương trình dựng cuốn sách làm
việc này, và nó làm hỏng bản dựng nếu có gì khác nhau. Cụ thể:

- Các chương trình phải biên dịch được và cho ra kết quả đã in: được kiểm tra bằng cách chạy chúng.
- Các chương trình phải thất bại: được kiểm tra là thật sự thất bại, và mọi dòng của lỗi hiển thị
  trong sách đều phải xuất hiện trong thông báo thật của trình biên dịch. Những thông báo dài có
  được rút ngắn nhưng không bao giờ bị sửa một dòng nào.
- Các chương trình phải panic hoặc làm một bài kiểm thử thất bại: được kiểm tra theo cách tương tự.
- Một số ít ví dụ cần thứ gì đó ngoài một tệp: một tệp thứ hai, một crate từ internet, hoặc kết quả
  của `cargo test`. Chúng được dựng thành các dự án Cargo thật và được chạy. Kết quả của chúng trong
  sách là những gì chúng đã in ra.

Các phiên bản đã dùng: `rustc 1.97.0` và `cargo 1.97.0`, edition 2024, trên Linux 64 bit. Hai hình
dùng số đo thực tế và nói rõ điều đó trong chú thích: kích thước của các kiểu (Hình 5) và sự tăng
trưởng của một `Vec` (Hình 13). Các con số về sự tăng trưởng là chi tiết triển khai của thư viện
chuẩn và có thể thay đổi ở các phiên bản khác.

## Cuốn sách được dựng như thế nào

Cuốn sách được viết bằng Markdown, mỗi chương một tệp. Một đoạn script dựng nhỏ biến nó thành bốn
dạng: một tệp PDF, một trang web duy nhất hoạt động ngoại tuyến, một cuốn sách điện tử (EPUB), và
các trang Markdown thuần theo kiểu của tài liệu rust-anything. Các hình được một script vẽ ra thành
tệp SVG, kèm một bản tối cho người đọc dùng chế độ tối. Phông chữ là IBM Plex Sans và IBM Plex Mono
(SIL Open Font License), với một phông có chân cho các đề mục.

## Lỗi và chỉnh sửa

Nếu bạn tìm thấy một lỗi, một câu làm bạn bối rối, hoặc một ví dụ không còn biên dịch được với bản
Rust mới hơn, thì đó là một lỗi của cuốn sách. Script dựng giúp việc sửa trở nên dễ dàng: sửa
Markdown, chạy bản dựng, và mọi ví dụ lại được kiểm tra một lần nữa.

## Tác giả

Được viết bởi [erKam Yaman](https://github.com/erkamyaman), làm tại Türkiye. Tìm tác giả và dự án
tại đây:

| Ở đâu            | Liên kết                                                                   |
|------------------|----------------------------------------------------------------------------|
| GitHub           | [github.com/erkamyaman](https://github.com/erkamyaman)                     |
| X                | [x.com/erkamyaman_ng](https://x.com/erkamyaman_ng)                         |
| X, Rust Anything | [x.com/RustAnything](https://x.com/RustAnything)                           |
| LinkedIn         | [linkedin.com/in/erkamyaman](https://www.linkedin.com/in/erkamyaman)       |
| Bluesky          | [bsky.app/profile/erkamyaman.dev](https://bsky.app/profile/erkamyaman.dev) |
| Discord          | [discord.gg/FXhUEA8eBR](https://discord.gg/FXhUEA8eBR)                     |
| Web              | [rustanything.ai](https://rustanything.ai)                                 |
