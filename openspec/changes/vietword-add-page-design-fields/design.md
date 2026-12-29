# Design: vietword-add-page-design-fields

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

## Context

WordCraft đã có phần lớn các tính năng này (trình soạn công thức, biểu đồ, SmartArt, trường, chỉ mục, mã hóa). Change `vietword-add-core-authoring` đã thêm collation `vi`, `vs-text-vi::fold` và bộ kiểu tiếng Việt; change này dùng lại. Bối cảnh: [PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md), [technical-design](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md), [ADR-0003](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0003-dinh-dang-file-ooxml-native.md).

## Goals / Non-Goals

**Goals:** phủ nốt các dòng VietWord trong bảng QACI; khứ hồi với Word.

**Non-Goals:** nhúng VietCell có liên kết, macro.

## Decisions

### D1. Sắp đoạn
Dùng collation `vi` của change `vietword-add-core-authoring`. Nhận dạng ngày dd/mm/yyyy ở đầu đoạn; không nhận mm/dd.

### D2. Trường ngày kiểu Việt
Mẫu trường `DATE \@ "'Hà Nội, ngày' dd 'tháng' M 'năm' yyyy"` và biến thể. Quy tắc NĐ 30/2020 (tháng 1, 2 có số 0) không biểu diễn được bằng một mã định dạng duy nhất của Word, nên khi người dùng chọn mẫu thể thức, VietWord chèn trường lồng `IF` theo tháng. Kiểm tra Word hiển thị đúng trong corpus.

### D3. Công thức
Lưu OMML. Nhập bằng cú pháp kiểu LaTeX hoặc UnicodeMath, chuyển sang OMML qua bộ chuyển của upstream.

### D4. Kiểm tra trước khi chia sẻ
Dùng chung danh mục kiểm tra với VietPDF (PDF-F8.3): tác giả, bình luận, thay đổi được theo dõi, chữ ẩn, thuộc tính tùy chỉnh. Thuộc tính "Có nội dung do AI tạo" (PLT-LEG-20) không bị xóa theo mặc định; xóa phải xác nhận riêng.

### D5. Giọng nói
Đọc to qua API giọng đọc của hệ điều hành. Gõ giọng nói qua dịch vụ nhận dạng của hệ điều hành (Windows Voice Typing, macOS Dictation) hoặc mô hình trên máy sau SPK; không gửi âm thanh tới máy chủ VietSoft.

### D6. Vị trí mã

| Thành phần | Nơi |
|---|---|
| Sắp đoạn, trường ngày kiểu Việt, nhãn chỉ mục | `crates/vs-word-vi` |
| Kiểm tra trước khi chia sẻ | `vs-desktop` (dùng chung với VietPDF) |
| Công thức, biểu đồ, SmartArt, mã hóa | fork WordCraft |

## License của phụ thuộc mới

Phần in (WRD-F10.7) dùng `winprint` và các crate PDF ghi trong [design của vietword-fix-tester-files](../vietword-fix-tester-files/design.md#license-của-phụ-thuộc-mới). Các phần khác không thêm phụ thuộc mới.

## Hiệu năng trên máy chuẩn (i5 thế hệ 10, 8 GB RAM)

| Chỉ số | Ngưỡng |
|---|---|
| Sắp 1.000 đoạn | ≤ 300 ms |
| Mở tài liệu 50 trang có 200 công thức | ≤ 3 giây |
| Cập nhật chỉ mục 500 mục từ trong tài liệu 300 trang | ≤ 2 giây |
| Hoàn tác một bước | ≤ 50 ms |

## Risks / Trade-offs

- Trường lồng `IF` cho quy tắc tháng của NĐ 30 phức tạp, người dùng khó sửa tay. Chấp nhận; chỉ dùng khi chọn mẫu thể thức.

## Migration Plan

Change mới, không có dữ liệu cũ.

## Open Questions

- Gõ giọng nói: dùng dịch vụ của hệ điều hành hay chờ mô hình trên máy?
