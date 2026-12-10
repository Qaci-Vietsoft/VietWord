# vietword-add-vietnamese-spellcheck

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-vietnamese-spellcheck` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo) |
| Tính năng PRD | WRD-F5.1, WRD-F5.3 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Trục tự chủ | T3 (chạy offline), T2 (văn bản không rời khỏi máy) |
| Cần threat model | Có: từ điển cá nhân được đồng bộ ([threat-model.md](threat-model.md)) |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Sinh viên FPT (persona P1) nộp báo cáo, luận văn bằng tiếng Việt và bị trừ điểm vì lỗi chính tả phổ biến: "sử lý" (đúng: xử lý), "chuẩn đoán" (đúng: chẩn đoán), "nghành" (đúng: ngành), nhầm dấu hỏi/ngã. Nhân viên văn phòng (P4) gặp cùng vấn đề khi soạn công văn. WordCraft (upstream) có khung kiểm tra chính tả `craft-proof` chạy offline nhưng chưa có dữ liệu tiếng Việt ([VS-ART-03](../../../docs/vietsoft/00-dinh-huong/03-artcraft-va-chien-luoc-fork.md)).

Đây là tính năng XL duy nhất của MVP VietWord và là điểm khác biệt rõ nhất so với bản soạn thảo web của đối thủ khi không có mạng. PRD yêu cầu bắt đầu từ Sprint 0.

## What Changes

- Thêm crate `vs-proof-vi` cắm vào `craft-proof`, gồm **tầng 1** (âm tiết hợp lệ theo cấu trúc phụ âm đầu + vần + thanh) và **tầng 2** (từ điển từ nhiều âm tiết, danh sách cặp lỗi thường gặp s/x, tr/ch, d/gi/r, l/n, hỏi/ngã).
- Gạch chân lỗi và đưa tối đa 5 gợi ý theo thứ tự khả năng, chạy hoàn toàn trên máy.
- Bỏ qua URL, email, đường dẫn tệp, đoạn mã, từ viết hoa toàn bộ (viết tắt) và từ có chữ số.
- Nhận diện ngôn ngữ theo đoạn (vi/en) để dùng đúng từ điển.
- Từ điển cá nhân: thêm, xóa, xuất; đồng bộ giữa các máy qua tài khoản VietSoft (mã hóa).
- **Ngoài phạm vi:** tầng 3 (mô hình ngữ cảnh, bắt lỗi "đúng âm tiết nhưng sai từ" như "dành dụm"/"giành giật"), kiểm tra ngữ pháp, gợi ý văn phong. Sẽ là change riêng `vietword-add-context-spellcheck`.

## Capabilities

### New Capabilities

Không có capability mới. Phần dùng chung giữa các app (âm tiết hợp lệ) đã nằm trong `platform-vietnamese-text` theo ADR-0007; change này không thay đổi spec nền tảng.

### Modified Capabilities

- `vietword`: sửa requirement "Chính tả tiếng Việt (WRD-F5.1)" (thêm hiệu năng, vùng bỏ qua, gợi ý tối đa); thêm requirement "Nhận diện ngôn ngữ theo đoạn (WRD-F5.3)" và "Từ điển cá nhân (WRD-F5.1)".

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Crate mới `vs-proof-vi`; điểm nối trong `wordcraft` qua `craft-proof`; không sửa lõi upstream nếu tránh được |
| Dữ liệu | Từ điển tiếng Việt (nguồn và license theo kết quả VI-4); đóng gói cùng ứng dụng, cập nhật có chữ ký |
| App khác | VietSlide, VietMail, VietNotion dùng lại `vs-proof-vi` ở change sau |
| Upstream | Đề xuất đóng góp dữ liệu âm tiết và điểm nối ngôn ngữ cho `craft-proof` (ADR-0002) |
| Hiệu năng | Không làm chậm gõ; kiểm tra nền 100 trang ≤ 10 giây (WRD-NFR-04) |
| Bảo mật, riêng tư | Văn bản không gửi ra ngoài; từ điển cá nhân có thể chứa tên riêng nên được mã hóa khi đồng bộ |

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Không có nguồn từ điển tiếng Việt license mở đủ tốt | VI-4 đánh giá ≥ 3 nguồn; tự xây danh sách cặp lỗi từ bài viết sinh viên đã ẩn danh (có đồng ý) |
| Báo lỗi sai nhiều làm người dùng tắt tính năng | Chỉ số "tỷ lệ chấp nhận gợi ý" ≥ 50%; ưu tiên độ chính xác hơn độ phủ ở bản đầu |
| Tên riêng, thuật ngữ chuyên ngành bị gạch chân | Không gạch chân âm tiết hợp lệ viết hoa đầu; từ điển cá nhân; danh sách thuật ngữ CNTT phổ biến |
