# ADR-0011: Desktop-first cho Windows và macOS, phát hành qua Store của viện

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** (định hướng mới do PO/mentor đưa ra ngày 07/12/2026, BA ghi lại) |
| Ngày | 07/12/2026 |
| Phạm vi | Cả 8 app |
| Sửa một phần | [ADR-0001](ADR-0001-nen-tang-ui-rust-egui.md) (yêu cầu chạy web từ cùng mã nguồn), [ADR-0004](ADR-0004-crdt-loro-cho-cong-tac.md) (thời điểm L2 cho VietSlide) |

## 1. Bối cảnh

Kế hoạch cũ: mỗi app có cả bản desktop và bản web WASM ngay từ MVP. Định hướng mới:

- Tập trung app desktop cho Windows và macOS.
- Đóng gói bộ cài và phát hành qua Store có sẵn của viện.

## 2. Quyết định

1. MVP chỉ phát hành **app desktop**: Windows 10/11 (bộ cài `.exe`/`.msi`) và macOS 13 trở lên (`.dmg`/`.pkg`, chạy cả chip Apple và Intel). Linux giữ trong CI nếu chi phí thấp, không cam kết hỗ trợ.
2. Bản web WASM của các app chuyển sang **GA**, tùy kết quả khảo sát pilot.
3. Chia sẻ đi theo năm bậc S0–S4 trong [Desktop-first và chia sẻ](../04-desktop-first-va-chia-se.md#3-năm-bậc-chia-sẻ-khi-chỉ-có-app-desktop).
   - MVP tối thiểu: S0 (gửi file) và S1 (góp ý trong file).
   - Link VietSoft (S3) mở thẳng app qua giao thức `vietsoft://`, hoặc mở trang xem trước khi máy chưa cài app.
4. VietNotion vẫn cần máy chủ chuyển tiếp ngay từ MVP (ADR-0004 giữ nguyên với VietNotion).
5. Khóa theo slide (SLD-F7.3, L2) chuyển từ MVP sang Beta nếu MVP chưa có đội backend (DQ5).

## 3. Hệ quả

**Tốt:**

- Bỏ được việc làm cho 4 app ArtCraft chạy mượt trong trình duyệt: tải nặng, khó dùng IME và font hệ thống.
- Ký số bằng USB token (VietPDF) chỉ khả thi trên desktop, nên càng hợp.
- Mô hình AI chạy trên máy và cổng MCP ([ADR-0012](ADR-0012-ai-byok-va-cong-mcp.md)) là thế mạnh tự nhiên của desktop.

**Phải làm thêm:**

- Ký mã Windows; ký và notarize macOS.
- Tự cập nhật.
- Liên kết loại tệp và giao thức `vietsoft://`.
- Kiểm thử bộ gõ và font trên máy Mac thật; máy build macOS.

**Mất:**

- Người chưa cài app, hoặc chỉ có điện thoại, chỉ xem được bản xem trước chứ không sửa được.
- Phòng máy công cộng phụ thuộc việc trường cài sẵn app (DQ6).

## 4. Câu hỏi mở

DQ1–DQ6 trong [Desktop-first và chia sẻ §7](../04-desktop-first-va-chia-se.md#7-câu-hỏi-cần-trả-lời). Quan trọng nhất là DQ1: Store của viện có nhận gói macOS không.

## 5. Cách kiểm chứng

| Spike | Câu hỏi | Ngưỡng |
|---|---|---|
| SPK-PLT-04 | Build, ký, cài 4 app ArtCraft trên Windows 11 và macOS (chip Apple, chip Intel) | Cài không có cảnh báo bảo mật; mở .docx bằng bấm đúp; link `vietsoft://` mở đúng app |
| SPK-PLT-05 | Ma trận IME I1–I7 trên app egui đã build | Không lỗi ở các ô ✅ của NFR §3 |
