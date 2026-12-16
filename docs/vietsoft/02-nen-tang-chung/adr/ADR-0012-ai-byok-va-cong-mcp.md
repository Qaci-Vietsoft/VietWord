# ADR-0012: AI dùng mô hình người dùng tự chọn (BYOK, trên máy) và mở cổng MCP cho agent

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | Mọi tính năng AI của 8 app |
| Sửa một phần | [ADR-0005](ADR-0005-ai-gateway-pii-shield.md): AI Gateway không còn là đường duy nhất ở MVP |
| Chi tiết | [Kết nối mô hình AI](../05-ai-ket-noi-mo-hinh.md), [AI-native, agent-ready](../../00-dinh-huong/05-ai-native-va-agent-ready.md) |

## 1. Bối cảnh

ADR-0005 giả định mọi lời gọi AI đi qua AI Gateway của VietSoft, dùng mô hình host trong nước. Gateway này cần hạ tầng GPU và hợp đồng (câu hỏi Q3), mà chưa chắc có trước pilot. Thêm vào đó, định hướng desktop-first (ADR-0011) và yêu cầu mới của PO là cho người dùng tự chọn mô hình: Claude bằng khóa riêng, mô hình miễn phí, hoặc mô hình chạy trên máy.

## 2. Phương án

| Phương án | Đánh giá |
|---|---|
| A. Chỉ AI Gateway (ADR-0005) | Chưa có hạ tầng trước pilot; người dùng không được chọn |
| B. Tích hợp riêng từng nhà cung cấp trong từng app | 8 cách làm khác nhau; mỗi lần nhà cung cấp đổi API là sửa 8 chỗ |
| **C. Một `vs-ai-client` dùng chung, nhiều nhà cung cấp, cộng cổng MCP** | **Chọn** |
| D. Cho người dùng đăng nhập Claude.ai/ChatGPT trong app | **Loại.** Anthropic không cho app bên thứ ba dùng đăng nhập Claude.ai ([nguồn](https://code.claude.com/docs/en/legal-and-compliance)) |

## 3. Quyết định

1. `vs-ai-client` có hai bộ chuyển đổi: **Anthropic Messages API** và **OpenAI-compatible Chat Completions**. Hai bộ này phủ Claude, OpenAI, Gemini, OpenRouter, Ollama, LM Studio, llama.cpp, vLLM. AI Gateway của ADR-0005 sau này là thêm một nhà cung cấp, không phải đường bắt buộc.
2. Yêu cầu đi thẳng từ máy người dùng tới nhà cung cấp. Khóa nằm trong kho khóa hệ điều hành. VietSoft không đứng giữa và không bán lại token.
3. AI **tắt mặc định**. Lần đầu gửi dữ liệu ra ngoài máy phải có đồng ý (AI-F05). Lớp regex của PII Shield chạy trên máy và mặc định bật với nhà cung cấp ngoài máy (AI-F06).
4. Mọi thay đổi của AI đi qua lớp lệnh: hoàn tác được, hiện track changes, gắn nhãn "do AI tạo".
5. Mỗi app mở **cổng MCP**, dùng lại máy chủ MCP của upstream nếu có, gom thành một mục "VietSoft". Agent bên ngoài, kể cả Claude Desktop đăng nhập bằng gói của chính người dùng, điều khiển app qua cổng này. Thiết kế lõi theo 10 nguyên tắc AR-01..AR-10.
6. Tổ chức (trường, công ty) được tắt AI hoặc giới hạn nhà cung cấp bằng cấu hình quản trị (AI-F12).
7. *Bổ sung 17/12/2026.* Để người dùng không phải chép khóa, app có **kết nối một chạm** qua cổng OpenRouter theo chuẩn OAuth PKCE mà cổng này mở cho ứng dụng bên ngoài: người dùng vào tài khoản OpenRouter của họ trên trình duyệt, bấm cho phép, app nhận một khóa của tài khoản đó qua `http://localhost:<cổng>/callback`. Vẫn là BYOK (khóa và chi phí của người dùng, yêu cầu đi thẳng từ máy), không phải đăng nhập Claude.ai hay ChatGPT, nên phương án D vẫn bị loại.
8. *Bổ sung 17/12/2026.* Phía client của cổng AI tổ chức (ADR-0005) có sẵn: khi chính sách đặt cổng, thẻ "Tài khoản tổ chức" cho người dùng đăng nhập bằng tài khoản của trường, công ty và dùng ngay mô hình tổ chức chọn; khóa nằm trên cổng (giống phương án A của QACI Duo). Giao diện cổng phải làm: [giao-dien-cong-ai-to-chuc.md](../giao-dien-cong-ai-to-chuc.md).

## 4. Hệ quả

- MVP có AI mà không cần chờ hạ tầng GPU.
- Chi phí AI chuyển sang người dùng (BYOK), hoặc bằng 0 (mô hình trên máy, hoặc gói AI có sẵn của họ qua MCP).
- PLT-LEG-05 cần pháp chế diễn giải lại cho trường hợp người dùng tự đưa khóa ⚖️ (AI-T2).
- Chất lượng tiếng Việt phụ thuộc mô hình người dùng chọn. App phải gợi ý mô hình phù hợp dựa trên kết quả SPK-AI-02.
- Rủi ro prompt injection tăng khi agent có công cụ; giảm thiểu bằng AR-06, AR-07.

## 5. Cách kiểm chứng

| Spike | Ngưỡng |
|---|---|
| SPK-AI-01 | Có số liệu token và tỷ lệ thành công của 3 cách làm việc với tài liệu |
| SPK-AI-02 | Có danh sách 3–5 mô hình trên máy chạy được trên máy chuẩn, kèm điểm tiếng Việt và license |
| SPK-AI-03 | Claude Desktop điều khiển VietWord (bản fork) qua MCP, định dạng 1 báo cáo theo mẫu FPT, mọi thay đổi hiện track changes |
