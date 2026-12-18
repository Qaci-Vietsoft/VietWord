# Dùng AI trong VietWord

Hướng dẫn cho người viết tài liệu. Phần cuối dành cho người quản lý máy của trường, khoa.

VietWord cài xong thì AI đang tắt. Khi chưa kết nối mô hình nào, VietWord không gửi gì ra khỏi máy.

## 1. Kết nối một mô hình AI

Bấm **Trợ lý AI** ở cạnh phải cửa sổ. Khi chưa kết nối, ngăn trợ lý có thẻ **Kết nối AI một chạm**: bấm **Thiết lập tự động** là VietWord dùng gói ChatGPT hoặc Claude Code có sẵn trên máy, không cần khóa API. Máy chưa có tài khoản nào thì hộp thoại **Cấu hình Trợ lý AI** mở ra để bạn chọn cách khác. Dưới thẻ đó là danh sách tài khoản AI để chọn từng cách.

### Hộp thoại Cấu hình Trợ lý AI

Bấm **Tùy chọn khác** trên ngăn trợ lý, hoặc **Cài đặt AI**. Hộp thoại giống nhau trong mọi ứng dụng VietSoft:

- **Tài khoản AI của bạn**: mỗi dòng là một tài khoản (ChatGPT, Claude Code, và các tài khoản bạn đã kết nối) kèm trạng thái và một nút: **Dùng**, **Đăng nhập**, **Cách cài** hoặc **Tiếp tục với ChatGPT**. Dòng đang dùng ghi **Đang dùng**. Bấm **Kiểm tra lại** để VietWord xem lại trạng thái. Tài khoản đã thêm đều có nút **Gỡ**; gỡ Claude Code chỉ bỏ nó khỏi danh sách của VietWord, Claude Code vẫn đăng nhập trên máy.
- **Tùy chọn khác: khóa API, Ollama, OpenRouter**: chọn **Google Gemini**, **OpenAI** hoặc **Ollama**, điền khóa hoặc địa chỉ. **Thiết lập kết nối nâng cao** có thêm Claude (Anthropic), OpenRouter, máy chủ khác và ứng dụng AI bạn đang dùng.
- Dòng dưới cùng cho biết kết nối đã được kiểm tra chưa. Bấm **Kiểm tra kết nối**: khi chưa chọn cách nào, VietWord kiểm tra tài khoản đang dùng; khi đang điền một cách, VietWord thử cách đó và hiện danh sách mô hình.
- **Lưu cấu hình** dùng mô hình bạn chọn rồi đóng hộp thoại. **Hủy** đóng mà không đổi tài khoản đang dùng.

Khi đã kết nối, ngăn trợ lý có thẻ **AI đã kết nối** ghi tài khoản và mô hình đang dùng; **Kết nối lại** kiểm tra lại tài khoản đó.

Các cách:

| Cách | Hợp khi | Chữ trong tài liệu đi đâu |
|---|---|---|
| Kết nối một chạm | Muốn dùng ngay Claude, ChatGPT hoặc Gemini, không muốn chép khóa | Gửi tới OpenRouter rồi tới hãng của mô hình bạn chọn |
| Claude Code trên máy | Bạn đã có gói Claude (Pro, Max…), không muốn trả thêm theo lượng dùng | Gửi tới Anthropic qua Claude Code, tính vào hạn mức gói của bạn |
| Gói ChatGPT của bạn | Bạn đã có gói ChatGPT Plus hoặc Pro, không muốn tạo khóa API | Gửi tới OpenAI, tính vào hạn mức gói của bạn |
| Mô hình trên máy | Tài liệu có thông tin riêng tư, hoặc máy không có mạng | Không rời khỏi máy |
| Khóa API của bạn | Cần câu trả lời tốt hơn, chấp nhận trả tiền cho nhà cung cấp | Gửi tới nhà cung cấp bạn chọn |
| Agent bên ngoài | Bạn đã dùng sẵn một ứng dụng AI có hỗ trợ MCP | Ứng dụng đó đọc qua VietWord, xem mục 4 |

### Tài khoản tổ chức

Nếu trường hoặc công ty của bạn có cổng AI riêng, thẻ đầu tiên là **Tài khoản tổ chức**. Bấm vào, trình duyệt mở trang đăng nhập của tổ chức (thường là tài khoản Microsoft của trường, công ty). Đăng nhập xong, quay lại VietWord là Trợ lý AI dùng được ngay với mô hình tổ chức chọn sẵn. Bạn không cần khóa và không trả tiền; khóa Claude, OpenAI nằm trên cổng của tổ chức. Thẻ này chỉ có khi người quản lý máy đã đặt cổng (mục 6).

