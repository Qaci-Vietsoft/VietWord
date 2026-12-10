# platform-update-ai-byok-mcp

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `platform-update-ai-byok-mcp` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | KhoaHLD (`vs-ai-client`, cổng MCP), Tech Lead (BA viết bản phác thảo) |
| Dòng trong sheet | Nền tảng chung: "Plug-in AI", "Cổng MCP VietSoft"; dòng "Plug-in AI" và "Cổng cho AI agent (MCP)" của từng app |
| Căn cứ | [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md), [VS-AI-05](../../../docs/vietsoft/02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md), [VS-DIR-05](../../../docs/vietsoft/00-dinh-huong/05-ai-native-va-agent-ready.md) |
| Persona | P1 Sinh viên (dùng khóa của mình hoặc mô hình miễn phí trên máy); P3 Giảng viên; P5 Quản trị (tắt AI trong kỳ thi) |
| Trục tự chủ | T5 (người dùng chọn mô hình, có mô hình trên máy, che PII trên máy); T3 (mô hình trên máy chạy offline) |
| Cần threat model | **Có**: dữ liệu cá nhân gửi ra nước ngoài, khóa API của người dùng, cổng MCP là ranh giới tin cậy mới. Dùng chung threat model của [vietword-add-ai-plugin](../vietword-add-ai-plugin/threat-model.md) (AIP-T1..T8); change này bổ sung mục "agent điều khiển nhiều app" vào đó khi review |
| Trạng thái | Draft, chờ Cổng 1. Phải archive trước `vietword-add-ai-plugin` |

## Why

Spec `platform-ai-gateway` hiện bắt mọi lời gọi AI đi qua AI Gateway và mặc định dùng mô hình host trong nước. ADR-0012 đổi hướng: AI là plug-in, người dùng tự đưa khóa API, dùng mô hình trên máy, hoặc cho agent bên ngoài điều khiển app qua MCP. Change `vietword-add-ai-plugin` đã dựa vào hướng mới, nên spec nền tảng phải sửa trước, nếu không hai spec mâu thuẫn nhau. Bảy app còn lại cũng cần một chỗ chung cho cổng MCP thay vì mỗi app tự định nghĩa.

## What Changes

- **Sửa** "Chính sách tổ chức và định tuyến mô hình": AI tắt mặc định; ba nguồn mô hình (BYOK, trên máy, Gateway của tổ chức); chính sách tổ chức đặt trên máy hoặc Gateway.
- Thêm vào `platform-ai-gateway`: kết nối bằng khóa của người dùng; mô hình trên máy; đồng ý, ước tính chi phí, nhật ký; che PII trên máy.
- Thêm capability mới `platform-mcp`: một cổng "VietSoft" cho cả bộ app; an toàn theo mặc định; thay đổi của agent là đề xuất, hành động nhạy cảm cần người xác nhận.
- Giữ nguyên các requirement PII Shield (PLT-SEC-08), nhãn AI (PLT-LEG-20), nội dung là dữ liệu (PLT-SEC-07), hoàn tác (PLT-NFR-52), lọc quyền khi truy hồi (PLT-SEC-09): vẫn đúng khi tổ chức dùng Gateway.
- Ghi rõ: **không** có "Đăng nhập bằng Claude.ai" (chính sách của Anthropic không cho app bên thứ ba dùng gói Free/Pro/Max).

## Capabilities

### New Capabilities

- `platform-mcp`: cổng MCP dùng chung cho 8 app.

### Modified Capabilities

- `platform-ai-gateway`: sửa 1 requirement, thêm 4. Nên đổi tên capability thành `platform-ai` khi archive; BA đề xuất, Tech Lead quyết.

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Crate `vs-ai-client` (hai bộ chuyển đổi, keychain, PII regex, ước tính token, nhật ký); `vs-mcp` gom máy chủ MCP của upstream thành một cổng |
| Upstream | Máy chủ MCP của WordCraft (270+ lệnh) và GridCraft (22 công cụ) dùng lại; thống nhất tên lệnh làm ở lớp `vs-mcp` |
| App | Mọi change AI của từng app (VietCell, VietSlide, VietPDF, VietBrowser, VietMail, VietCalendar, VietNotion) dựa vào change này |
| Pháp lý | Pháp chế trả lời ai là bên chuyển dữ liệu khi người dùng dùng khóa của mình (AI-R3) |
| Tài liệu người dùng | Hướng dẫn tiếng Việt: lấy khóa API, cài Ollama hoặc LM Studio, thêm "VietSoft" vào Claude Desktop |

## Ngoài phạm vi

- Hệ plug-in chạy mã của bên thứ ba (VS-AI-05 §3).
- Hạ tầng AI Gateway của tổ chức (đã có ADR-0005; triển khai khi có tổ chức yêu cầu).
- WebMCP trong VietBrowser (GA, change riêng).

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Mô hình nhỏ trên máy làm sai tác vụ khó, người dùng nghĩ app kém | Khai báo năng lực tối thiểu từng tác vụ; làm mờ tác vụ vượt năng lực; SPK-AI-02 đo chất lượng |
| Lộ khóa API (AI-R2) | Keychain; quét chuỗi giống khóa khi chia sẻ tệp |
| Cổng MCP bị chương trình khác lợi dụng | Tắt mặc định, loopback + mã truy cập, chặn `Origin`, thư mục agent |
| Hai change cùng sửa `platform-ai-gateway` | Change này archive trước; `vietword-add-ai-plugin` chỉ thêm capability `vietword-ai` |
