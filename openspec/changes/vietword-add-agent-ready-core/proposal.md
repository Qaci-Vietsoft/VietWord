# vietword-add-agent-ready-core

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-agent-ready-core` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo), KhoaHLD review phần MCP |
| Tính năng PRD | **Mã mới, đã thêm vào PRD:** WRD-F14.1–F14.8 (epic E14 Agent-ready), WRD-NFR-07, WRD-NFR-08, WRD-SEC-11, WRD-SEC-12 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Nguyên tắc | AR-01..AR-10 trong [VS-DIR-05](../../../docs/vietsoft/00-dinh-huong/05-ai-native-va-agent-ready.md) §5 |
| Persona | P1 Sinh viên dùng Claude Desktop, Cursor hay mô hình trên máy để định dạng báo cáo; P4 Văn phòng dùng agent soạn văn bản theo mẫu; người dùng gián tiếp: chính agent AI |
| Trục tự chủ | T5 (AI: mô hình nhỏ chạy trên máy làm được việc khi ngữ cảnh gọn); T3 (mọi công cụ agent chạy offline, không qua máy chủ VietSoft) |
| Cần threat model | **Có.** Mở rộng bề mặt mà agent đọc và ghi. Xem [threat-model.md](threat-model.md) |
| Phụ thuộc | Archive **sau** `vietword-add-ai-plugin` (requirement AI-F10 mở cổng) và `platform-update-ai-byok-mcp` (quy ước tên công cụ, mã lỗi chung) |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Requirement "Cổng MCP cho agent bên ngoài (AI-F10)" đã nói agent được vào VietWord bằng cửa nào, ai cho phép, lệnh nào cần người xác nhận. Nó chưa nói agent **làm việc trong tài liệu ra sao** cho rẻ và đúng.

BA đọc máy chủ MCP của WordCraft (`crates/mcp`, `docs/mcp.md`, commit `6bacb8e`, 09/12/2026) làm bản tham khảo ([ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md)): VietWord tự xây lõi nhưng học từ đó. Ngay cả bản tham khảo đã khá agent-ready vẫn còn năm khoảng trống so với AR-01..AR-10, và VietWord phải tránh chúng từ đầu:

| Khoảng trống | Bản tham khảo đang làm | Hệ quả nếu VietWord làm giống |
|---|---|---|
| Không có ID ổn định (AR-02) | `inspect_document` trả danh sách khối theo thứ tự; vị trí tính bằng byte UTF-8 | Agent sửa đoạn 12 thì đoạn 13 thành đoạn 14; lô lệnh thứ hai trúng nhầm chỗ |
| Không có chế độ xem gọn (AR-03) | `get_text` và `inspect_document` trả **cả tài liệu** | Báo cáo 80 trang tốn hàng chục nghìn token cho một câu hỏi về dàn ý; mô hình nhỏ trên máy tràn ngữ cảnh |
| Kiểm tra chưa thành dữ liệu (AR-04) | Muốn biết bảng có tràn lề không phải `render_page` rồi nhìn ảnh | Mỗi lần kiểm tra là một ảnh, đắt và dễ đoán sai |
| Đề xuất chưa bắt buộc (AR-05) | Agent phải tự gọi `review.trackChanges`; lô lệnh lỗi giữa chừng để lại một nửa thay đổi | Người dùng nhận thay đổi không duyệt được, hoặc tài liệu dở dang |
| Nội dung chưa đánh dấu (AR-07) | Chữ ẩn, bình luận trả về như chữ thường | Prompt injection qua tài liệu nhận từ người khác (WRD-SEC-05) |

Ngoài ra, mô tả lệnh và hướng dẫn cho agent chỉ có tiếng Anh (AR-08), và chưa có bộ tác vụ đo tỷ lệ thành công của agent trong CI (AR-10).

VietWord đang xây lõi từ đầu, nên đây là lúc rẻ nhất để làm đúng. ID ổn định và nguồn gốc lệnh (người hay agent) phải có trong mô hình tài liệu và lớp lệnh từ commit đầu tiên; thêm vào sau thì phải sửa lại mọi tính năng.

## What Changes

- **Capability mới `vietword-agent`**: 8 requirement, 20 scenario.
  - WRD-F14.1 ID ổn định cho đoạn, bảng, ô, hình, chú thích, bình luận; giữ qua lưu và mở lại .docx.
  - WRD-F14.2 Dàn ý và đọc theo khoảng, có giới hạn độ dài và con trỏ đọc tiếp.
  - WRD-F14.3 Tìm cho agent, không phân biệt dấu, trả ID khối kèm đoạn trích.
  - WRD-F14.4 Công cụ tự mô tả: schema tham số, mô tả tiếng Việt và tiếng Anh, tài liệu hướng dẫn agent dạng tài nguyên MCP.
  - WRD-F14.5 Kiểm tra tài liệu trả về dạng dữ liệu (số trang, tràn lề, tiêu đề nhảy cấp, hình thiếu chú thích, lỗi chính tả, sai mẫu FPT).
  - WRD-F14.6 Chế độ đề xuất bắt buộc: lô lệnh nguyên tử, chạy thử không ghi, mọi sửa đổi của agent là thay đổi được theo dõi.
  - WRD-F14.7 Nội dung là dữ liệu: đánh dấu chữ ẩn, bình luận, nội dung không tin cậy trong kết quả đọc.
  - WRD-F14.8 Nhật ký hoạt động agent trong app; hoàn tác toàn bộ một phiên agent.
- **Phi chức năng mới:** WRD-NFR-07 (giới hạn kích thước kết quả công cụ), WRD-NFR-08 (bộ tác vụ agent trong CI).
- **Luật viết spec mới** trong `openspec/config.yaml`: mọi tính năng ghi tài liệu từ nay phải nêu lệnh mà agent gọi được, có test qua MCP. Đây là cách giữ "agent-ready" cho các change sau mà không phải nhắc lại.
- **Bổ sung task** cho `vietword-add-core-authoring`: tìm không dấu, sắp xếp bảng, mục lục gọi được qua MCP và có test.
- Số liệu mới, **cần PO và Tech Lead chốt ở Cổng 1**:
  - kết quả một lần gọi công cụ đọc mặc định ≤ 8.000 ký tự, trần cứng 32.000 ký tự;
  - dàn ý tài liệu 300 trang trả về ≤ 500 ms trên máy chuẩn;
  - tỷ lệ thành công bộ tác vụ agent ≥ 85% với mô hình tham chiếu.

## Capabilities

### New Capabilities

- `vietword-agent`: cách agent đọc, tìm, kiểm tra và sửa tài liệu VietWord qua lớp lệnh. Cổng, quyền và xác nhận vẫn ở `vietword-ai` (AI-F10) và `platform-mcp`.

### Modified Capabilities

Không có. Change không sửa requirement đang có; nó thêm phần "bên trong cổng".

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | ID ổn định trong `vw-doc`; nguồn gốc lệnh, lô nguyên tử, chạy thử trong `vw-engine`; dàn ý, đọc, tìm, kiểm tra, nhật ký trong `vw-agent`; công cụ MCP trong `vw-mcp`. Tìm không dấu dùng `vs-text-vi::fold` (ADR-0013 §4) |
| App khác của VietSoft | ID ổn định, đọc theo khoảng, lô nguyên tử là mẫu cho VietCell, VietSlide, VietPDF (AR-09) |
| Định dạng tệp | ID đoạn ghi vào `w14:paraId`, thuộc tính Word cũng dùng, nên Word đọc và giữ được. Không thêm phần XML riêng của VietSoft |
| Kiểm thử | Test hợp đồng cho từng công cụ; bộ tác vụ agent (WRD-NFR-08) chạy với mô hình giả lập trong CI, mô hình thật chạy hằng tuần |
| Giao diện | Pane "Hoạt động của agent" tạm bằng egui; chờ design system của viện |
| Tài liệu | `docs/agent-guide.vi.md`, `docs/agent-guide.en.md` (cũng là tài nguyên MCP); hướng dẫn người dùng "Cho AI làm việc với VietWord" |

## Ngoài phạm vi

- Cổng MCP, thư mục cho phép, hộp thoại xác nhận lệnh nhạy cảm: đã có ở AI-F10 và `platform-mcp`.
- Trợ lý AI trong app (bảng bên phải, BYOK): `vietword-add-ai-plugin`.
- WebMCP và bản web: GA theo ADR-0011.
- Agent điều khiển nhiều app cùng lúc (VietCell → VietWord): `platform-mcp`, làm sau khi VietCell có công cụ tương tự.
- Kiểm tra thể thức NĐ 30 đầy đủ (WRD-F9.2, WRD-F12.4). Change này chỉ trả các lỗi mà bộ kiểm tra đã có phát hiện.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| ID ổn định lệch khi tài liệu được Word sửa rồi mở lại (Word sinh lại `w14:paraId` khi trùng) | Scenario khứ hồi qua Word; khi ID trong tệp trùng, VietWord cấp ID mới và báo `id_remapped` cho agent |
| Mô tả tiếng Việt cho mọi lệnh tốn công khi số lệnh tăng | Viết mô tả cùng lúc với lệnh (luật mới trong config.yaml); ưu tiên 40 lệnh agent dùng nhiều nhất |
| Bộ tác vụ chạy mô hình thật tốn tiền và kết quả dao động | CI dùng bản ghi phản hồi (replay) và mô hình giả lập; chạy mô hình thật hằng tuần, mỗi tác vụ 3 lần, lấy trung vị |
| Lệnh không chạy được trong lô (mở hộp thoại) | Mỗi lệnh khai báo `batchable`; lệnh không hỗ trợ bị từ chối với `not_batchable` |
| Phiên bản giao thức MCP thay đổi | `vw-agent` chỉ phụ thuộc lớp lệnh và mô hình tài liệu; khung giao thức nằm riêng ở `vw-mcp` |
