# vietword-add-collab-versioning

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-collab-versioning` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH + người làm backend (BA viết bản phác thảo) |
| Dòng trong sheet phân công | 6 Theo dõi thay đổi và nhận xét; 12 Link sharing, real-time collab; 13 So sánh và gộp các phiên bản khác nhau của cùng tài liệu |
| Tính năng PRD | WRD-F6.1, F6.2, F6.3, F11.1, F11.2, F11.3, F11.4 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Persona | P1 Sinh viên làm nhóm (trưởng nhóm gộp bài, cùng sửa); P3 Giảng viên (góp ý bằng Word, so sánh bản nộp lần 1 và lần 2) |
| Trục tự chủ | T2 (tài liệu chia sẻ lưu trên cloud VietSoft tại Việt Nam); T4 (bình luận, thay đổi được theo dõi khứ hồi với Word); T3 (S0, S1 không cần máy chủ) |
| Cần threat model | **Có**: link chia sẻ, giao thức `vietsoft://`, lịch sử phiên bản và kênh presence là ranh giới tin cậy mới ([threat-model.md](threat-model.md)) |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Sinh viên chọn Google Docs vì chia sẻ link và làm nhóm. Lý do họ rời Google Docs là gộp file vỡ định dạng phút chót và giảng viên góp ý bằng Word (PRD §2). Sheet phân công vừa thêm hai dòng "Link sharing, real-time collab" và "So sánh và gộp các phiên bản".

Spec hiện hành có theo dõi thay đổi, bình luận, lưu cloud và chia sẻ link. Còn thiếu ba thứ:

- So sánh và gộp phiên bản.
- Lịch sử phiên bản.
- Cùng sửa: thấy ai đang sửa đoạn nào, không giẫm lên nhau.

Ngoài ra, requirement chia sẻ link còn một scenario mở tài liệu trên bản web. Bản web đã dời sang GA theo [ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md), nên scenario đó không còn đúng.

## What Changes

- **Tách capability:** chuyển ba requirement cộng tác hiện có (WRD-F6.1, F6.2, F11.1/F11.2) từ `vietword` sang capability mới `vietword-collaboration`. Lý do: sau các change đang mở, `vietword` sẽ có khoảng 45 requirement, vượt ngưỡng 40 trong [hướng dẫn OpenSpec §4](../../../docs/vietsoft/01-quy-trinh/02-huong-dan-openspec.md).
- **Theo dõi thay đổi (WRD-F6.1):** thêm lọc theo người sửa, scenario từ chối từng thay đổi, và scenario gõ Unikey khi đang theo dõi (ca C15). Unikey gửi phím xóa lùi rồi gửi chữ có dấu, nên không được để lại dấu xóa thừa.
- **Bình luận (WRD-F6.2):** thêm scenario khứ hồi với Word (US-WRD-05). Chuỗi trả lời, trạng thái đã giải quyết và tác giả phải giữ nguyên.
- **Chia sẻ link (WRD-F11.1, F11.2):**
  - **BREAKING (ở mức spec):** bỏ scenario "Bạn cùng nhóm mở link trên trình duyệt" (bản web).
  - Thay bằng hai scenario: bấm link mở VietWord khi máy đã cài; chưa cài thì hiện bản xem trước chỉ đọc kèm nút tải.
  - Thêm thu hồi link có hiệu lực ≤ 60 giây.
- **Thêm** "So sánh và gộp hai phiên bản (WRD-F6.3)": khác biệt hiện dưới dạng thay đổi được theo dõi, gộp bản sửa của nhiều người, không báo khác biệt giả giữa NFC và NFD, 80 trang ≤ 10 giây.
- **Thêm** "Lịch sử phiên bản (WRD-F11.3)": tự tạo phiên bản, đặt tên, so sánh, khôi phục không mất phiên bản sau, chỉ người có quyền Sửa mới xem được.
- **Thêm** "Cùng có mặt và khóa theo đoạn (WRD-F11.4)", tức mức L2: thấy ai đang sửa đoạn nào, khóa theo đoạn, cập nhật ≤ 2 giây, nhả khóa khi mất kết nối quá 60 giây, không mất chữ khi xung đột.
- Số liệu mới, **cần PO và Tech Lead chốt ở Cổng 1**: thu hồi link ≤ 60 giây; một phiên bản tự động mỗi 10 phút; giữ phiên bản 30 ngày; so sánh 80 trang ≤ 10 giây; cập nhật presence ≤ 2 giây p95; nhả khóa sau 60 giây mất kết nối.
- PRD: mở rộng tên WRD-F6.3 từ "So sánh hai phiên bản" thành "So sánh và gộp phiên bản" theo dòng 13 của sheet.

