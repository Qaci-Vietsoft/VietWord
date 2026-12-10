# ADR-0005: Một AI Gateway dùng chung, có PII Shield, mặc định dùng mô hình host trong nước

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất**, được sửa một phần bởi [ADR-0012](ADR-0012-ai-byok-va-cong-mcp.md) (07/12/2026): gateway trở thành một nhà cung cấp tùy chọn, không còn bắt buộc ở MVP; lớp regex của PII Shield chạy trên máy. Kế thừa thiết kế PII Shield trong cột Technical của VietNotion (anhpt140) |
| Ngày | 07/12/2026 |
| Phạm vi | Mọi tính năng AI của 8 app |

## 1. Bối cảnh

Mọi app đều có tính năng AI (tóm tắt, soạn thảo, dịch, hỏi đáp, agent). Nếu mỗi app tự gọi mô hình, sẽ có 8 cách xử lý dữ liệu cá nhân, 8 cách tính hạn mức và không ai kiểm soát được việc dữ liệu ra nước ngoài (PLT-LEG-05). Luật AI 134/2025 yêu cầu minh bạch, gắn nhãn.

## 2. Phương án

| Phương án | Mô tả | Đánh giá |
|---|---|---|
| A. Mỗi app tự gọi mô hình | Đơn giản lúc đầu | Không kiểm soát được tuân thủ; loại |
| **B. AI Gateway dùng chung** | Mọi lời gọi qua một dịch vụ: xác thực, chính sách, PII Shield, định tuyến mô hình, RAG, nhật ký, hạn mức | **Chọn** |
| C. Chỉ AI chạy trên máy | Riêng tư tối đa | Máy sinh viên không đủ sức cho mô hình lớn; dùng bổ sung cho tác vụ nhỏ |

## 3. Quyết định

**B**, với các thành phần:

| Thành phần | Chức năng |
|---|---|
| Policy engine | Kiểm tra tổ chức có bật AI không, tính năng nào được dùng, dữ liệu có được ra nước ngoài không, người dùng có phải trẻ em không |
| **PII Shield** | (1) Chuẩn hóa văn bản (NFC, bỏ dấu để dò, số đọc bằng chữ → chữ số, ghép số bị tách); (2) nhận diện bằng regex + bộ nhận diện riêng cho Việt Nam (CCCD 12 số, mã số thuế, mã BHXH, số điện thoại, biển số xe, số tài khoản ngân hàng, email), kết hợp Presidio; (3) mô hình nhỏ chạy tại chỗ để bắt tên riêng, địa chỉ viết biến thể; (4) thay bằng placeholder nhất quán theo phiên, vault trong bộ nhớ, khôi phục ở đầu ra |
| Model router | Mặc định mô hình host trong nước; mô hình nước ngoài chỉ khi tổ chức bật và có hồ sơ đánh giá chuyển dữ liệu |
| RAG service | Hybrid search (Tantivy BM25 + vector Qdrant, gộp RRF) dùng chung cho Notion, Mail, PDF; lọc ACL trước khi truy hồi |
| Labeler | Trả kèm metadata "do AI tạo" để app gắn nhãn (PLT-LEG-20) |
| Audit & quota | Nhật ký không lưu nội dung quá thời hạn; hạn mức theo người dùng, tổ chức |

## 4. Hệ quả

- Một đội nhỏ (KhoaHLD, anhpt140 + Tech Lead) sở hữu gateway, các app chỉ dùng `vs-ai-client`.
- Đo lường chất lượng PII Shield là bắt buộc (đúng hướng anhpt140 đã đề xuất): so sánh Presidio thuần, LLM zero-shot và PII Shield trên bộ dữ liệu tiếng Việt; chỉ số: tỷ lệ lộ PII khôi phục được, chất lượng tóm tắt/dịch sau khi che, độ trễ.
- Rủi ro: gateway thành điểm nghẽn. Giảm thiểu: stream, cache, mở rộng ngang.

## 5. Chỉ số chấp nhận cho PII Shield (đề xuất)

| Chỉ số | Ngưỡng MVP |
|---|---|
| Recall với CCCD, SĐT, email, MST, số tài khoản | ≥ 99% |
| Recall với họ tên, địa chỉ | ≥ 90% |
| Chất lượng tóm tắt sau khi che (đánh giá bởi người, thang 1–5) | Giảm ≤ 0,3 điểm so với không che |
| Độ trễ thêm | ≤ 300 ms p95 |
