# Tasks: vietword-add-agent-ready-core

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH; KhoaHLD review phần MCP. **Test-driven (ADR-0013):** task "Test …" làm trước task cài đặt cùng nhóm; test phải đỏ trước khi viết mã. Đánh dấu `[x]` khi xong, kèm link pull request. Số trong ngoặc là số scenario của requirement.

## 1. Chuẩn bị

- [ ] 1.1 Workspace Cargo với `vs-text-vi`, `vw-doc`, `vw-engine`, `vw-agent`; `#![forbid(unsafe_code)]`; kiểm tra phân tầng trong CI
- [ ] 1.2 Đọc cách bản tham khảo giữ `w14:paraId` và XML chưa hiểu; ghi điều học được vào design D1 (không chép mã)
- [ ] 1.3 Thêm 5 tệp vào corpus: báo cáo 80 trang 5 chương, tài liệu có chữ ẩn, tài liệu có bình luận giảng viên, tài liệu có `w14:paraId` trùng, tài liệu đã qua Word sửa
- [ ] 1.4 Nhờ QA (người vận hành Word) ghi kết quả tham chiếu cho scenario "ID giữ qua lưu và mở lại bằng Microsoft Word"

## 2. ID ổn định (WRD-F14.1)

- [ ] 2.1 `vw-doc`: cấp ID khi tạo khối; `vw-docx`: đọc, ghi `w14:paraId` cho đoạn và hàng bảng, xử lý trùng (`id_remapped`) — *một phần: `vw-doc` cấp ID; `vw-docx` đọc/ghi `w14:paraId` cho đoạn, báo ID cấp lại; còn hàng bảng và giữ nguyên XML chưa hiểu*
- [x] 2.2 Giữ ID khi tách và gộp đoạn; proptest: chuỗi sửa ngẫu nhiên không làm hai đoạn trùng ID
- [ ] 2.3 ID cho hình, chú thích cuối trang, bình luận theo bảng D3
- [x] 2.4 Tham số `target` nhận ID trong lệnh của lô; lỗi `stale_id` — *nhánh `feat/ai-plugin`*
- [x] 2.5 Test "Chèn đoạn phía trước không làm đổi ID", "ID đã bị xóa"
- [ ] 2.6 Test "ID giữ qua lưu và mở lại bằng Microsoft Word" theo đặc tả QA ghi ở 1.4

## 3. Đọc gọn và tìm (WRD-F14.2, WRD-F14.3)

- [ ] 3.1 `outline`: tiêu đề, cấp, số chương, trang bắt đầu — *một phần, nhánh `feat/ai-plugin`: tiêu đề, cấp, ID xong; trang lấy từ `vw-layout` (nhánh `feat/vw-layout`), có cả khi không mở cửa sổ; số chương chưa làm*
- [x] 3.2 `read`: định dạng D4, ngân sách ký tự, con trỏ, `stale_cursor`
- [x] 3.3 Test các scenario của WRD-F14.2 (3)
- [x] 3.4 `search` dùng `vs-text-vi::fold`, đoạn trích, phân trang kết quả
- [x] 3.5 Test các scenario của WRD-F14.3 (2)

## 4. Tự mô tả (WRD-F14.4)

- [ ] 4.1 `descriptions/vi.toml`, `descriptions/en.toml` cho 6 công cụ mới và 40 lệnh dùng nhiều nhất — *một phần, nhánh `feat/ai-plugin`: mô tả hai thứ tiếng cho mọi công cụ và mọi lệnh, nằm trong mã thay vì tệp `.toml`*
- [x] 4.2 Viết `docs/agent-guide.vi.md`, `docs/agent-guide.en.md`; nhúng thành tài nguyên MCP — *nhánh `feat/ai-plugin`: đặt ở `crates/vw-agent/src/guide.*.md`*
- [x] 4.3 Lỗi `invalid_params` kèm gợi ý tên gần đúng
- [x] 4.4 Test các scenario của WRD-F14.4 (2) — *nhánh `feat/ai-plugin`*

## 5. Kiểm tra dạng dữ liệu (WRD-F14.5)

