# VietWord MVP: kiểm thử chuyển đổi và đối chiếu tính năng

Ngày 16/12/2026, nhánh `feat/mvp-release`. Người dùng quan trọng nhất của MVP là người đang dùng Microsoft Word hoặc Google Docs: họ phải mở được tệp cũ, sửa, lưu, rồi gửi lại cho người dùng Word mà không vỡ. Tài liệu này ghi cách kiểm, kết quả, và những tính năng ở [bảng đối chiếu menu §1](../01-doi-chieu-menu-microsoft-google.md#1-vietword--word--google-docs) đã có hoặc còn thiếu.

Cập nhật 29/12/2026 (v0.2.0): các dòng của thẻ Tệp sau đợt sửa lỗi Tester báo ngày 25/12, xem [vietword-fix-tester-files](../../../../openspec/changes/vietword-fix-tester-files/proposal.md).

## 1. Kiểm thử chuyển đổi từ Word và Google Docs

### Bộ tệp mẫu

Năm tệp trong `crates/vw-docx/tests/fixtures/interop`, tạo bằng Word 16 (qua `tools/interop/make-word-fixtures.ps1`) và theo cấu trúc tệp Google Docs xuất ra (`make-gdocs-style.py`). Đã chạy `tools/interop/check-personal.py` để chắc không có tên tài khoản Office trong tệp.

| Tệp | Nội dung |
|---|---|
| `word/bao-cao-do-an.docx` | Báo cáo đồ án: đề mục, danh sách, bảng có ô gộp, ảnh, chú thích cuối trang, đầu/chân trang, số trang |
| `word/cong-van-thong-bao.docx` | Công văn: logo nổi bao chữ vuông, bảng, hộp chữ, thụt dòng đầu |
| `word/nhan-xet-theo-doi.docx` | Thay đổi được theo dõi và bình luận có trả lời, làm trong Word |
| `word/chu-to-hop-ngang.docx` | Chữ tổ hợp (NFD), ký hiệu, trang ngang |
| `google/google-docs-ke-hoach.docx` | Tệp theo kiểu Google Docs xuất: kiểu đề mục, danh sách, bảng, ảnh, gợi ý sửa |

### Cách kiểm

1. Test tự động (`cargo test -p vw-docx --test it interop`): mở từng tệp, so số đoạn, bảng, ảnh, liên kết, danh sách, thay đổi, bình luận, chú thích với nội dung đã biết, rồi lưu và mở lại xem có giữ nguyên.
2. Kiểm bằng Word thật (`powershell -ExecutionPolicy Bypass -File tools\interop\check-in-word.ps1`): VietWord mở tệp, gõ thêm chữ, in đậm, thêm một đoạn, lưu; Word mở cả bản gốc và bản đã lưu rồi so số đếm của Word.
3. Lượt thứ hai của cùng script: lưu thêm một bản có hình mờ "BẢN NHÁP", màu trang, viền đôi, và ảnh đầu tiên được cắt 10 % rồi đặt bao chữ vuông; hỏi Word thấy gì.

### Kết quả (Word 16.0, 16/12/2026)

| Tệp | Word mở bản VietWord lưu | Chữ sửa và đoạn thêm | Khác bản gốc |
|---|---|---|---|
| google-docs-ke-hoach.docx | mở được | có | không |
| bao-cao-do-an.docx | mở được | có | không |
| chu-to-hop-ngang.docx | mở được | có | không |
| cong-van-thong-bao.docx | mở được | có | Đoạn 16 → 18; hình nổi 2 → 1 |
| nhan-xet-theo-doi.docx | mở được | có | không |

Công văn khác bản gốc vì VietWord chưa giữ hộp chữ (text box) thành đối tượng. Chữ trong hộp được giữ, nhưng thành đoạn văn thường. Logo nổi vẫn giữ vị trí và kiểu bao chữ.

| Tệp (bản có thiết kế) | Word mở | Hình mờ Word thấy | Màu trang | Viền trang | Hình nổi |
|---|---|---|---|---|---|
| google-docs-ke-hoach.docx | mở được | BẢN NHÁP | #FFF2CC | viền đôi | 1 |
| bao-cao-do-an.docx | mở được | BẢN NHÁP | #FFF2CC | viền đôi | 1 |
| chu-to-hop-ngang.docx | mở được | BẢN NHÁP | #FFF2CC | viền đôi | 0 (không có ảnh) |
| cong-van-thong-bao.docx | mở được | BẢN NHÁP | #FFF2CC | viền đôi | 1 |
| nhan-xet-theo-doi.docx | mở được | BẢN NHÁP | #FFF2CC | viền đôi | 0 (không có ảnh) |

### Chưa kiểm

- Tệp xuất thật từ Google Docs (cần tài khoản Google): mới kiểm theo cấu trúc tệp Google Docs xuất, chưa có tệp thật.
- Mở bằng LibreOffice, Pages, và Word cho macOS.
- Người dùng thật làm theo kịch bản. Nên có ít nhất 3 sinh viên và 2 nhân viên văn phòng dùng thử trước khi phát hành rộng.

### Khoảng trống đã biết khi chuyển từ Word

- Hộp chữ, hình vẽ (shape), WordArt, SmartArt, biểu đồ, công thức: chữ bên trong được giữ, đối tượng thì không.
- Kiểu (style) tự đặt trong tệp chỉ được hiện theo kiểu gần nhất của VietWord.
- Điểm dừng tab bị mất.
- Ảnh trong ô bảng chưa được vẽ.
- Bao chữ vuông dời cả đoạn sang bên ảnh, chưa xếp từng dòng quanh ảnh như Word.
- Một tài liệu chỉ có một phần (section): đổi hướng giấy giữa chừng hay đánh số lại trang chưa làm được.

## 2. Đối chiếu với bảng menu §1

Chỉ xét các dòng có đợt MVP. "Có": dùng được trong bản này. "Một phần": có phần chính, thiếu phần ghi ở cột cuối. "Chưa có": chưa làm.

| Tab | Tính năng | Trạng thái | Ghi chú |
|---|---|---|---|
| Tệp | Mới từ mẫu (mẫu FPT) | Chưa có | Chỉ có tài liệu trắng |
| Tệp | Mở, Lưu, Lưu thành | Một phần | Mở .docx, .doc, PDF có chữ; lưu .docx, .pdf; chưa có .odt, .rtf, .html, .md, .txt |
| Tệp | Tệp gần đây | Có | 10 tệp mới nhất |
| Tệp | Xuất PDF | Có | Chưa có PDF/A, mật khẩu |
| Tệp | Bảo vệ tài liệu | Chưa có | |
| Tệp | Lịch sử phiên bản trên máy | Chưa có | |
| Tệp | In, thiết lập trang | Có | Có xem trước; mới in thử vào máy in ảo |
| Tệp | Chia sẻ (gửi tệp) | Chưa có | Dùng Lưu thành rồi gửi tay |
| Tệp | Ngôn ngữ | Một phần | Giao diện tiếng Việt; tệp ghi `vi-VN`; chưa chọn ngôn ngữ kiểm tra |
| Sửa | Hoàn tác, cắt, sao chép, dán | Một phần | Chưa có "dán không định dạng"; chưa chuẩn hóa NFC khi dán |
| Sửa | Tìm và thay thế, tìm không dấu | Có | Chưa có biểu thức chính quy |
| Trang chủ | Sao định dạng | Có | |
| Trang chủ | Phông, cỡ, đậm, nghiêng, gạch, chỉ số, màu, tô sáng, xóa định dạng | Một phần | Chưa có Đổi kiểu chữ (Change Case) |
| Trang chủ | Dấu đầu dòng, đánh số, thụt lề, căn lề, giãn dòng | Một phần | Chưa có danh sách nhiều cấp gắn đề mục, đổ màu và viền đoạn |
| Trang chủ | Sắp xếp đoạn theo ABC tiếng Việt | Chưa có | Collation có trong `vs-text-vi`, chưa có nút |
| Trang chủ | Kiểu (đề mục, tiêu đề) tên tiếng Việt | Có | Đề mục 1–6 |
| Trang chủ | Chính tả (Editor) | Chưa có | Thuộc change `vietword-add-vietnamese-spellcheck` |
| Trang chủ | Plug-in AI | Có | Ngăn bên phải, Ctrl+Alt+I |
| Chèn | Ngắt trang, trang bìa | Một phần | Ngắt trang có; trang bìa chưa |
| Chèn | Bảng | Một phần | Chèn, thêm/xóa hàng cột; gộp ô đọc được từ Word nhưng chưa gộp được bằng nút |
| Chèn | Ảnh, hình vẽ, hộp chữ, WordArt | Một phần | Ảnh đầy đủ (kéo, đổi cỡ, cắt, xoay, lật, bao chữ); chưa có hình vẽ, hộp chữ, WordArt |
| Chèn | Liên kết, bookmark, tham chiếu chéo | Một phần | Liên kết có (bấm mở, sửa, bỏ); bookmark, tham chiếu chéo chưa |
| Chèn | Bình luận | Có | |
| Chèn | Đầu trang, chân trang, số trang | Một phần | Một phần (section) cho cả tài liệu; chưa có số La Mã, đánh số lại |
| Chèn | Trường, ngày giờ kiểu Việt | Một phần | Chèn ngày giờ dạng chữ; chưa phải trường tự cập nhật |
| Chèn | Công thức, ký hiệu | Một phần | Ký hiệu có; công thức chưa |
| Chèn | Mục lục | Có | |
| Thiết kế | Chủ đề, bộ màu, bộ phông | Có | Mới trong bản này |
| Thiết kế | Bộ kiểu, giãn đoạn | Chưa có | Giãn đoạn đặt ở thẻ Bố cục, từng đoạn |
| Thiết kế | Hình mờ, màu trang, viền trang | Có | Hình mờ chữ; chưa có hình mờ ảnh |
| Bố cục | Lề (có mẫu văn bản hành chính), hướng, khổ giấy, ngắt trang | Một phần | Chưa có chia cột, ngắt phần (section), số dòng |
| Bố cục | Thụt lề, giãn đoạn, vị trí, bao chữ, căn, xoay | Một phần | Có cho đoạn và ảnh; chưa có nhóm (Group) |
| Tham chiếu | Mục lục, cập nhật | Có | |
| Tham chiếu | Chú thích cuối trang, cuối tài liệu | Một phần | Cuối trang có; cuối tài liệu chưa |
| Tham chiếu | Trích dẫn và danh mục tài liệu | Chưa có | Hoãn theo yêu cầu (không cần cho MVP hôm nay) |
| Tham chiếu | Chú thích hình, bảng; danh mục hình | Một phần | Chú thích "Hình", "Bảng" có; danh mục hình chưa |
| Tham chiếu | Tham chiếu chéo | Chưa có | |
| Gửi thư | Trộn thư cơ bản | Có (17/12/2026) | Danh sách .xlsx, .csv (UTF-8, Windows-1258); chèn trường; xem trước từng bản; trộn ra tài liệu mới; số tiền bằng chữ miền Bắc/Nam; hỏi trước khi kết nối nguồn ghi trong tệp. Chưa có .xls/.ods, lọc bản ghi, quy tắc IF, phong bì, nhãn, gửi email |
| Xem lại | Chính tả | Chưa có | |
| Xem lại | Đếm từ | Có | |
| Xem lại | Bình luận (mới, trả lời, xong) | Một phần | Thêm, xóa, ngăn bình luận có; trả lời từ Word được giữ, chưa trả lời được trong VietWord |
| Xem lại | Theo dõi thay đổi, chấp nhận/từ chối | Có | Sửa của AI và agent cũng được theo dõi |
| Xem lại | So sánh, gộp | Chưa có | |
| Xem lại | Hạn chế sửa | Chưa có | |
| Xem | Bố cục in | Một phần | Chỉ có bố cục in; chưa có chế độ đọc, dàn ý, web |
| Xem | Ngăn điều hướng | Một phần | Bấm để tới đề mục; chưa kéo thả chương |
| Xem | Thu phóng, ký tự ẩn | Một phần | Có; chưa có thước, lưới, chia đôi cửa sổ |
| Xem | Chế độ sửa, gợi ý, chỉ xem | Một phần | Theo dõi thay đổi thay cho "gợi ý"; chưa có chỉ xem |
| Mở rộng | MCP và gói tác vụ AI | Có | |

### Tóm tắt

Phần người dùng Word gặp hằng ngày khi mở, sửa và lưu lại tệp đã dùng được: chữ, kiểu, danh sách, bảng, ảnh, liên kết, đầu/chân trang, chú thích, mục lục, bình luận, theo dõi thay đổi và thiết kế trang. Đã kiểm bằng Word thật.

Hai thiếu sót sẽ bị người chuyển từ Word nhận ra ngay, nên làm tiếp trước khi phát hành rộng:

1. **Chính tả tiếng Việt.**
2. **Mẫu tài liệu** (báo cáo FPT, văn bản hành chính) và **đổi kiểu chữ**.

## 3. Check đã chạy

| Check | Kết quả |
|---|---|
| `cargo fmt --all --check` | đạt |
| `cargo clippy --workspace --all-targets -- -D warnings` | đạt |
| `cargo test --workspace` | đạt (vw-app 81, vw-engine 52, vw-docx 38, và các crate khác) |
| `tools/interop/check-in-word.ps1` với Word 16 | đạt, như bảng trên |
| `openspec validate` | chưa chạy |
| Bản build release, bộ cài | chưa chạy |
