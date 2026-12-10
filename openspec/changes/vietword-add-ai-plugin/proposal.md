# vietword-add-ai-plugin

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-ai-plugin` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH, KhoaHLD (`vs-ai-client`) (BA viết bản phác thảo) |
| Dòng trong sheet phân công | 9 Plug-in AI |
| Tính năng | WRD-F12.1, WRD-F12.2 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)); AI-F01, AI-F05–AI-F08, AI-F10, AI-F11 ([Kết nối mô hình AI](../../../docs/vietsoft/02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md)) |
| Persona | P1 Sinh viên (dàn ý, viết lại, tóm tắt); P3 Giảng viên (tóm tắt bài nộp, cần biết đoạn nào do AI viết); P4 Văn phòng (viết lại giọng hành chính) |
| Trục tự chủ | T5 (người dùng chọn mô hình, kể cả mô hình chạy trên máy; PII Shield trên máy); T3 (mô hình trên máy dùng được offline) |
| Cần threat model | **Có**: AI, dữ liệu cá nhân gửi ra nước ngoài, cổng MCP là ranh giới tin cậy mới ([threat-model.md](threat-model.md)) |
| Phụ thuộc | [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md) (trạng thái Đề xuất) phải được duyệt. Spec `platform-ai-gateway` phải được sửa trước khi archive change này (xem "Rủi ro") |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Mentor thêm dòng "Plug-in AI" vào sheet nhưng chưa có mô tả. Theo [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md) và [VS-AI-05](../../../docs/vietsoft/02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md), BA hiểu dòng này là **cắm AI vào VietWord** theo ba cách:

1. Người dùng tự đưa khóa API (BYOK).
2. Mô hình chạy trên máy (Ollama, LM Studio).
3. Agent bên ngoài (Claude Desktop, Cursor…) điều khiển VietWord qua cổng MCP.

Thêm vào đó là gói tác vụ mẫu, loại gói chỉ chứa chữ. **Không** có nghĩa là hệ plug-in chạy mã của bên thứ ba: VS-AI-05 §3 đã ghi rõ không làm ở MVP vì rủi ro bảo mật.

Spec hiện hành mới có "AI viết lại có gắn nhãn" và chưa nói AI chạy bằng mô hình nào. Bản tham khảo WordCraft có máy chủ MCP, lớp lệnh hơn 270 lệnh, và cho đặt tên tác giả cho thay đổi của agent ([AI-native §4](../../../docs/vietsoft/00-dinh-huong/05-ai-native-va-agent-ready.md)). VietWord học cách làm đó rồi tự viết (`vw-engine`, `vw-agent`, `vw-mcp`; ADR-0013), kèm Việt hóa và rào chắn an toàn.

## What Changes

- **Tách capability:** chuyển "AI viết lại có gắn nhãn (WRD-F12.1)" từ `vietword` sang capability mới `vietword-ai`. Gom mọi tính năng AI của VietWord vào một chỗ và giữ `vietword` dưới ngưỡng 40 requirement.
- **WRD-F12.1:** thêm yêu cầu ghi thay đổi được theo dõi với tác giả "AI (<tên mô hình>)" khi theo dõi thay đổi đang bật (AI-F08).
- **Thêm** "Bảng trợ lý AI với mô hình tùy chọn (AI-F07, AI-F01)":
  - AI tắt mặc định;
  - hỏi đồng ý lần đầu gửi ra ngoài máy;
  - mô hình trên máy thì nội dung không rời khỏi máy;
  - che CCCD, SĐT trước khi gửi.
- **Thêm** "Tóm tắt và tạo dàn ý (WRD-F12.2)":
  - kết quả chỉ chèn khi người dùng chọn;
  - dàn ý dùng kiểu Tiêu đề để mục lục nhận ra;
  - chữ ẩn được đánh dấu hoặc loại bỏ, kèm cảnh báo (WRD-SEC-05);
  - báo khi tài liệu vượt giới hạn mô hình.
- **Thêm** "Cổng MCP cho agent bên ngoài (AI-F10)":
  - tắt mặc định, chỉ nhận kết nối trên máy, có mã truy cập;
  - thư mục cho phép;
  - sửa đổi của agent là thay đổi được theo dõi;
  - lệnh nhạy cảm cần xác nhận trong chính VietWord.
- **Thêm** "Gói tác vụ mẫu tiếng Việt (AI-F11)": gói chỉ chứa chữ, từ chối mã và tệp nhị phân, người dùng xem và sửa được câu lệnh.
- Phát hành: WRD-F12.1, F12.2, AI-F07, AI-F10 ở MVP; AI-F11 ở Beta (theo VS-AI-05 §3).

## Capabilities

### New Capabilities

- `vietword-ai`: tính năng AI của VietWord. Gồm 1 requirement chuyển từ `vietword` (có sửa) và 4 requirement mới.

### Modified Capabilities

- `vietword`: xóa "AI viết lại có gắn nhãn (WRD-F12.1)" (đã chuyển sang `vietword-ai`).

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã ứng dụng | VietWord dùng `vs-ai-client` (KhoaHLD, AI-T3) và bảng trợ lý chung trong `vs-ui`. Riêng VietWord: gom ngữ cảnh (dàn ý, vùng chọn, đánh dấu chữ ẩn), ghi thay đổi với tác giả AI, danh sách lệnh nhạy cảm của cổng MCP, Việt hóa mô tả lệnh MCP |
| Bản tham khảo | Học cách máy chủ MCP của WordCraft xác nhận lệnh nhạy cảm và kiểm tra nguồn kết nối; VietWord tự viết `vw-mcp` (ADR-0013) |
| Nền tảng | Phụ thuộc AI-F01–AI-F06, AI-F12 trong `vs-ai-client`. Spec `platform-ai-gateway` cần change nền tảng sửa theo ADR-0012 |
| Pháp lý | Nhãn AI (PLT-LEG-20), chuyển dữ liệu ra nước ngoài khi người dùng tự đưa khóa (PLT-LEG-05, AI-T2) chờ pháp chế ⚖️ |
| Bảo mật | Threat model riêng ([threat-model.md](threat-model.md)); liên quan PLT-SEC-07, PLT-SEC-08, PLT-SEC-10, WRD-SEC-05 |
| Tài liệu người dùng | Hướng dẫn tiếng Việt: kết nối mô hình (khóa API, Ollama, LM Studio), dùng bảng trợ lý, bật cổng MCP an toàn, cài gói tác vụ |

## Ngoài phạm vi

- Dịch Việt ↔ Anh giữ định dạng (WRD-F12.3, Beta), kiểm tra thể thức bằng AI (WRD-F12.4, GA), chuyển báo cáo thành slide (WRD-F12.5, GA): change riêng.
- Plug-in chứa mã của bên thứ ba: không làm (VS-AI-05 §3, AI-native §8).
- Đăng nhập bằng tài khoản Claude.ai, ChatGPT trong app: không được phép theo điều khoản nhà cung cấp (VS-AI-05 §2.1).
- AI Gateway do VietSoft vận hành (ADR-0005): sau MVP, là thêm một nhà cung cấp trong `vs-ai-client`.
- Ước tính chi phí (AI-F04), nhật ký AI (AI-F13), cấu hình chính sách tổ chức (AI-F12): thuộc spec nền tảng; change này chỉ dùng kết quả của chúng.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| **Mâu thuẫn spec:** `platform-ai-gateway` hiện ghi "Mọi lời gọi AI SHALL đi qua AI Gateway", trái với BYOK và mô hình trên máy của ADR-0012 | Mở change nền tảng (đề xuất tên `platform-ai-byok-mcp`) sửa requirement "Chính sách tổ chức và định tuyến mô hình (PLT-NFR-50, PLT-NFR-54)". Change này không archive trước change đó |
| ADR-0012 chưa được duyệt | Đưa ADR-0012 vào buổi review cùng Cổng 1 của change này |
| Prompt injection qua chữ ẩn, bình luận, tài liệu nhận từ người khác (PLT-SEC-07) | Đánh dấu chữ ẩn; lệnh nhạy cảm chỉ xác nhận trong giao diện VietWord, không qua agent; threat model AIP-T1 |
| Chất lượng tiếng Việt của mô hình nhỏ trên máy không đủ cho tóm tắt | Chờ SPK-AI-02; tác vụ khai báo năng lực tối thiểu, mô hình không đủ thì làm mờ kèm lý do (AI-F03) |
| Dữ liệu cá nhân gửi ra nước ngoài khi người dùng tự đưa khóa | Hỏi đồng ý, PII Shield trên máy bật mặc định; pháp chế trả lời AI-T2 trước pilot |
