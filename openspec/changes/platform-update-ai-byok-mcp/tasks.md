# Tasks: platform-update-ai-byok-mcp

> Mỗi task nhỏ hơn 1 ngày công. PIC: KhoaHLD. Đánh dấu `[x]` khi xong, kèm link pull request.

## 1. `vs-ai-client`

- [ ] 1.1 Bộ chuyển đổi Anthropic Messages (stream, tool use) — *một phần, nhánh `feat/ai-plugin`: stream xong; tool use chưa cần vì trợ lý không gọi công cụ*
- [ ] 1.2 Bộ chuyển đổi OpenAI-compatible; test với Ollama, LM Studio, OpenRouter — *một phần, nhánh `feat/ai-plugin`: thử thật với Ollama (giao thức riêng của nó); LM Studio, OpenRouter và nhà cung cấp trả tiền mới thử với máy chủ giả lập*
- [x] 1.3 Lưu khóa trong keychain, hiển thị 4 ký tự cuối; test các scenario "Nhập khóa Claude", "Khóa sai", "Khóa không lộ ra tệp" — *nhánh `feat/ai-plugin`*
- [x] 1.4 Dò mô hình trên máy và khai báo năng lực tác vụ; test các scenario của AI-F03 (3) — *nhánh `feat/ai-plugin`*
- [x] 1.5 Hộp thoại đồng ý, ước tính token, trần chi phí; test "Lần đầu gửi ra ngoài máy", "Chạm trần chi phí" — *nhánh `feat/ai-plugin`*
- [x] 1.6 Nhật ký AI trên máy, nút xóa; test "Xóa nhật ký" — *nhánh `feat/ai-plugin`*
- [x] 1.7 Che PII trên máy kèm proptest các dạng số; test các scenario của AI-F06 (2) — *nhánh `feat/ai-plugin`*
- [x] 1.8 Đọc chính sách tổ chức; test "Tổ chức tắt AI", "Chỉ cho mô hình trên máy", "Chưa kết nối mô hình nào" — *nhánh `feat/ai-plugin`*
- [x] 1.9 Danh sách tài khoản AI: chọn nhà cung cấp, mở trang lấy khóa, nhận ra khóa dán nhầm, nhớ nhiều tài khoản và chuyển qua lại; test các scenario của "Danh sách tài khoản AI" (4) — *nhánh `feat/ai-accounts`*
- [x] 1.10 Kết nối một chạm qua cổng nhiều mô hình (OAuth PKCE, nhận khóa qua `localhost`), nút Dùng Claude/ChatGPT/Gemini; test các scenario của "Kết nối một chạm" (3). Requirement mới, cần BA duyệt
- [x] 1.11 Nút "Thêm vào Claude Desktop", "Thêm vào Cursor" trong mục Agent bên ngoài; test các scenario của "Thêm VietSoft vào ứng dụng AI bằng một nút" (3). Requirement mới, cần BA duyệt
- [x] 1.12 Thẻ "Tài khoản tổ chức": cổng AI của tổ chức trong chính sách, đăng nhập qua trình duyệt, tự chọn mô hình mặc định; test các scenario của "Đăng nhập tài khoản tổ chức" (3). Requirement mới, cần BA duyệt; phía cổng (ADR-0005) do đội nền tảng làm

