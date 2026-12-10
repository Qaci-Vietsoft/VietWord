# vietword-add-page-design-fields

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-page-design-fields` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo) |
| Dòng trong sheet | VietWord trong [bảng QACI](../../../03-ung-dung/02-tinh-nang-format-qaci.xlsx): "Bảo vệ và làm sạch tài liệu", "In, thiết lập trang", "Hoàn tác, cắt, dán, dán không định dạng", "Sắp xếp đoạn theo ABC", "Biểu đồ, SmartArt", "Trang bìa", "Công thức toán", "Liên kết, bookmark", "Trường, ngày giờ kiểu Việt", "Thẻ thông minh", "Thiết kế", "Chỉ mục", "Gõ giọng nói, đọc to", "Chế độ xem" |
| Tính năng PRD | WRD-F3.4, WRD-F4.4 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)). **Mã mới, cần thêm vào PRD:** WRD-F1.5, F1.6, F2.5, F3.6, F5.7, F6.4, F7.5, F7.6, F8.4, F10.6, F10.7 |
| Persona | P1 Sinh viên (công thức, chỉ mục, làm sạch trước khi nộp); P3 Giảng viên (giáo trình có chỉ mục); P4 Văn phòng (ngày tháng theo thể thức, mật khẩu, watermark) |
| Trục tự chủ | T4 (công thức OMML, trường, chỉ mục khứ hồi với Word); T3 (mọi tính năng chạy offline) |
| Cần threat model | Không. Hai điểm liên quan đã thành scenario: liên kết hiển thị địa chỉ thật, dán không tải ảnh từ xa. Gõ giọng nói hỏi đồng ý trước khi nghe |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Năm change VietWord hiện có phủ soạn thảo cơ bản, tệp và mẫu, cộng tác, AI, chính tả. Bảng QACI còn 14 dòng VietWord chưa có requirement, trong đó có công thức toán (WRD-F3.4) và cột, watermark (WRD-F4.4) mà change `vietword-add-core-authoring` đã ghi là "change riêng". Change này phủ nốt các dòng đó để mọi dòng MVP của VietWord đều có tiêu chí chấp nhận.

## What Changes

- Thêm 13 requirement cho VietWord.
- Tiếng Việt: sắp đoạn theo thứ tự chữ cái tiếng Việt và ngày dd/mm/yyyy; dán chuẩn hóa NFC; trường ngày "Hà Nội, ngày … tháng … năm …" đúng quy tắc số 0 của NĐ 30/2020; chỉ mục sắp theo tiếng Việt; watermark "BẢN NHÁP" đủ dấu.
- Khứ hồi với Word: công thức OMML, biểu đồ, SmartArt, trường, chỉ mục, mật khẩu mở tệp.
- Tính năng Beta ghi rõ: biểu đồ và SmartArt, thẻ thông minh, gõ giọng nói và đọc to.
- Số liệu **cần PO và Tech Lead chốt ở Cổng 1**: tối thiểu 200 bước hoàn tác.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `vietword`: thêm 13 requirement. Không đụng requirement mà các change VietWord khác đang sửa.

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Phần lớn có sẵn trong WordCraft (270+ lệnh). Mã mới: sắp đoạn theo collation `vi`, mẫu trường ngày kiểu Việt, nhãn chỉ mục tiếng Việt, kiểm tra trước khi chia sẻ, nối giọng đọc của hệ điều hành |
| Upstream | Lỗi khứ hồi OMML, SmartArt, trường gửi thành issue upstream |
| App khác | Bộ vẽ công thức có thể dùng chung với VietNotion |
| Tài liệu người dùng | Hướng dẫn tiếng Việt: công thức toán, chỉ mục, làm sạch trước khi nộp bài |

## Ngoài phạm vi

- Nhúng bảng hoặc biểu đồ VietCell có liên kết dữ liệu (WRD-F3.5, GA).
- Macro VBA: không làm.
- Cổng MCP của VietWord: đã có trong `vietword-add-ai-plugin`.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Công thức OMML phức tạp hiển thị lệch Word | Corpus công thức từ giáo trình Toán, Kinh tế lượng; so sánh ảnh |
| Mật khẩu mở tệp không tương thích Word | Dùng đúng chuẩn mã hóa Agile của Office; test với Word 2016 trở lên |
| Gõ giọng nói tiếng Việt của hệ điều hành chất lượng thấp | Để ở Beta; cân nhắc mô hình trên máy sau SPK |