- [ ] 5.1 `page_count`, `heading_skip`, `missing_caption`, `toc_stale` — *một phần, nhánh `feat/ai-plugin`: bốn kiểm tra xong; `page_count` lấy từ `vw-layout` cả khi không mở cửa sổ (nhánh `feat/vw-layout`)*
- [ ] 5.2 `overflow` từ hộp bao của layout (trả lời câu [PIC] ở D6) — *một phần, nhánh `feat/ai-plugin`: ảnh rộng hơn lề xong; bảng luôn được dàn vừa lề nên chưa báo tràn*
- [ ] 5.3 `spelling` (số lượng, vị trí) từ bộ kiểm tra chính tả của VietWord
- [ ] 5.4 `template_mismatch` với mẫu FPT (sau WRD-F9.1)
- [ ] 5.5 Test các scenario của WRD-F14.5 (3) — *một phần, nhánh `feat/ai-plugin`: cả ba scenario có test; bảng tràn lề đang thay bằng ảnh tràn lề*

## 6. Đề xuất, lô nguyên tử, nội dung không tin cậy (WRD-F14.6, WRD-F14.7)

- [x] 6.1 `origin = Agent` trong `vw-engine::Session::run`; ghi thay đổi được theo dõi bắt buộc, không đổi trạng thái theo dõi của người dùng
- [x] 6.2 Lô nguyên tử: snapshot, khôi phục khi lỗi, một bước hoàn tác; `not_batchable`
- [ ] 6.3 Chạy thử trên bản sao, so khối theo ID; đo chi phí bản sao 300 trang — *một phần, nhánh `feat/ai-plugin`: chạy thử xong; chưa đo chi phí bản sao 300 trang*
- [x] 6.4 Test các scenario của WRD-F14.6 (3)
- [x] 6.5 Phát hiện chữ ẩn (ẩn, tương phản < 1,5:1, cỡ < 2pt); `hidden_blocks`; `annotations` — *nhánh `feat/ai-plugin`*
- [x] 6.6 Test các scenario của WRD-F14.7 (2); thêm 10 tài liệu injection vào bộ tài liệu chung của AIP-T1 — *nhánh `feat/ai-plugin`: bộ 20 tài liệu ở `crates/vw-mcp/tests/it/injection.rs`*

## 7. Nhật ký, giao diện tạm, MCP

- [x] 7.1 Nhật ký trong bộ nhớ, `word.agent.log` — *nhánh `feat/ai-plugin`*
- [x] 7.2 Pane "Hoạt động của agent" bằng egui có sẵn (tạm, chờ design system của viện) — *nhánh `feat/ai-plugin`*
- [x] 7.3 "Hoàn tác/Chấp nhận mọi thay đổi của phiên agent" — *nhánh `feat/ai-plugin`*
- [x] 7.4 Test các scenario của WRD-F14.8 (2) — *nhánh `feat/ai-plugin`*
- [x] 7.5 `vw-mcp`: máy chủ MCP qua stdio, gốc đọc/ghi bắt buộc, đăng ký các công cụ ở design D3; test hợp đồng JSON cho từng công cụ — *nhánh `feat/ai-plugin`: kèm cổng HTTP trên máy này cho app đang mở*
- [x] 7.6 `vw-cli`: tệp chạy `vietword-cli` với `commands`, `outline`, `check`, `apply` (lô JSON, `--dry-run`, `--out`); test các scenario của WRD-F14.9 (3). Requirement mới, cần BA duyệt — *nhánh `feat/vw-cli`*

## 8. Đo, hiệu năng, tài liệu

- [ ] 8.1 Bộ tác vụ agent chế độ replay với 20 tác vụ (dùng chung danh sách SPK-AI-01); chạy trong CI
- [ ] 8.2 Bộ tác vụ agent với mô hình thật, chạy hằng tuần; ghi tỷ lệ thành công, token, số lần gọi
- [ ] 8.3 Benchmark CI: dàn ý 300 trang, đọc 8.000 ký tự, tìm 300 trang, kiểm tra 80 trang — *một phần, nhánh `feat/ai-plugin`: đo bằng example `ai_speed`, số ở design.md; chưa có CI*
- [ ] 8.4 Đo độ trễ gõ khi agent đang đọc (PLT-NFR-02)
- [ ] 8.5 Chạy ma trận IME cho pane "Hoạt động của agent" (ô lọc nhật ký)
- [x] 8.6 Hướng dẫn người dùng tiếng Việt "Cho AI làm việc với VietWord": bật cổng, chọn thư mục, duyệt thay đổi của agent, hoàn tác cả phiên — *nhánh `feat/ai-plugin`: [huong-dan-ai.md](../../../docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md), mục 5*
- [ ] 8.7 Chạy `openspec validate vietword-add-agent-ready-core --strict`; nhờ BA archive sau Cổng 3
