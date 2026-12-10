# vietword-add-menu-gaps

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-menu-gaps` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo) |
| Nguồn | [Đối chiếu menu Microsoft/Google](../../../docs/vietsoft/03-ung-dung/01-doi-chieu-menu-microsoft-google.md) §1, các dòng MVP/Beta chưa có requirement (xem [doi-chieu-menu-va-spec.md](../../doi-chieu-menu-va-spec.md) §1) |
| Tính năng PRD | WRD-F7.4, WRD-F12.3 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)). **Mã mới, cần thêm vào PRD:** WRD-F1.7, F1.8, F2.6, F2.7, F3.7, F3.8, F4.5, F8.5, F8.6, F12.6 |
| Persona | P1 Sinh viên (trích dẫn kiểu trường, dịch tóm tắt, ký hiệu); P3 Giảng viên (đánh số dòng, xem hai bản cạnh nhau); P4 Văn phòng (trộn thư có lời chào, phong bì, nhãn) |
| Trục tự chủ | T4 (khứ hồi với Word: trường trộn thư, số dòng, đối tượng nhúng, trích dẫn); T3 (mọi tính năng không AI chạy offline) |
| Cần threat model | Không cần riêng. Đối tượng nhúng chạy được bị chặn (scenario). Hai requirement AI theo threat model của `vietword-add-ai-plugin` |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Đối chiếu VS-FEAT-01 với spec sau khi archive 6 change VietWord còn 14 dòng MVP/Beta trên menu Word và Google Docs chưa có tiêu chí chấp nhận. Phần lớn là tính năng nhỏ, nhưng có ba dòng có quy tắc riêng của Việt Nam mà QA không tự đoán được: viết hoa chữ có dấu (kể cả NFD), kiểu trích dẫn của trường Việt Nam (tài liệu tiếng Việt trước, xếp theo tên), và khối địa chỉ, lời chào trộn thư theo cách viết Việt Nam.

## What Changes

- Thêm 10 requirement vào `vietword`:
  - MVP: đổi chữ hoa thường, xóa định dạng, hiện ký tự ẩn (F1.7); ký hiệu và đường kẻ ngang (F1.8); chuyển chữ ↔ bảng (F3.7); gạch nối cho đoạn tiếng Anh và đánh số dòng (F4.5); thước, lưới, chia cửa sổ, xem cạnh nhau (F2.6); giao diện tiếng Việt (F2.7); kiểu trích dẫn Việt Nam (F7.4, phần CSL ở Beta).
  - Beta: quy tắc trộn thư, khối địa chỉ, lời chào (F8.5); phong bì và nhãn (F8.6); chữ cái đầu lớn và đối tượng nhúng (F3.8).
- Thêm 2 requirement Beta vào `vietword-ai`: dịch Việt ↔ Anh giữ định dạng (F12.3); tra cứu nhanh bằng AI (F12.6, thay cho Researcher, Smart Lookup).
- Không sửa requirement nào đang có.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `vietword`: thêm 10 requirement.
- `vietword-ai`: thêm 2 requirement. Capability này do `vietword-add-ai-plugin` tạo, nên change này **archive sau** `vietword-add-ai-plugin`.

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | VietWord tự viết (bản tham khảo đã làm phần lớn, học cách làm). Phần riêng tiếng Việt: đổi hoa thường theo âm tiết và chuẩn hóa NFC, cảnh báo dấu phẩy thập phân khi chuyển chữ thành bảng, hai kiểu trích dẫn Việt Nam, khối địa chỉ 2 cấp, lời chào theo giới tính, chặn đối tượng nhúng chạy được |
| Nền tảng | F2.7 (giao diện tiếng Việt) nên được nâng thành yêu cầu chung của 8 app ở `platform-desktop`; khi đó requirement này chỉ giữ scenario riêng của VietWord |
| App khác | Khối địa chỉ 2 cấp dùng chung dữ liệu hành chính với VietBrowser (tự điền địa chỉ) |
| Tài liệu người dùng | Hướng dẫn chọn kiểu trích dẫn của trường, trộn thư có lời chào |

## Ngoài phạm vi

- Gửi kết quả trộn thư qua VietMail (GA).
- Từ điển đồng nghĩa tiếng Việt (GA, chưa có dữ liệu có license dùng được).
- Chụp màn hình chèn vào tài liệu, bút vẽ (GA).
- Icons, mô hình 3D, kho ảnh, video trực tuyến: không làm.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Mỗi trường có quy định trích dẫn khác nhau, hai kiểu có sẵn không khớp hết | Hai kiểu có sẵn theo mẫu phổ biến; Beta cho nhập CSL; xin quy định của FPT University trước khi chốt |
| Trường trộn thư có quy tắc lồng làm Word báo lỗi | Chỉ dùng trường chuẩn IF, SKIPIF, NEXT, MERGEFIELD; kiểm trong corpus |
| Dịch bằng AI làm hỏng trường, trích dẫn | Tách trường và trích dẫn khỏi nội dung gửi mô hình, ghép lại sau; scenario bắt buộc giữ nguyên |
