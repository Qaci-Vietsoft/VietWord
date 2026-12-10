# Design: vietword-add-menu-gaps

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA. LamTHH review và sửa.

## Context

Các tính năng trong change này phần lớn có sẵn trong WordCraft. Change dùng lại `vs-text-vi` (chuẩn hóa NFC, fold), collation `vi` và nhận diện ngôn ngữ theo đoạn (WRD-F5.3) từ các change VietWord trước. Bối cảnh: [PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md), [technical-design](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md), [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md).

## Goals / Non-Goals

**Goals:** phủ nốt các dòng MVP/Beta của VS-FEAT-01 §1; khứ hồi với Word.

**Non-Goals:** tính năng GA trong VS-FEAT-01; sửa requirement đang có.

## Decisions

### D1. Đổi hoa thường
Chuẩn hóa vùng chọn về NFC trước, đổi hoa thường theo Unicode, rồi ghi NFC. "Viết Hoa Mỗi Từ" tách theo âm tiết (dấu cách và dấu câu), không theo từ ghép. "Viết hoa chữ đầu câu" nhận dấu kết thúc câu `.`, `?`, `!`, `…`.

### D2. Chuyển chữ thành bảng
Đề xuất ký tự phân cách bằng cách đếm tab, `;`, `,` trên mỗi dòng và chọn ký tự có số lần bằng nhau ở nhiều dòng nhất. Cảnh báo dấu phẩy thập phân khi gặp mẫu `\d,\d` sau khi đã chọn phân cách là dấu phẩy.

### D3. Gạch nối
Bật `w:autoHyphenation` ở cấp tài liệu như Word. VietWord chỉ ngắt ở đoạn có `w:lang` tiếng Anh. Word không có từ điển ngắt từ tiếng Việt nên cũng không ngắt đoạn tiếng Việt; cần kiểm trong corpus.

### D4. Kiểu trích dẫn Việt Nam
Viết hai kiểu bằng CSL và dùng chung bộ xử lý CSL của Beta. Bộ xử lý cần thêm khóa sắp xếp "tên, họ đệm" cho tác giả có ngôn ngữ `vi` và khóa nhóm theo ngôn ngữ nguồn. Khi lưu .docx, danh mục và trích dẫn ghi kết quả đã tính vào trường để Word hiển thị nguyên văn; Word không có kiểu tương ứng nên sẽ không tự đổi khi mở. Nếu người dùng bấm cập nhật danh mục trong Word, Word có thể đổi kiểu: ghi trong tài liệu hướng dẫn.

### D5. Trộn thư
Khối địa chỉ và lời chào chèn thành tổ hợp `MERGEFIELD` và `IF`, không dùng `ADDRESSBLOCK`, `GREETINGLINE` vì hai trường đó của Word không có định dạng địa chỉ Việt Nam. Bỏ dòng trống bằng `IF` quanh từng dòng.

### D6. Đối tượng nhúng
Giữ nguyên phần OLE khi lưu (pass-through như WRD-F10.1). Mở đối tượng bằng ứng dụng mặc định của hệ điều hành sau khi người dùng xác nhận. Danh sách chặn đuôi tệp chạy được dùng chung với VietMail (cảnh báo tệp đính kèm nguy hiểm).

### D7. Dịch và tra cứu bằng AI
Gửi qua `platform-ai-gateway` như các lệnh AI khác. Khi dịch, thay trường, trích dẫn, công thức bằng ký hiệu giữ chỗ trước khi gửi, rồi ghép lại sau khi nhận; nếu thiếu ký hiệu giữ chỗ trong bản dịch thì báo lỗi, không ghép.

### D8. Vị trí mã

| Thành phần | Nơi |
|---|---|
| Đổi hoa thường, cảnh báo dấu phẩy, khối địa chỉ, lời chào | `crates/vs-word-vi` |
| Kiểu trích dẫn Việt Nam (tệp CSL) | `assets/csl/` của VietWord |
| Danh sách đuôi tệp chạy được | `vs-desktop` (dùng chung với VietMail) |
| Dịch, tra cứu | `platform-ai-gateway` + bảng trợ lý của `vietword-add-ai-plugin` |
| Phần còn lại | fork WordCraft |

## License của phụ thuộc mới

Không thêm phụ thuộc mới. Bộ xử lý CSL đã có trong kế hoạch Beta của WRD-F7.4.
