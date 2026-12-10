# Tasks: platform-update-ai-byok-mcp

> Mỗi task nhỏ hơn 1 ngày công. PIC: KhoaHLD. Đánh dấu `[x]` khi xong, kèm link pull request.

## 1. `vs-ai-client`

- [ ] 1.1 Bộ chuyển đổi Anthropic Messages (stream, tool use)
- [ ] 1.2 Bộ chuyển đổi OpenAI-compatible; test với Ollama, LM Studio, OpenRouter
- [ ] 1.3 Lưu khóa trong keychain, hiển thị 4 ký tự cuối; test các scenario "Nhập khóa Claude", "Khóa sai", "Khóa không lộ ra tệp"
- [ ] 1.4 Dò mô hình trên máy và khai báo năng lực tác vụ; test các scenario của AI-F03 (3)
- [ ] 1.5 Hộp thoại đồng ý, ước tính token, trần chi phí; test "Lần đầu gửi ra ngoài máy", "Chạm trần chi phí"
- [ ] 1.6 Nhật ký AI trên máy, nút xóa; test "Xóa nhật ký"
- [ ] 1.7 Che PII trên máy kèm proptest các dạng số; test các scenario của AI-F06 (2)
- [ ] 1.8 Đọc chính sách tổ chức; test "Tổ chức tắt AI", "Chỉ cho mô hình trên máy", "Chưa kết nối mô hình nào"

## 2. `vs-mcp`

- [ ] 2.1 Tiến trình stdio, kết nối kênh loopback của từng app
- [ ] 2.2 Bảng ánh xạ tên công cụ cho VietWord, VietCell
- [ ] 2.3 Bảng ánh xạ cho VietSlide, VietPDF (Beta: Mail, Calendar, Notion, Browser)
- [ ] 2.4 Mã lỗi chung; test "Ứng dụng chưa mở"
- [ ] 2.5 Tắt mặc định, chặn `Origin`, thư mục agent; test các scenario của "Cổng MCP an toàn theo mặc định" (3)
- [ ] 2.6 Cờ lệnh nhạy cảm, giới hạn lô; test các scenario "Agent đòi gửi thư", "Agent chạy vòng lặp"
- [ ] 2.7 Test "Agent liệt kê công cụ", "Chuyển số liệu giữa hai ứng dụng", "Agent sửa tài liệu"

## 3. Đánh giá

- [ ] 3.1 Bộ tác vụ agent trong CI (AR-10), đo tỷ lệ thành công và số token (SPK-AI-01)
- [ ] 3.2 Đo chất lượng mô hình trên máy với 20 tác vụ tiếng Việt (SPK-AI-02)

## 4. Tài liệu

- [ ] 4.1 Tài liệu cho agent `docs/agent/<app>.vi.md`, `.en.md` cho Word, Cell
- [ ] 4.2 Hướng dẫn người dùng: lấy khóa API, cài Ollama/LM Studio, thêm "VietSoft" vào Claude Desktop