- [x] 1.13 Thẻ "Claude Code trên máy": tìm chương trình, kiểm tra đăng nhập, gọi không tương tác trong thư mục tạm rỗng, nút Đăng nhập mở luồng của Anthropic; test các scenario của "Dùng Claude Code đã đăng nhập trên máy" (5). Requirement mới, cần BA duyệt; trước khi phát hành, VietSoft cần chấp nhận Commercial Terms của Anthropic (điều kiện của mục "Can customers offer Claude Code in their products?") — *nhánh `feat/claude-code-cli`*
- [x] 1.14 Thẻ "Gói ChatGPT của bạn" theo luồng ChatGPT plan usage của OpenAI (OAuth PKCE, `ext_agent_host_id`, tự gia hạn phiên, Responses API có stream); test các scenario của "Dùng gói ChatGPT của người dùng" (5). Requirement mới, cần BA duyệt; trước khi phát hành, VietSoft cần OpenAI xác nhận (VietWord chưa có giấy phép mã nguồn mở nên thuộc nhóm phải điền form). Gemini CLI không làm: điều khoản của Google cấm ứng dụng khác dùng đăng nhập Google của Gemini CLI, và cách đăng nhập này đã ngừng từ 18/06/2026
- [x] 1.15 Hộp thoại "Cấu hình Trợ lý AI" chung với VietSlide: dòng ChatGPT, Claude Code kèm trạng thái và một nút, Tùy chọn khác (Google Gemini, OpenAI, Ollama, nâng cao), Kiểm tra kết nối, Hủy/Lưu cấu hình; thẻ "Kết nối AI một chạm" và "AI đã kết nối" trên ngăn trợ lý; test các scenario của "Cấu hình Trợ lý AI chung cho các ứng dụng VietSoft" (7). Requirement mới, cần BA duyệt
- [x] 1.16 Nút "Gỡ" trên dòng Claude Code đã dùng, và "Gỡ khỏi Claude Desktop", "Gỡ khỏi Cursor" trong Agent bên ngoài; test "Gỡ Claude Code khỏi danh sách tài khoản", "Gỡ VietSoft khỏi Claude Desktop". Phần gỡ là bổ sung, cần BA duyệt

## 2. `vs-mcp`

- [x] 2.1 Tiến trình stdio, kết nối kênh loopback của từng app — *nhánh `feat/ai-plugin`: crate `vw-mcp`, tệp chạy `vietsoft-mcp`*
- [ ] 2.2 Bảng ánh xạ tên công cụ cho VietWord, VietCell — *một phần, nhánh `feat/ai-plugin`: VietWord xong; VietCell chưa có app*
- [ ] 2.3 Bảng ánh xạ cho VietSlide, VietPDF (Beta: Mail, Calendar, Notion, Browser)
- [x] 2.4 Mã lỗi chung; test "Ứng dụng chưa mở" — *nhánh `feat/ai-plugin`*
- [x] 2.5 Tắt mặc định, chặn `Origin`, thư mục agent; test các scenario của "Cổng MCP an toàn theo mặc định" (3) — *nhánh `feat/ai-plugin`*
- [ ] 2.6 Cờ lệnh nhạy cảm, giới hạn lô; test các scenario "Agent đòi gửi thư", "Agent chạy vòng lặp" — *một phần, nhánh `feat/ai-plugin`: giới hạn lô xong; "Agent đòi gửi thư" chờ VietMail*
- [ ] 2.7 Test "Agent liệt kê công cụ", "Chuyển số liệu giữa hai ứng dụng", "Agent sửa tài liệu" — *một phần, nhánh `feat/ai-plugin`: "Agent liệt kê công cụ", "Agent sửa tài liệu" xong; "Chuyển số liệu giữa hai ứng dụng" chờ VietCell*

## 3. Đánh giá

- [ ] 3.1 Bộ tác vụ agent trong CI (AR-10), đo tỷ lệ thành công và số token (SPK-AI-01)
- [ ] 3.2 Đo chất lượng mô hình trên máy với 20 tác vụ tiếng Việt (SPK-AI-02)

## 4. Tài liệu

- [ ] 4.1 Tài liệu cho agent `docs/agent/<app>.vi.md`, `.en.md` cho Word, Cell — *một phần, nhánh `feat/ai-plugin`: cho VietWord, ở `crates/vw-agent/src/guide.vi.md` và `guide.en.md`, nhúng thành tài nguyên MCP*
- [x] 4.2 Hướng dẫn người dùng: lấy khóa API, cài Ollama/LM Studio, thêm "VietSoft" vào Claude Desktop — *nhánh `feat/ai-plugin`: [huong-dan-ai.md](../../../docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md); viết chung cho mọi ứng dụng có MCP*