### Kết nối một chạm: Claude, ChatGPT, Gemini

1. Bấm thẻ đầu tiên, **Claude, ChatGPT, Gemini**.
2. Trình duyệt mở trang của OpenRouter, một cổng cho dùng mô hình của nhiều hãng bằng một tài khoản. Vào tài khoản của bạn ở đó (chưa có thì tạo bằng tài khoản Google trong vài giây) rồi bấm cho phép VietWord.
3. Quay lại VietWord: đã kết nối, không phải chép hay dán khóa. Bấm **Dùng Claude**, **Dùng ChatGPT** hoặc **Dùng Gemini** là dùng được ngay. Muốn mô hình khác, mở **Mô hình khác**.

Chi phí tính vào tài khoản OpenRouter của bạn theo lượng dùng; nạp tiền tại openrouter.ai. VietWord không thấy mật khẩu của bạn: trang cho phép là của OpenRouter, và VietWord chỉ nhận một khóa của tài khoản bạn, cất trong kho mật khẩu của hệ điều hành. Muốn thu hồi, xóa khóa "VietWord" trong trang Keys của OpenRouter, hoặc bấm **Gỡ** trong **Cài đặt AI**.

### Claude Code trên máy: dùng gói Claude bạn đang có

Cách này dành cho người đã trả gói Claude (Pro, Max…) và không muốn tạo khóa API.

