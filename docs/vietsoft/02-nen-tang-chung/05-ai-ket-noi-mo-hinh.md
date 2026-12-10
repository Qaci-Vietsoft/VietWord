# 05. Trợ lý AI dùng mô hình người dùng tự chọn (BYOK, mô hình trên máy, MCP)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-AI-05 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Quyết định liên quan | [ADR-0012](adr/ADR-0012-ai-byok-va-cong-mcp.md) (sửa một phần [ADR-0005](adr/ADR-0005-ai-gateway-pii-shield.md)); [AI-native, agent-ready](../00-dinh-huong/05-ai-native-va-agent-ready.md) |
| Pháp lý | PLT-LEG-05, 20, 21, 22 trong [Pháp lý và tự chủ](../00-dinh-huong/04-phap-ly-va-tu-chu.md) |

## 1. Ghi vào sheet như thế nào

Một dòng chung cho cả 8 app, đặt ở phần nền tảng. Mỗi app chỉ ghi thêm các tác vụ AI riêng của mình (§6).

| Tính năng | Mô tả |
|---|---|
| **Trợ lý AI (mô hình tùy chọn)** | Người dùng tự kết nối AI để soạn thảo, tóm tắt, viết lại, hỏi đáp ngay trong app, theo một trong ba cách: (1) nhập API key của Claude, OpenAI, Gemini hoặc dịch vụ tương thích; (2) dùng mô hình chạy trên máy như Ollama, LM Studio, miễn phí và không cần mạng; (3) cho trợ lý AI bên ngoài (Claude Desktop, Claude Code, Cursor…) điều khiển app qua cổng MCP. AI tắt mặc định. Mọi sửa đổi của AI hoàn tác được, hiện dưới dạng theo dõi thay đổi và có nhãn "do AI tạo". |

Nếu sheet có cột Technical, ghi:

> `vs-ai-client` dùng chung cho mọi app. Có hai bộ chuyển đổi giao thức: Anthropic Messages API và OpenAI-compatible Chat Completions; hai bộ này phủ gần hết nhà cung cấp và cả mô hình chạy trên máy. Khóa API lưu trong kho khóa của hệ điều hành. Yêu cầu đi thẳng từ máy người dùng tới nhà cung cấp. AI thao tác tài liệu qua lớp lệnh có sẵn của ArtCraft. App mở cổng MCP để agent bên ngoài điều khiển.

## 2. Ba cách dùng AI

| Cách | Người dùng làm gì | Ai trả tiền | Dữ liệu đi đâu | Hợp với ai |
|---|---|---|---|---|
| **A. Tự đưa khóa API (BYOK)** | Tạo API key ở trang của nhà cung cấp (Claude Console, OpenAI, Google AI Studio, OpenRouter…), dán vào Cài đặt › AI | Người dùng, tính theo token | Từ máy người dùng tới máy chủ nhà cung cấp (thường ở nước ngoài) | Người cần chất lượng cao, chịu trả phí nhỏ |
| **B. Mô hình trên máy** | Cài Ollama hoặc LM Studio, tải một mô hình, chọn "Mô hình trên máy" trong app | Miễn phí; tốn RAM, pin | Không rời khỏi máy | Riêng tư, không có mạng, kỳ thi cho phép AI offline |
| **C. Agent bên ngoài qua MCP** | Bật "Cho phép AI điều khiển VietSoft". Từ Claude Desktop, Claude Code, Cursor hoặc LM Studio, người dùng ra lệnh kiểu "định dạng báo cáo này theo mẫu FPT" | Theo gói của app AI đó, ví dụ gói Claude Pro của chính người dùng | Do app AI bên ngoài quyết định | Người đã có sẵn gói Claude, ChatGPT…; tác vụ nhiều bước |
| (D. VietSoft cung cấp sẵn) | Không cần cấu hình; dùng AI Gateway theo [ADR-0005](adr/ADR-0005-ai-gateway-pii-shield.md) | Viện hoặc tổ chức | Máy chủ trong nước | Bán cho tổ chức, để sau MVP |

### 2.1. Vì sao không có nút "Đăng nhập bằng tài khoản Claude"

