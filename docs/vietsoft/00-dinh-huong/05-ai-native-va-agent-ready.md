# 05. AI-native, AI-first và hướng "agent-ready" cho VietSoft

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-DIR-05 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Trạng thái | Đề xuất, chờ PO và Tech Lead |
| Liên quan | [ADR-0012](../02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md), [Kết nối mô hình AI](../02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md), [Kiến trúc §5.3](../02-nen-tang-chung/01-kien-truc-tong-the.md#53-agent-điều-khiển-app) |

## 1. Các khái niệm

Các thuật ngữ này **chưa có định nghĩa chuẩn**; mỗi nguồn vẽ ranh giới hơi khác nhau ([IBM](https://www.ibm.com/think/topics/ai-native), [Splunk](https://www.splunk.com/en_us/blog/learn/ai-native), [Softude](https://www.softude.com/blog/ai-first-vs-ai-native/)). Cách hiểu phổ biến:

| Mức | Nghĩa | Ví dụ dễ hình dung |
|---|---|---|
| **AI-enabled** (gắn thêm AI) | Phần mềm có sẵn, thêm một nút AI hay một khung chat. Bỏ AI đi, phần mềm vẫn như cũ | Word cũ thêm khung Copilot |
| **AI-first** | AI là năng lực trọng tâm trong chiến lược sản phẩm. Tính năng mới được nghĩ "AI làm được gì" trước, nhưng sản phẩm vẫn xây trên nền có sẵn | Công ty đưa AI vào mọi sản phẩm hiện có |
| **AI-native** | Thiết kế từ đầu với giả định mô hình AI là một phần lõi. Dữ liệu, giao diện, kiến trúc được làm để AI đọc và thao tác. Nhiều định nghĩa còn nói: bỏ AI đi thì sản phẩm không còn chạy được | Công cụ mà người dùng chủ yếu ra lệnh bằng lời, AI làm phần còn lại |

Ý tưởng "build app AI-friendly ngay từ đầu" gần với một khái niệm hẹp và thực dụng hơn: **agent-ready**. App vẫn dành cho người dùng, nhưng mở thêm một "cửa" có cấu trúc để AI đọc và thao tác, thay vì để AI nhìn màn hình và bấm như người.

## 2. Xu hướng agent-ready trên web

| Chuẩn hoặc cách làm | Là gì | Trạng thái (12/2026) |
|---|---|---|
| **llms.txt** | Một file văn bản ở gốc trang web, tóm tắt nội dung trang cho AI đọc | Nhiều trang đã thêm, nhưng hiệu quả chưa được chứng minh. Google từng gọi là "speculative" ([nguồn](https://www.semrush.com/blog/webmcp)) |
| **WebMCP** | Trang web tự khai báo các "công cụ" (tìm chuyến bay, đặt hàng…) để agent trong trình duyệt gọi thẳng, không phải đoán nút bấm | Bản nháp của W3C Community Group do kỹ sư Google và Microsoft biên tập, chưa phải chuẩn chính thức. Chrome đang thử nghiệm sau cờ ẩn ([AAIF](https://aaif.io/blog/designing-websites-for-ai-agents-with-webmcp), [freeCodeCamp](https://freecodecamp.org/news/a-developers-guide-to-webmcp)) |
| **MCP** (Model Context Protocol) | Giao thức để app AI (Claude, Cursor, LM Studio…) gọi công cụ của phần mềm khác | Đã thành chuẩn chung, do Agentic AI Foundation quản lý. Microsoft đã có máy chủ MCP cho Word trong Agent 365 ([Microsoft Learn](https://learn.microsoft.com/microsoft-agent-365/mcp-server-reference/word)) |

**Với app desktop, MCP đóng vai trò của WebMCP:** app khai báo công cụ, agent gọi công cụ.

## 3. Vì sao "gắn AI vào app cũ" tốn token

Hiện có ba cách để AI làm việc với một tài liệu:

| Cách | AI phải làm gì | Token | Độ tin cậy |
|---|---|---|---|
| **1. Nhìn và bấm** (computer use) | Chụp màn hình, đoán nút, bấm, chụp lại để kiểm tra. Mỗi bước gửi một ảnh | Rất cao: mỗi ảnh tốn nhiều token, tác vụ 20 bước là 20+ ảnh | Thấp: giao diện đổi là hỏng |
| **2. Đọc file thô** | Mở .docx, đọc XML. Một đoạn văn vài chữ có thể bị bọc trong rất nhiều thẻ định dạng | Cao: phần lớn token là thẻ XML, không phải nội dung | Trung bình: dễ làm hỏng file khi ghi |
| **3. Gọi công cụ có cấu trúc** (agent-ready) | Hỏi "cho tôi dàn ý" thì nhận danh sách tiêu đề kèm ID đoạn. Gọi "đặt style Heading 1 cho đoạn p12" thì app làm, trả kết quả | Thấp: chỉ gửi phần cần thiết | Cao: app kiểm tra tham số, hoàn tác được |

Cách 3 vừa rẻ hơn, vừa đúng hơn, vừa an toàn hơn.

Chênh lệch cụ thể bao nhiêu thì đo trong SPK-AI-01 (§7). BA không đưa con số ước đoán vào tài liệu.

## 4. Tin tốt: upstream đã agent-ready

Đọc tài liệu `docs/mcp.md` của WordCraft (commit `2f964f5`, cập nhật 02/12/2026), BA thấy ArtCraft đã đi trước theo đúng hướng này:

| Thứ đã có | Ý nghĩa với VietSoft |
|---|---|
| WordCraft có **máy chủ MCP**, nên Claude Desktop, Claude Code, Cursor, LM Studio điều khiển được WordCraft | VietWord học cách làm và tự viết cổng MCP (`vw-mcp`, AI-F10; ADR-0013) |
| Có công cụ `list_commands` để tìm trong hơn 270 lệnh, `execute` để chạy một lệnh, `batch` để chạy nhiều lệnh liền | Lớp lệnh mà kiến trúc §5.3 nói tới là thật, và đã mở cho agent |
| Có công cụ `get_text`, `inspect_document`, `render_page` để **đọc lại tài liệu mà không cần chụp màn hình** | Đúng cách 3 ở §3 |
| Thay đổi của agent ghi theo tên tác giả riêng, ví dụ "Claude (copyedit)", và hiện dưới dạng track changes | Người dùng duyệt từng sửa đổi của AI |
| Agent chỉ đọc, ghi trong **thư mục agent**; nút bật/tắt nằm ở launcher; kết nối chỉ trên máy (loopback) kèm token | Mô hình quyền tốt sẵn |
| Lõi giao thức nằm trong crate dùng chung `craft-mcp-server`, và tài liệu nói các app Craft khác nhận cùng tham số | GridCraft, DeckCraft, PdfCraft nhiều khả năng cũng có; cần kiểm chứng trong buổi đánh giá A1–A5 |

Vì vậy, đón đầu agent-ready với VietSoft **không tốn nhiều**: phần lớn công việc là giữ lại thứ upstream đã có, Việt hóa, gom thành một mục "VietSoft", và bổ sung cho 3 app xây mới.

## 5. Đề xuất: giao diện cho người, lõi sẵn sàng cho agent

**Không đề xuất làm AI-native theo nghĩa "bỏ AI thì app không chạy".** Lý do:

- Trục tự chủ T3 yêu cầu app chạy offline, không tài khoản.
- Kỳ thi phải tắt được AI.
- Sinh viên vẫn tự gõ báo cáo là chính.
- Tương thích Word vẫn là điều kiện số một để được chấp nhận.

**Đề xuất làm agent-ready ở lõi.** Mỗi app có hai "cửa" vào cùng một lớp lệnh: giao diện cho người, MCP cho agent. Mười nguyên tắc dưới đây đưa vào NFR chung:

| Mã | Nguyên tắc | Ví dụ |
|---|---|---|
| AR-01 | Mọi thao tác trên giao diện là một **lệnh có ID và tham số mô tả được** (schema); agent dùng đúng các lệnh đó | `para.style {id: "p12", style: "Heading1"}` |
| AR-02 | Mọi đối tượng có **ID ổn định**: đoạn, ô, slide, hình, khối, thư, sự kiện | Agent sửa "đoạn p12", không sửa "dòng thứ 3 trên màn hình" |
| AR-03 | Có **chế độ xem gọn** cho AI: dàn ý, đọc một khoảng, tìm kiếm. Chỉ trả về phần được hỏi | `outline` trả 40 tiêu đề thay vì 60 trang |
| AR-04 | Có **kiểm tra không cần ảnh**: số trang, tràn khung, lỗi chính tả, sai thể thức trả về dạng dữ liệu | "Trang 12: bảng tràn lề phải" |
| AR-05 | Thay đổi của agent đi theo dạng **đề xuất**: track changes, một yêu cầu là một bước hoàn tác, có thể chạy theo lô | Duyệt tất cả hoặc từng cái |
| AR-06 | **Quyền tối thiểu:** thư mục agent; lệnh nhạy cảm cần người xác nhận; agent không có mạng qua app | Gửi thư, chia sẻ link, xóa |
| AR-07 | **Nội dung là dữ liệu, không phải lệnh:** chữ đọc từ tài liệu, thư, web được đánh dấu là nội dung không tin cậy | Chống prompt injection |
| AR-08 | **Tự mô tả:** mỗi app có tài liệu hướng dẫn cho agent (giống llms.txt), mô tả lệnh bằng tiếng Việt và tiếng Anh | Agent tự biết cách dùng VietCell |
| AR-09 | **Thống nhất cả bộ:** cùng quy ước ID, tên lệnh, lỗi, một mục MCP "VietSoft" cho 8 app | Agent chuyển số liệu từ VietCell sang VietSlide |
| AR-10 | **Đo được:** bộ tác vụ agent chạy trong CI, đo tỷ lệ thành công và số token | Không để tính năng agent "chạy được trên demo" rồi hỏng âm thầm |

## 6. Áp dụng cho từng app

| App | Agent đọc gì (gọn) | Agent làm gì | Rủi ro riêng |
|---|---|---|---|
| VietWord | Dàn ý, đoạn theo ID, style, trường, bình luận | Định dạng theo mẫu, mục lục, trích dẫn, track changes | Thấp (upstream đã có) |
| VietCell | Vùng ô kèm công thức, bảng có tên, tiêu đề cột | Viết công thức, lọc, pivot, biểu đồ | Đọc cả bảng lớn tốn token: phải có đọc theo vùng, thống kê tóm tắt |
| VietSlide | Cây slide, hình, placeholder của layout | Tạo slide từ dàn ý, áp mẫu, sắp lại | Bố cục khó kiểm tra bằng dữ liệu; vẫn cần `render_page` khi cần |
| VietPDF | Chữ theo trang, trường form, chú thích | Điền form, chú thích, tách gộp trang | Ký số: **cấm agent ký** |
| VietBrowser | Cây trợ năng của trang; công cụ WebMCP nếu trang có | Điền form, điều hướng | Prompt injection cao nhất; có thể đi đầu hỗ trợ WebMCP |
| VietMail | Thư theo ID (JMAP vốn là API JSON, rất hợp với agent) | Tóm tắt, soạn nháp, gắn nhãn | **Không tự gửi**; thư lạ có thể chứa lệnh giấu |
| VietCalendar | Sự kiện, giờ rảnh | Tạo sự kiện, tìm giờ | Gửi lời mời cần xác nhận |
| VietNotion | Khối theo ID, cơ sở dữ liệu | Viết trang, điền cột, sắp việc | Phân quyền: agent chỉ thấy những gì người dùng thấy |

### Ví dụ: "Định dạng báo cáo này theo mẫu FPT"

| | Gắn AI kiểu cũ | Agent-ready |
|---|---|---|
| AI nhận được | Toàn bộ nội dung, hoặc hàng chục ảnh chụp màn hình | Dàn ý kèm ID đoạn và danh sách style của mẫu |
| AI làm | Sinh lại cả văn bản đã định dạng, hoặc bấm từng nút | Gọi `batch` gồm vài chục lệnh `para.style`, `section.pageNumbering`, `toc.update` |
| Kiểm tra | Chụp lại màn hình | `inspect_document`, cộng với bộ kiểm tra thể thức trả lỗi dạng dữ liệu |
| Người dùng | Nhận một file mới, khó biết đã đổi gì | Thấy track changes, chấp nhận hoặc từ chối từng mục, hoàn tác một lần |

## 7. Đo để chứng minh (SPK-AI-01)

| Mục | Nội dung |
|---|---|
| Câu hỏi | Agent-ready tiết kiệm bao nhiêu token, và đúng hơn bao nhiêu, so với nhìn-và-bấm và đọc file thô? |
| Cách làm | 20 tác vụ thật trên VietWord và VietCell (định dạng theo mẫu, sửa trích dẫn, viết công thức, tạo biểu đồ…). Mỗi tác vụ chạy theo 3 cách ở §3, mỗi cách 3 lần, cùng một mô hình |
| Đo | Tổng token vào/ra, số bước, thời gian, tỷ lệ hoàn thành đúng (người chấm theo checklist), số lần làm hỏng file |
| Ngưỡng để PO quyết định | Nếu cách 3 rẻ hơn rõ rệt và đúng hơn, AR-01..AR-10 thành Must cho mọi app |
| Ai, khi nào | KhoaHLD, anhpt140; S1–S2 |
| Ghi chú | Dùng tài liệu mẫu, không dùng dữ liệu thật của sinh viên |

## 8. Không nên làm

- Bỏ giao diện thường để chỉ còn khung chat. Người dùng của VietSoft vẫn cần Word quen thuộc.
- Cho agent ghi thẳng vào mô hình tài liệu, bỏ qua lớp lệnh. Làm vậy là mất hoàn tác, mất kiểm tra, mất nhật ký.
- Làm hệ plug-in chạy mã bên thứ ba chỉ để "hỗ trợ AI". MCP và gói tác vụ chỉ có chữ (AI-F11) là đủ, và an toàn hơn nhiều.
- Hứa "AI làm hộ cả báo cáo" khi chưa có kết quả SPK-AI-01 và chưa có chính sách liêm chính học thuật của trường.

## 9. Trả lời ngắn cho câu hỏi "có nên đón đầu không"

**Có, nhưng đón đầu theo nghĩa agent-ready chứ không phải AI-native.** Ba lý do:

1. **Rẻ.** Upstream đã có lớp lệnh và máy chủ MCP. Phần việc thêm là chuẩn hóa cho cả 8 app, cộng chế độ xem gọn và kiểm tra dạng dữ liệu.
2. **Hợp với BYOK.** Người dùng tự trả tiền token, nên app tiết kiệm token là lợi ích họ thấy ngay. Mô hình nhỏ trên máy cũng chỉ làm được việc khi được đưa ngữ cảnh gọn và công cụ rõ ràng.
3. **Đúng hướng thị trường.** MCP đã thành chuẩn chung, và Microsoft đang làm điều tương tự cho Word. Một bộ văn phòng Việt Nam mà Claude, Cursor hay các agent khác điều khiển được bằng tiếng Việt là điểm khác biệt rõ ràng khi giới thiệu.