1. Cài Claude Code theo [hướng dẫn của Anthropic](https://code.claude.com/docs/en/setup). Bạn chỉ cài một lần.
2. Trong VietWord, bấm thẻ **Claude Code trên máy**. VietWord tự tìm Claude Code và hỏi nó đã đăng nhập chưa.
3. Nếu VietWord báo **Claude Code chưa đăng nhập**, bấm **Đăng nhập**. Một cửa sổ dòng lệnh mở ra và trình duyệt mở trang đăng nhập của Anthropic. Vào tài khoản Claude của bạn ở đó, rồi quay lại VietWord bấm **Kiểm tra lại**.
4. Chọn mô hình (`sonnet` hợp với hầu hết việc viết; `opus` tốt hơn nhưng tốn hạn mức hơn; `haiku` nhanh nhất), bấm **Dùng mô hình này**.

Yêu cầu tính vào hạn mức gói Claude của bạn, không tính tiền theo lượng dùng. VietWord không thấy mật khẩu và không giữ thông tin đăng nhập: Claude Code tự giữ. Mỗi lần trợ lý hỏi, VietWord chạy Claude Code trong một thư mục tạm rỗng rồi xóa đi; Claude Code không được đọc tệp hay chạy lệnh trên máy bạn, và không lưu lại cuộc trò chuyện. Chữ trong tài liệu vẫn đi tới Anthropic, nên lần đầu VietWord vẫn hỏi bạn đồng ý, và vẫn che số điện thoại, số căn cước như với nhà cung cấp khác.

### Gói ChatGPT của bạn

Cách này dành cho người đã trả gói ChatGPT Plus hoặc Pro. Không cần cài gì thêm và không cần khóa API.

1. Bấm thẻ **Gói ChatGPT của bạn**, rồi bấm **Tiếp tục với ChatGPT**.
2. Trình duyệt mở trang của OpenAI. Đăng nhập tài khoản ChatGPT của bạn ở đó và bấm cho phép VietWord. Lần đầu, trang ghi tên ứng dụng là "VietWord".
3. Quay lại VietWord: danh sách mô hình của gói hiện ra. Chọn một mô hình, bấm **Dùng mô hình này**.

Ngăn trợ lý ghi **Đang dùng gói ChatGPT** cạnh tên mô hình. Yêu cầu tính vào hạn mức gói ChatGPT của bạn, không tính tiền theo lượt; xem và chỉnh hạn mức bằng liên kết **Quản lý hạn mức** (trang cài đặt của ChatGPT). VietWord không thấy mật khẩu của bạn: trang đăng nhập là của OpenAI, và VietWord chỉ giữ phiên đăng nhập trong kho mật khẩu của hệ điều hành. Phiên tự gia hạn khi bạn dùng; bỏ không dùng khoảng một tháng thì phải đăng nhập lại. Muốn thu hồi, bấm **Gỡ** trong **Cài đặt AI**. Như với nhà cung cấp khác, lần đầu VietWord hỏi bạn đồng ý gửi chữ đi, và vẫn che số điện thoại, số căn cước.

Gemini không có cách tương tự: Google không cho ứng dụng khác dùng đăng nhập của Gemini CLI. Muốn dùng Gemini, tạo khóa miễn phí trong Google AI Studio rồi dùng thẻ **Google Gemini**, hoặc dùng kết nối một chạm.

### Mô hình trên máy

1. Cài [Ollama](https://ollama.com) hoặc [LM Studio](https://lmstudio.ai).
2. Tải một mô hình. Với Ollama, mở cửa sổ lệnh và gõ `ollama pull qwen2.5:7b` (khoảng 5 GB). Với LM Studio, tải mô hình trong ứng dụng rồi bật máy chủ cục bộ của nó.
3. Quay lại VietWord, trong **Tùy chọn khác** chọn **Ollama** (hoặc thẻ **Mô hình trên máy** trên ngăn trợ lý). VietWord tự tìm. Không thấy thì kiểm tra Ollama hoặc LM Studio đã mở chưa rồi bấm **Tìm lại**.
4. Chọn mô hình, bấm **Lưu cấu hình**.

Mô hình nhỏ viết tiếng Việt kém hơn và chậm hơn trên máy yếu. Hãy thử với một đoạn ngắn trước.

### Khóa API của bạn

1. Trong **Tùy chọn khác**, chọn nhà cung cấp: **Google Gemini**, **OpenAI**, hoặc trong **Thiết lập kết nối nâng cao** chọn **Claude (Anthropic)**.
2. Bấm **Mở trang lấy khóa**. Trình duyệt mở trang khóa API của nhà cung cấp (Claude Console, OpenAI Platform, Google AI Studio hoặc OpenRouter). Đăng nhập bằng tài khoản của bạn ở đó và tạo một khóa. Đây là dịch vụ trả tiền theo lượng dùng, tách khỏi gói chat hằng tháng như Claude Pro hay ChatGPT Plus.
3. Chép khóa, dán vào ô **Khóa API**, bấm **Kiểm tra kết nối**. Dán nhầm khóa của hãng khác thì VietWord báo ngay và chưa gửi khóa đi đâu.
4. Chọn mô hình, bấm **Lưu cấu hình**.

Khóa nằm trong kho mật khẩu của hệ điều hành (trên Windows là Credential Manager). VietWord không ghi khóa vào tệp nào và chỉ hiện 4 ký tự cuối.

Muốn dùng gói chat bạn đang trả tiền hằng tháng, dùng dòng **ChatGPT** hoặc **Claude Code** ở trên, hoặc chọn **Ứng dụng AI bạn đang dùng** (mục 4): ứng dụng đó, ví dụ Claude Desktop, làm việc trong VietWord bằng gói của bạn.

Trường có máy chủ AI riêng thì mở **Thiết lập kết nối nâng cao**, chọn **Máy chủ khác** và điền địa chỉ người quản lý đưa.

### Nhiều tài khoản

VietWord nhớ mọi tài khoản đã kết nối. Dòng tên mô hình ở đầu ngăn trợ lý là một menu: bấm vào để chuyển sang tài khoản khác mà không phải dán lại khóa, hoặc bấm **Thêm tài khoản…**. Trong **Cài đặt AI**, mục **Tài khoản AI của bạn**, bấm **Dùng** để chuyển, **Gỡ** để xóa khóa của một tài khoản; các tài khoản khác giữ nguyên.

## 2. Viết lại, tóm tắt, lập dàn ý

Bấm **Trợ lý AI** ở cạnh phải để mở ngăn trợ lý. Đầu ngăn ghi **Trợ lý AI VietWord** và tài khoản · mô hình đang dùng, kèm nút **Cuộc trò chuyện mới**, **Cài đặt AI** và **Đóng bảng**. Dòng dưới chọn phần tài liệu gửi kèm yêu cầu, và nút **Nhãn AI** bật dấu "do AI tạo" bên lề trang. Khi cuộc trò chuyện còn trống, ngăn có nút **Trình bày tài liệu này bằng AI**: trợ lý đề xuất phông, màu và hoa văn hợp nội dung, xem trước rồi bấm **Áp dụng định dạng**.

| Việc | Cách làm |
|---|---|
| Viết lại một đoạn | Bôi đen đoạn đó, bấm **Viết lại** và chọn giọng văn: Học thuật, Hành chính, Ngắn gọn hoặc Thân mật. Bấm chuột phải cũng được |
| Tóm tắt phần đang chọn | Bôi đen, bấm **Tóm tắt** |
| Tóm tắt cả bài hoặc một chương | Bấm **Tóm tắt bài**, chọn **Cả tài liệu** hoặc **Chương có con trỏ** |
| Lập dàn ý | Gõ chủ đề vào ô yêu cầu, bấm **Dàn ý** |
| Hỏi điều khác | Gõ yêu cầu vào ô **Nhập yêu cầu cho AI VietWord…**, chọn có gửi kèm tài liệu hay không, bấm **Gửi**. Nút mũi tên quay ở góc ô hoàn tác thay đổi vừa rồi |

Câu trả lời hiện trong bảng trước. Tài liệu chỉ đổi khi bạn bấm **Chấp nhận** hoặc **Chèn vào tài liệu**, và Ctrl+Z đưa về như cũ. Dàn ý được chèn bằng kiểu Đề mục 1–3 nên mục lục nhận được ngay.

Trợ lý nhớ các lượt trước trong cuộc trò chuyện, nên bạn gõ tiếp được "làm lại, trang trọng hơn" hay "ngắn hơn". Nếu bản trước đã chèn vào tài liệu, bản mới có nút **Thay bản đã chèn** để thay đúng chỗ đó (Ctrl+Z đưa bản cũ về), hoặc **Chèn thêm** để giữ cả hai. Bấm **Cuộc trò chuyện mới** để bắt đầu lại từ đầu.

AI có thể bịa số liệu và trích dẫn. Hãy kiểm tra lại trước khi nộp.

### Nhờ trợ lý định dạng, trang trí

Gõ vào ô yêu cầu những câu như "định dạng theme giáng sinh cho tôi", "thêm viền trang cho đẹp" hay "đổi phông cho trang trọng hơn". Trợ lý không viết lại chữ mà đề xuất một bộ định dạng: phông thân bài, phông và màu của tiêu đề và đề mục, màu trang, viền trang, hoa văn hai bên dòng tiêu đề. Thẻ trả lời cho xem trước một trang mẫu cùng tên phông và màu.

- Bấm **Áp dụng định dạng** để đưa vào tài liệu. Ctrl+Z một lần đưa tài liệu về như trước.
- Bấm **Thử kiểu khác** để trợ lý đề xuất bộ khác cho cùng yêu cầu. Áp dụng bộ mới thì hoa văn cũ ở tiêu đề được thay, không chồng thêm.
- Nhờ một việc nhỏ như thêm viền thì chỉ viền đổi; phông và màu bạn đã chọn giữ nguyên.

VietWord tự giữ cho chữ dễ đọc: màu trang luôn nhạt, màu tiêu đề và đề mục được làm đậm nếu khó đọc trên nền. Trợ lý chỉ chọn phông có đủ chữ tiếng Việt và hoa văn vẽ được trên máy. Dòng tiêu đề là đoạn có kiểu **Tiêu đề tài liệu**, hoặc dòng đầu tiên nếu nó có kiểu Đề mục 1 hay căn giữa.

### Nhờ trợ lý soạn thư, thiệp có trình bày sẵn

Gõ "làm thư chúc giáng sinh cho khách hàng" hay "soạn thiệp mời khai trương". Trợ lý viết nội dung đã trình bày: dòng tiêu đề, chữ đậm, nghiêng, chữ màu, lời chúc canh giữa, ký tên canh phải, vài emoji hợp dịp. Nội dung cho một dịp còn đi kèm bộ định dạng hợp với nó. Thẻ trả lời cho xem trước nội dung như sẽ vào tài liệu, rồi tới bộ định dạng.

- Bấm **Chèn và định dạng** để đưa nội dung vào sau đoạn có con trỏ và áp dụng bộ định dạng. Ctrl+Z một lần bỏ cả hai.
- Bấm **Chỉ chèn chữ** để chỉ đưa nội dung vào; phông, màu trang, viền của tài liệu giữ nguyên.

### Nhãn "do AI tạo"

Chữ bạn lấy từ AI có nền tím nhạt và chữ **AI** ở lề. Nhãn này được lưu cùng tệp .docx. Nút **Nhãn AI** chỉ ẩn hoặc hiện nhãn trên màn hình, không xóa nhãn khỏi tệp.

Nếu bạn đang bật theo dõi thay đổi, đoạn AI viết lại hiện thành thay đổi của tác giả "AI (tên mô hình)".

### Khi VietWord báo có chữ ẩn

Tài liệu nhận từ người khác có thể giấu chữ trắng trên nền trắng để sai khiến AI. VietWord bỏ phần chữ đó khỏi nội dung gửi đi và cho bạn nút **Tới chỗ có chữ ẩn** để xem.

## 3. Riêng tư và chi phí

- Lần đầu dùng một nhà cung cấp ngoài máy, VietWord hỏi bạn. Hộp thoại ghi rõ nhà cung cấp, nơi xử lý dữ liệu và họ có dùng dữ liệu để huấn luyện không. Bấm **Không đồng ý** thì không có gì được gửi.
- Số CCCD, số điện thoại, email, mã số thuế và số tài khoản được thay bằng ký hiệu trước khi gửi, rồi trả lại chỗ cũ trong câu trả lời. Tên người và địa chỉ nhà thì không được che, nên hãy cân nhắc trước khi gửi danh sách lớp.
- Trước khi gửi ra ngoài máy, VietWord hiện ước tính số token. Khi bạn nhập giá của mô hình trong **Riêng tư và chi phí**, nó hiện cả số tiền. Ở đó bạn cũng đặt được mức tiền tối đa một ngày. Đây là số ước tính; số đúng nằm ở trang của nhà cung cấp.
- Mục **Nhật ký AI** cho biết đã gửi gì, cho ai, lúc nào. Nhật ký chỉ nằm trên máy bạn và xóa được.

## 4. Cho ứng dụng AI khác làm việc với tài liệu

Ứng dụng AI có hỗ trợ MCP có thể đọc và đề xuất sửa tài liệu đang mở trong VietWord.

1. Mở **Cài đặt AI**, mục **Agent bên ngoài**.
2. Bấm **Thêm vào Claude Desktop** (hoặc **Thêm vào Cursor**). VietWord tự bật cổng và tự ghi VietSoft vào tệp cài đặt của ứng dụng đó, kể cả Claude Desktop cài từ Microsoft Store. Các máy chủ MCP bạn đã có giữ nguyên; tệp cũ được chép thành `claude_desktop_config.json.truoc-vietsoft`. Muốn bỏ, bấm **Gỡ khỏi Claude Desktop** (hoặc **Gỡ khỏi Cursor**): VietWord chỉ xóa mục VietSoft, giữ nguyên phần còn lại.
3. Thoát hẳn Claude Desktop: bấm chuột phải biểu tượng Claude ở khay hệ thống (góc phải thanh tác vụ), chọn Quit, rồi mở lại. Đóng cửa sổ thôi thì chưa đủ.
4. Để VietWord mở, rồi nhờ Claude làm việc, ví dụ: "Đọc dàn ý tài liệu đang mở trong VietWord và sửa lỗi chính tả ở chương 2".
5. Muốn giao tệp trong một thư mục, bấm **Thêm thư mục…** và chọn thư mục đó. Nên dùng một thư mục riêng.

Ứng dụng AI khác: mở **Ứng dụng khác: tự dán đoạn cài đặt**, bấm **Sao chép đoạn cài đặt** rồi dán vào phần cài đặt máy chủ MCP của ứng dụng đó. Ví dụ với Claude Desktop làm tay: Settings → Developer → Edit Config, mở tệp `claude_desktop_config.json`, dán vào trong mục `mcpServers`.

VietWord giữ cho bạn các quyền sau:

- Agent không tự sửa thẳng. Mỗi sửa đổi là một đề xuất mang tên agent. Bấm **Hoạt động của agent** để xem danh sách, rồi **Chấp nhận tất cả** hoặc **Hoàn tác tất cả**. Hoàn tác không đụng tới chữ bạn tự gõ.
- Agent muốn dùng tệp ngoài thư mục bạn chọn thì VietWord hỏi bạn, kèm đường dẫn đầy đủ. Chỉ cho phép khi chính bạn vừa nhờ việc đó.
- Tên agent do ứng dụng tự khai. VietWord không xác minh được tên này.
- Xong việc thì tắt cổng, hoặc bấm **Ngắt kết nối** cạnh tên agent.

Khi cổng đang bật, đầu ngăn trợ lý có biểu tượng phích cắm; bấm vào để xem agent nào đang kết nối, hoặc tắt cổng. Cổng chỉ nhận kết nối từ chính máy bạn và cần mã truy cập. Đừng gửi mã này cho ai. Lỡ lộ thì bấm **Đổi mã truy cập**.

## 5. Khi gặp trục trặc

| Bạn thấy | Cách xử lý |
|---|---|
| "Khóa không hợp lệ hoặc đã bị thu hồi" | Dán lại khóa, kiểm tra không thiếu ký tự; tạo khóa mới nếu cần |
| "Chưa tìm thấy Claude Code trên máy" | Cài Claude Code theo hướng dẫn trong thẻ; cài xong, đóng rồi mở lại VietWord nếu bấm **Kiểm tra lại** vẫn không thấy |
| "Claude Code chưa đăng nhập" | Bấm **Đăng nhập**, vào tài khoản Claude trên trang mở ra, rồi bấm **Kiểm tra lại** |
| "Phiên đăng nhập ChatGPT đã hết" | Bấm **Tiếp tục với ChatGPT** và đăng nhập lại trên trang của OpenAI |
| "Đã dùng hết hạn mức gói ChatGPT cho lúc này" | Chờ hạn mức mở lại, hoặc bấm **Quản lý hạn mức** để xem và chỉnh; trong lúc chờ có thể chuyển sang tài khoản AI khác |
| "Tài khoản ChatGPT này chưa dùng được gói trong ứng dụng khác" | Cần gói Plus hoặc Pro. Tài khoản do trường hay công ty cấp thì hỏi người quản lý xem tổ chức có cho phép không |
| Không thấy mô hình trên máy | Mở Ollama hoặc LM Studio, tải ít nhất một mô hình, bấm **Tìm lại** |
| Tài liệu quá dài | Tóm tắt từng chương, hoặc chọn mô hình đọc được nhiều hơn |
| "Tổ chức của bạn đã tắt tính năng AI" | Máy do trường quản lý; hỏi người quản lý máy |
| Ứng dụng AI báo VietWord chưa mở | Mở VietWord và bật cổng ở mục **Agent bên ngoài** |
| Ứng dụng AI đứng chờ | Xem VietWord có đang hỏi bạn cho phép không |

## 6. Dành cho người quản lý máy

Trên Windows, đặt chính sách trong `HKLM\SOFTWARE\Policies\VietSoft\AI`:

| Giá trị | Kiểu | Ý nghĩa |
|---|---|---|
| `Mode` | Chuỗi | `any`: không giới hạn. `off`: tắt AI. `local`: chỉ mô hình trên máy. `only`: chỉ các nhà cung cấp trong `Providers` |
| `Providers` | Chuỗi | Danh sách cách nhau bằng dấu phẩy: `anthropic`, `open_ai`, `gemini`, `open_router`, `custom`, `ollama`, `lm_studio` |
| `ForceMask` | DWORD | `1`: luôn che dữ liệu cá nhân khi gửi ra ngoài máy |
| `AllowAgents` | DWORD | `0`: không cho mở cổng cho agent bên ngoài |
| `GatewayName` | Chuỗi | Tên tổ chức hiện trên thẻ "Tài khoản tổ chức", ví dụ `Trường Đại học Việt Nhật` |
| `GatewayUrl` | Chuỗi | Địa chỉ cổng AI của tổ chức, tương thích OpenAI, phải là `https`, ví dụ `https://ai.truong.edu.vn/v1` |
| `GatewayLoginPage` | Chuỗi | Trang đăng nhập cho VietSoft, phải là `https` |
| `GatewayModel` | Chuỗi | Mô hình dùng ngay sau khi đăng nhập; bỏ trống thì dùng mô hình đầu tiên cổng trả về |

`Mode` viết sai thì AI bị tắt, để lỗi gõ không vô tình mở giới hạn.

Trên macOS và Linux, dùng tệp JSON `/Library/Application Support/VietSoft/ai-policy.json` hoặc `/etc/vietsoft/ai-policy.json`, với các tên `mode`, `providers`, `force_mask`, `allow_agents`, và cổng AI trong mục `gateway` (`name`, `url`, `login_page`, `model`).

Cổng của tổ chức luôn được dùng khi đã đặt, kể cả khi `Mode` là `only` với danh sách khác; chỉ `off` và `local` chặn nó. Cổng cần làm theo [giao diện cổng AI cho ứng dụng VietSoft](../../02-nen-tang-chung/giao-dien-cong-ai-to-chuc.md).

Ví dụ cho phòng thi:

```powershell
reg add "HKLM\SOFTWARE\Policies\VietSoft\AI" /v Mode /t REG_SZ /d off
reg add "HKLM\SOFTWARE\Policies\VietSoft\AI" /v AllowAgents /t REG_DWORD /d 0
```