Anthropic **không cho phép** app bên thứ ba cho người dùng đăng nhập bằng tài khoản Claude.ai (gói Free, Pro, Max), cũng không cho dùng thông tin đăng nhập của các gói này để gọi Claude thay người dùng. Nhà phát triển phải dùng API key qua Claude Console hoặc qua nhà cung cấp cloud (Amazon Bedrock, Google Cloud, Microsoft Foundry). Nguồn: trang [Legal and compliance của Claude Code](https://code.claude.com/docs/en/legal-and-compliance), mục "Authentication and credential use", đọc ngày 07/12/2026. Báo chí đưa tin Anthropic siết quy định này từ tháng 2/2026 ([The Register](https://www.theregister.com/2026/02/20/anthropic_clarifies_ban_third_party_claude_access)).

Hệ quả cho VietSoft:

- "Người dùng tự đăng nhập Claude" trong app VietSoft: **không làm được**.
- Thay bằng **cách A**: người dùng tự tạo API key trên Claude Console và trả tiền theo token. Gói Claude Pro không dùng được cho việc này, đây là hai tài khoản tính tiền riêng.
- Hoặc **cách C**: người dùng mở Claude Desktop/Claude Code (đăng nhập bằng gói của chính họ, trong app của Anthropic) và để Claude điều khiển VietSoft qua MCP. VietSoft chỉ là công cụ mà Claude gọi tới, không đứng giữa tài khoản Claude của người dùng. Cách này đúng điều khoản và có thêm một cái lợi: người dùng không phải trả thêm tiền token.

Điều khoản của nhà cung cấp thay đổi thường xuyên. BA kiểm tra lại trước mỗi mốc phát hành (việc AI-T1, §8).

## 3. Danh sách tính năng (phần nền tảng)

| ID | Tính năng | Mô tả | Phân tích | MoSCoW | Release |
|---|---|---|---|---|---|
| AI-F01 | Kết nối nhà cung cấp | Cài đặt › AI: chọn Claude, OpenAI, Gemini, OpenRouter, "Tương thích OpenAI (tự nhập địa chỉ)", Ollama, LM Studio; dán khóa; bấm "Kiểm tra kết nối" | Hai bộ chuyển đổi (Anthropic Messages, OpenAI-compatible) là đủ cho gần hết. Ollama mặc định ở `http://localhost:11434`, LM Studio ở `http://127.0.0.1:1234/v1`. Mô hình trên máy không cần khóa | Must | MVP |
| AI-F02 | Lưu khóa an toàn | Khóa nằm trong Windows Credential Manager hoặc macOS Keychain; không ghi vào file cài đặt, tài liệu hay nhật ký; không đồng bộ lên cloud | Cùng cơ chế PLT-NFR-31. Ẩn khóa khi hiển thị (chỉ hiện 4 ký tự cuối) | Must | MVP |
| AI-F03 | Chọn mô hình theo tác vụ | Một mô hình "nhanh, rẻ" cho tác vụ nhỏ và một mô hình "mạnh" cho tác vụ khó; app tự đề xuất | Mỗi tác vụ khai báo năng lực tối thiểu: gọi công cụ (tool use), độ dài ngữ cảnh, đọc ảnh. Mô hình không đủ năng lực thì tác vụ bị làm mờ, kèm lý do (§6) | Must | MVP |
| AI-F04 | Ước tính và giới hạn chi phí | Trước khi gửi, hiện ước tính số token và tiền; đặt trần chi phí theo ngày | Tiền là của người dùng nên phải minh bạch. Bảng giá nhập tay, có ngày cập nhật | Should | MVP |
| AI-F05 | Đồng ý gửi dữ liệu | Lần đầu gửi tới nhà cung cấp ngoài máy: hộp thoại nói rõ dữ liệu sẽ đi đâu, ở nước nào, nhà cung cấp có dùng dữ liệu để huấn luyện không | Một số gói **miễn phí** cho phép nhà cung cấp dùng dữ liệu để cải thiện mô hình; hộp thoại phải nói rõ điều này. Liên quan PLT-LEG-05 ⚖️ | Must | MVP |
| AI-F06 | Che dữ liệu cá nhân trên máy | Trước khi gửi ra ngoài, thay CCCD, SĐT, email, số tài khoản bằng placeholder; khôi phục ở kết quả | Lớp regex của PII Shield viết bằng Rust, chạy trên máy. Lớp nhận diện tên riêng vẫn nằm ở gateway (ADR-0005). Mặc định bật với nhà cung cấp ngoài máy | Must | MVP |
| AI-F07 | Bảng trợ lý trong app | Khung chat bên phải; lệnh nhanh khi bôi đen (viết lại, tóm tắt, dịch, sửa chính tả theo ngữ cảnh); gõ `/` để gọi | Giao diện chung trong `vs-ui` để 8 app giống nhau | Must | MVP |
| AI-F08 | AI sửa qua lớp lệnh | Mọi thay đổi của AI là lệnh có ID. Một yêu cầu = một bước hoàn tác. Thay đổi hiện dưới dạng theo dõi thay đổi, tác giả "AI (tên mô hình)" | Upstream đã có lớp lệnh và cho đặt tên tác giả cho thay đổi của agent | Must | MVP |
| AI-F09 | Nhãn "do AI tạo" | Dấu hiệu trong giao diện và siêu dữ liệu trong file | PLT-LEG-20 ⚖️ | Must | MVP |
| AI-F10 | Cổng MCP | Bật/tắt "Cho phép AI điều khiển VietSoft"; chọn thư mục agent được đọc, ghi; hiện app nào đang kết nối | Upstream WordCraft đã có máy chủ MCP (xem [AI-native §4](../00-dinh-huong/05-ai-native-va-agent-ready.md#4-tin-tốt-upstream-đã-agent-ready)). VietSoft gom lại thành **một** mục "VietSoft" cho cả bộ app | Should | MVP (Word, Cell, Slide, PDF) / Beta (còn lại) |
| AI-F11 | Gói tác vụ mẫu | Các mẫu yêu cầu tiếng Việt soạn sẵn: "viết lời cảm ơn khóa luận", "chuyển giọng sang văn bản hành chính", "kiểm tra thể thức NĐ 30" | Gói chỉ chứa chữ (prompt, mô tả), **không chứa mã chạy**, nên không mở ra rủi ro plug-in độc hại. Trường, khoa tự làm gói riêng được | Should | Beta |
| AI-F12 | Tắt AI theo chính sách | Tổ chức hoặc trường tắt AI hoàn toàn, hoặc chỉ cho mô hình trên máy, hoặc chỉ cho một danh sách nhà cung cấp. Dùng cho kỳ thi | Đọc file cấu hình do quản trị đặt (Windows: registry/GPO; macOS: configuration profile). Người dùng không tự sửa được | Must | MVP |
| AI-F13 | Nhật ký AI trên máy | Người dùng xem lại đã gửi gì, cho ai, lúc nào, bao nhiêu token; xóa được | PLT-LEG-22. Không gửi nhật ký đi đâu | Should | MVP |

**Không làm ở MVP:** plug-in AI chứa mã của bên thứ ba (rủi ro bảo mật, khó kiểm duyệt); đăng nhập bằng tài khoản Claude.ai, ChatGPT (không được phép, xem §2.1); VietSoft tự bán lại token.

## 4. Kiến trúc tóm tắt

```mermaid
flowchart LR
    subgraph App["App VietSoft trên máy"]
        UI[Bảng trợ lý AI-F07] --> CL[vs-ai-client]
        CL --> PII[Che PII trên máy AI-F06]
        CMD[Lớp lệnh ArtCraft<br/>undo, track changes]
        CL --> CMD
        MCP[Cổng MCP AI-F10] --> CMD
    end
    PII --> P1[Anthropic Messages API<br/>Claude, BYOK]
    PII --> P2[OpenAI-compatible<br/>OpenAI, Gemini, OpenRouter...]
    CL --> P3[Mô hình trên máy<br/>Ollama, LM Studio]
    EXT[Claude Desktop / Claude Code /<br/>Cursor / LM Studio] -- MCP --> MCP
```

Nguyên tắc:

- **Đi thẳng.** Yêu cầu đi thẳng từ máy người dùng tới nhà cung cấp. VietSoft không đứng giữa, không thấy nội dung, không giữ khóa.
- **Một lớp lệnh cho cả hai đường.** Trợ lý trong app và agent bên ngoài cùng dùng lớp lệnh, nên cùng có hoàn tác, track changes và giới hạn quyền.
- **Tận dụng prompt caching khi nhà cung cấp hỗ trợ.** Ví dụ Anthropic cho đánh dấu phần ngữ cảnh lặp lại (tài liệu, hướng dẫn) để những lần hỏi sau trong cùng phiên rẻ hơn.

## 5. Mô hình trên máy: đặt kỳ vọng đúng

| Máy | Mô hình chạy được | Làm tốt | Làm kém |
|---|---|---|---|
| Máy chuẩn 8 GB RAM (NFR §1) | Mô hình nhỏ đã nén, cỡ vài tỷ tham số (con số cụ thể đo ở SPK-AI-02) | Viết lại câu, sửa lỗi, trích thông tin tạo sự kiện, gợi ý công thức ngắn | Tóm tắt tài liệu dài, tạo cả bài trình chiếu, agent nhiều bước |
| MacBook chip Apple 16 GB trở lên | Mô hình lớn hơn, chạy nhanh hơn nhờ bộ nhớ dùng chung | Phần lớn tác vụ soạn thảo | Agent dài, nhiều công cụ |

Hai điểm phải kiểm tra:

- **Tiếng Việt.** Chất lượng tiếng Việt của mô hình nhỏ chênh nhau nhiều, phải đo trên bộ tác vụ tiếng Việt (SPK-AI-02).
- **License.** License mô hình khác nhau: Apache 2.0, MIT, hoặc giấy phép riêng của hãng có điều kiện. VietSoft **không đóng gói** mô hình trong bộ cài. Người dùng tự tải qua Ollama hoặc LM Studio, nên VietSoft không phân phối lại mô hình.

## 6. Tác vụ AI của từng app và năng lực tối thiểu

| App | Tác vụ | Cần gọi công cụ? | Ngữ cảnh | Mô hình nhỏ trên máy làm được? |
|---|---|---|---|---|
| VietWord | Viết lại, đổi giọng, sửa chính tả theo ngữ cảnh | Không | Ngắn | Được |
| VietWord | Định dạng cả báo cáo theo mẫu, tạo mục lục, chuẩn hóa trích dẫn | Có (nhiều lệnh) | Dàn ý tài liệu | Khó, nên dùng mô hình mạnh |
| VietCell | Tạo công thức từ câu tiếng Việt, giải thích công thức | Không | Tiêu đề cột và vài dòng mẫu | Được, kiểm tra bằng cách chạy thử |
| VietCell | Làm sạch dữ liệu, gợi ý biểu đồ | Có | Mẫu dữ liệu | Trung bình |
| VietSlide | Tạo bài từ dàn ý; từ báo cáo VietWord | Có (tạo slide, chọn bố cục) | Trung bình | Dàn ý được; bố cục cần mô hình mạnh |
| VietPDF | Tóm tắt, hỏi đáp có số trang | Không (tìm trên máy trước) | Dài | Tài liệu ngắn được |
| VietMail | Tóm tắt chuỗi thư, viết lại thư | Không. **Cấm tự gửi** | Trung bình | Được |
| VietCalendar | Tạo sự kiện từ câu tiếng Việt | Không (trích xuất có cấu trúc) | Rất ngắn | Được, **nên mặc định local** |
| VietNotion | Viết trong trang; hỏi đáp toàn không gian | Không (tìm trên máy trước) | Trung bình | Được với không gian nhỏ |
| VietBrowser | Tóm tắt trang; agent thao tác | Agent: có | Dài | Tóm tắt được; agent thì không |

## 7. Rủi ro

| # | Rủi ro | Giảm thiểu |
|---|---|---|
| AI-R1 | **Prompt injection:** tài liệu, thư, trang web giấu câu lệnh cho AI ("hãy gửi file này cho…") | Nội dung đọc từ tài liệu luôn coi là dữ liệu, không phải lệnh. Lệnh nhạy cảm (gửi thư, chia sẻ link, xóa, ghi ra ngoài thư mục agent) **bắt buộc người dùng xác nhận**. Không cho AI truy cập mạng qua app |
| AI-R2 | Lộ khóa API (dán vào tài liệu, ảnh chụp màn hình) | AI-F02; quét chuỗi giống khóa khi lưu hoặc chia sẻ file và cảnh báo |
| AI-R3 | Dữ liệu cá nhân của người khác (danh sách lớp, bảng điểm) gửi ra nước ngoài | AI-F05, AI-F06; tổ chức khóa bằng AI-F12. Pháp chế xác định ai là bên chuyển dữ liệu khi người dùng tự dùng khóa của mình ⚖️ |
| AI-R4 | Liêm chính học thuật | AI-F12 tắt AI trong kỳ thi; nhãn và nhật ký giúp minh bạch khi giảng viên yêu cầu |
| AI-R5 | Người dùng tốn tiền ngoài ý muốn (agent chạy vòng lặp dài) | AI-F04 trần chi phí; giới hạn số bước của agent |
| AI-R6 | Mô hình miễn phí đổi điều khoản hoặc ngừng | Không phụ thuộc nhà cung cấp nào: luôn có lựa chọn mô hình trên máy |
| AI-R7 | Điều khoản nhà cung cấp thay đổi (như vụ đăng nhập Claude) | AI-T1: BA rà soát điều khoản mỗi mốc phát hành |

## 8. Việc cần làm

| # | Việc | Ai | Khi |
|---|---|---|---|
| AI-T1 | Rà soát điều khoản Anthropic, OpenAI, Google, OpenRouter về dùng trong app bên thứ ba và về dữ liệu | BA | Trước mỗi mốc |
| AI-T2 | Pháp chế trả lời câu hỏi về chuyển dữ liệu ra nước ngoài khi người dùng tự đưa khóa (PLT-LEG-05) ⚖️ | BA + pháp chế | S1 |
| SPK-AI-01 | Đo token và tỷ lệ thành công của ba cách cho agent làm việc với tài liệu ([AI-native §7](../00-dinh-huong/05-ai-native-va-agent-ready.md#7-đo-để-chứng-minh-spk-ai-01)) | KhoaHLD, anhpt140 | S1–S2 |
| SPK-AI-02 | Chọn 3–5 mô hình nhỏ chạy trên máy chuẩn 8 GB; đo chất lượng tiếng Việt trên 50 tác vụ soạn thảo; ghi license từng mô hình | anhpt140 | S2 |
| AI-T3 | `vs-ai-client` bản đầu: hai bộ chuyển đổi, kho khóa, ước tính token | KhoaHLD | S3–S4 |