## Capabilities

### New Capabilities

- `vietword-collaboration`: cộng tác trên tài liệu VietWord (S0–S4, L0–L2). Gồm 3 requirement chuyển từ `vietword` (có sửa) và 3 requirement mới.

### Modified Capabilities

- `vietword`: xóa 3 requirement đã chuyển sang `vietword-collaboration` (WRD-F6.1, F6.2, F11.1/F11.2).

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã ứng dụng | Theo dõi thay đổi, bình luận, so sánh và gộp: chủ yếu kiểm thử và sửa phần upstream có sẵn. Thêm `people.xml` và danh tính tài khoản cho tác giả (T-WRD-17). Mới: client presence và khóa đoạn, bộ xử lý giao thức `vietsoft://`, giao diện lịch sử phiên bản |
| Máy chủ | Cần backend: lưu tệp, quyền, link, phiên bản, dựng bản xem trước (dùng chế độ không cửa sổ của WordCraft), kênh chuyển tiếp presence. Phụ thuộc câu hỏi DQ5 (MVP có người làm backend không) |
| Thứ tự phát hành | WRD-F6.1, F6.2, F6.3 không cần máy chủ (S0, S1), làm được ở MVP. F11.1–F11.3 cần backend (S3). F11.4 là Beta |
| Upstream | Phần đọc/ghi `people.xml` và lỗi khứ hồi bình luận gửi PR upstream |
| Bảo mật | Threat model riêng ([threat-model.md](threat-model.md)); liên quan PLT-SEC-05, PLT-SEC-06, WRD-SEC-06 |
| Liên kết tài liệu | PRD (dòng "Spec") và technical-design §4.6 cần thêm liên kết tới `vietword-collaboration` sau khi archive |
| Tài liệu người dùng | Hướng dẫn tiếng Việt: theo dõi thay đổi khi gõ Unikey, so sánh và gộp bài nhóm, chia sẻ link, lịch sử phiên bản, làm việc cùng lúc |

## Ngoài phạm vi

- **Cùng sửa một đoạn theo thời gian thực (L3, WRD-F11.5, GA).** [ADR-0004](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0004-crdt-loro-cho-cong-tac.md) §3 yêu cầu một ADR riêng sau spike ánh xạ mô hình tài liệu WordCraft sang CRDT. Sẽ là change `vietword-add-realtime-coediting` sau khi ADR đó được duyệt. L2 trong change này đã cho nhóm làm việc cùng lúc trên các đoạn khác nhau.
- **Phát hiện người khác đang mở cùng tệp trong thư mục đồng bộ (bậc S2).** Chờ câu hỏi DQ4 (sinh viên có OneDrive/Google Drive của trường không). Chưa có mã tính năng trong PRD.
- **Cách lưu @nhắc tên trong tệp .docx.** Chờ spike SPK-WRD-03. Scenario @nhắc tên hiện chỉ yêu cầu thông báo khi tài liệu trên cloud.
- Bản web chỉnh sửa được (WRD-F13.1): GA theo ADR-0011.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| MVP chưa có người làm backend (DQ5) | Chia phát hành: F6.1–F6.3 ở MVP không cần máy chủ; F11.x chờ backend. Tasks tách nhóm theo phụ thuộc này |
| Khóa theo đoạn khó với thao tác cấu trúc (thêm hoặc xóa đoạn, bảng, phần) khi nhiều người cùng sửa | Spike SPK-WRD-08 trước khi làm F11.4 (design D7); quy tắc khóa vùng cho đoạn mới chèn |
| Mô hình tài liệu WordCraft chưa có ID đoạn ổn định qua các lần sửa | [PIC] kiểm tra ở task 1.2; nếu chưa có, dùng `w14:paraId` hoặc thêm ID trong lớp VietSoft |
| Gộp bản sửa của nhiều người chạm cùng chỗ gây khó hiểu | Scenario "Hai người sửa cùng một câu" yêu cầu giữ cả hai bản sửa có tên người; hướng dẫn người dùng có ví dụ |
| Link "Ai có link" lan ra ngoài | Mặc định phạm vi Trong tổ chức, thu hồi ≤ 60 giây, tổ chức cấm được link công khai (PLT-SEC-05) |
