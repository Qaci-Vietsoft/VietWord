## MODIFIED Requirements

### Requirement: Chính sách tổ chức và định tuyến mô hình (PLT-NFR-50, PLT-NFR-54)
AI SHALL tắt mặc định và chỉ chạy khi người dùng kết nối một nguồn mô hình: khóa API của mình (BYOK), mô hình trên máy, hoặc AI Gateway của tổ chức; chính sách do quản trị đặt (tắt AI, chỉ mô hình trên máy, chỉ một danh sách nhà cung cấp) SHALL thắng lựa chọn của người dùng; khi AI tắt hoặc lỗi, tính năng không dùng AI SHALL vẫn chạy; qua Gateway, ký tự đầu tiên SHALL tới trong ≤ 2 giây (p95).

#### Scenario: Tổ chức tắt AI
- **GIVEN** quản trị tổ chức tắt AI cho kỳ thi bằng chính sách trên máy
- **WHEN** người dùng mở VietWord
- **THEN** các nút AI bị ẩn hoặc vô hiệu kèm giải thích "Tổ chức đã tắt AI", mọi tính năng soạn thảo khác hoạt động
- **AND** người dùng không bật lại được AI trong Cài đặt

#### Scenario: Chỉ cho mô hình trên máy
- **GIVEN** chính sách tổ chức là "chỉ mô hình trên máy" và người dùng đã nhập khóa API của một nhà cung cấp nước ngoài
- **WHEN** người dùng yêu cầu tóm tắt tài liệu
- **THEN** yêu cầu chỉ gửi tới mô hình trên máy, không gửi tới nhà cung cấp kia
- **AND** nhật ký AI ghi tên mô hình đã dùng

#### Scenario: Chưa kết nối mô hình nào
- **GIVEN** người dùng mới cài VietCell, chưa cấu hình AI
- **WHEN** người dùng bấm nút trợ lý AI
- **THEN** ứng dụng mở hướng dẫn kết nối với ba lựa chọn: khóa API, mô hình trên máy, agent qua MCP
- **AND** không có dữ liệu nào được gửi đi

#### Scenario: Mô hình nước ngoài chưa được phép
- **GIVEN** tổ chức dùng AI Gateway và chưa bật mô hình nước ngoài
- **WHEN** ứng dụng yêu cầu một tính năng AI qua Gateway
- **THEN** Gateway chỉ định tuyến tới mô hình trong nước, nhật ký ghi tên mô hình đã dùng

#### Scenario: Hết hạn mức
- **GIVEN** người dùng dùng AI qua Gateway của tổ chức
- **WHEN** người dùng dùng hết hạn mức AI của gói
- **THEN** hệ thống thông báo rõ thời điểm hạn mức được làm mới và không chặn các thao tác khác

## ADDED Requirements

### Requirement: Kết nối nhà cung cấp bằng khóa của người dùng (AI-F01, AI-F02)
Người dùng SHALL kết nối được nhà cung cấp theo hai chuẩn giao tiếp: Anthropic Messages API và chuẩn tương thích OpenAI Chat Completions (gồm địa chỉ tự nhập); ứng dụng SHALL có nút "Kiểm tra kết nối"; khóa SHALL được lưu trong Windows Credential Manager hoặc macOS Keychain, chỉ hiển thị 4 ký tự cuối, không ghi vào tệp cài đặt, tài liệu, nhật ký và không đồng bộ lên cloud; ứng dụng SHALL không có nút "Đăng nhập bằng Claude.ai" hay dùng thông tin gói Claude Free/Pro/Max của người dùng.

#### Scenario: Nhập khóa Claude
- **WHEN** người dùng chọn "Anthropic (Claude)", dán khóa API và bấm "Kiểm tra kết nối"
- **THEN** ứng dụng hiện "Kết nối thành công" kèm danh sách mô hình dùng được
- **AND** ô khóa chỉ hiện 4 ký tự cuối

#### Scenario: Khóa sai
- **WHEN** người dùng dán khóa đã bị thu hồi và bấm "Kiểm tra kết nối"
- **THEN** ứng dụng hiện "Khóa không hợp lệ hoặc đã bị thu hồi" bằng tiếng Việt, không lưu khóa

#### Scenario: Khóa không lộ ra tệp
- **GIVEN** người dùng đã lưu khóa
- **WHEN** QA tìm chuỗi khóa trong thư mục cài đặt, thư mục cấu hình, nhật ký và crash report
- **THEN** không tìm thấy chuỗi khóa

### Requirement: Danh sách tài khoản AI (AI-F01, AI-F02)
Khi người dùng mở ngăn Trợ lý AI lúc chưa kết nối, hoặc mở Cài đặt AI, ứng dụng SHALL hiện danh sách nhà cung cấp để chọn: Claude, OpenAI, Gemini, OpenRouter, Ollama, LM Studio, máy chủ tự nhập, kèm lối dùng gói chat có sẵn của người dùng qua agent MCP; với nhà cung cấp cần khóa, ứng dụng SHALL có nút mở trang của nhà cung cấp trong trình duyệt để người dùng đăng nhập tài khoản API của chính họ và tạo khóa, rồi dán khóa vào app; ứng dụng SHALL nhận ra khóa dán nhầm nhà cung cấp trước khi gửi đi đâu; ứng dụng SHALL nhớ mọi tài khoản đã kết nối và cho chuyển giữa chúng mà không nhập lại khóa; gỡ một tài khoản SHALL xóa khóa của tài khoản đó và giữ nguyên các tài khoản khác. Trang mở ra SHALL là trang quản lý khóa API, không phải trang đăng nhập của sản phẩm chat (claude.ai, chatgpt.com).

#### Scenario: Chọn nhà cung cấp từ danh sách
- **WHEN** người dùng mở ngăn Trợ lý AI khi chưa kết nối tài khoản nào
- **THEN** ứng dụng hiện danh sách nhà cung cấp kèm mô tả ngắn về chi phí và nơi dữ liệu đi tới
- **AND** chọn "Claude (Anthropic)" thì có nút mở trang tạo khóa của Claude Console trong trình duyệt
- **AND** không có nút đăng nhập Claude.ai hay ChatGPT

#### Scenario: Nhận ra khóa
- **GIVEN** người dùng đang ở mục OpenAI
- **WHEN** người dùng dán một khóa bắt đầu bằng `sk-ant-`
- **THEN** ứng dụng báo khóa này là của Anthropic (Claude) và đề nghị chuyển sang Claude, chưa gửi khóa đi đâu

#### Scenario: Chuyển tài khoản
- **GIVEN** người dùng đã kết nối Claude và một mô hình trên máy
- **WHEN** người dùng chọn Claude trong menu mô hình của ngăn trợ lý
- **THEN** yêu cầu tiếp theo đi tới Claude mà không phải nhập lại khóa
- **AND** sau khi đóng và mở lại ứng dụng, cả hai tài khoản vẫn còn trong danh sách

#### Scenario: Gỡ một tài khoản
- **GIVEN** người dùng đã kết nối OpenAI và Claude
- **WHEN** người dùng gỡ OpenAI
- **THEN** khóa OpenAI bị xóa khỏi kho khóa
- **AND** Claude vẫn dùng được

### Requirement: Kết nối một chạm (AI-F01, AI-F02)
Đứng đầu danh sách tài khoản AI, ứng dụng SHALL có thẻ "Claude, ChatGPT, Gemini". Bấm thẻ, ứng dụng SHALL mở trong trình duyệt trang cho phép ứng dụng của một cổng nhiều mô hình (OpenRouter, theo chuẩn OAuth PKCE), nơi người dùng vào tài khoản của chính họ và bấm cho phép; ứng dụng SHALL tự nhận khóa qua địa chỉ `http://localhost:<cổng>/callback` mà người dùng không phải chép hay dán gì, rồi SHALL hiện các nút "Dùng Claude", "Dùng ChatGPT", "Dùng Gemini" để dùng ngay. Ứng dụng SHALL chỉ nhận mã có `state` khớp với lần bấm đó, SHALL không mở cổng nào ngoài `127.0.0.1`, và SHALL thôi chờ khi người dùng bấm Hủy hoặc sau 10 phút. Khóa nhận được là khóa của tài khoản người dùng, cất trong kho khóa của hệ điều hành như mọi khóa khác. Đây không phải đăng nhập Claude.ai hay ChatGPT (ADR-0012): chi phí tính vào tài khoản cổng của người dùng.

#### Scenario: Kết nối một chạm rồi dùng Claude
- **GIVEN** người dùng chưa kết nối tài khoản AI nào
- **WHEN** người dùng bấm thẻ "Claude, ChatGPT, Gemini", vào tài khoản trên trang mở ra và bấm cho phép
- **THEN** ứng dụng tự nhận khóa, không có ô dán khóa nào phải điền
- **AND** bấm "Dùng Claude" thì Trợ lý AI dùng được ngay với một mô hình Claude

#### Scenario: Mã trả về không khớp lần bấm
- **WHEN** địa chỉ callback nhận một mã kèm `state` khác với lần bấm
- **THEN** ứng dụng không đổi mã lấy khóa và báo lỗi bằng tiếng Việt

#### Scenario: Người dùng bấm Hủy khi đang chờ
- **WHEN** người dùng bấm Hủy lúc ứng dụng đang chờ trình duyệt
- **THEN** ứng dụng thôi chờ và đóng cổng đã mở

### Requirement: Đăng nhập tài khoản tổ chức (AI-F01, AI-F12, ADR-0005)
Khi người quản trị đặt cổng AI của tổ chức trong chính sách (Windows: `HKLM\SOFTWARE\Policies\VietSoft\AI`, giá trị `GatewayName`, `GatewayUrl`, `GatewayLoginPage`, `GatewayModel`; nơi khác: mục `gateway` trong tệp chính sách), ứng dụng SHALL đặt thẻ "Tài khoản tổ chức" đầu danh sách tài khoản AI. Bấm thẻ, ứng dụng SHALL mở trang đăng nhập của tổ chức trong trình duyệt (ví dụ tài khoản Microsoft của trường, công ty), nhận mã qua `http://localhost:<cổng>/callback` theo cùng giao thức PKCE với "Kết nối một chạm", đổi mã lấy phiên tại `POST <GatewayUrl>/auth/keys`, rồi SHALL tự chọn mô hình mặc định của tổ chức (`GatewayModel`, không có thì mô hình đầu tiên cổng trả về) để người dùng dùng ngay, không phải chọn hay dán gì. Khóa của Claude, OpenAI nằm trên cổng của tổ chức, không nằm trên máy. Cổng SHALL nói giao thức tương thích OpenAI (`GET /models`, `POST /chat/completions`, `Authorization: Bearer <phiên>`). Chỉ cổng đúng địa chỉ trong chính sách được dùng; địa chỉ cổng ngoài máy SHALL là `https`. Thiếu chính sách cổng thì không có thẻ này.

#### Scenario: Đăng nhập là dùng
- **GIVEN** chính sách có cổng AI của "Trường Đại học Việt Nhật" với mô hình mặc định
- **WHEN** người dùng bấm thẻ "Tài khoản tổ chức" và đăng nhập trên trang mở ra
- **THEN** Trợ lý AI dùng được ngay với mô hình mặc định của trường, người dùng không bấm thêm gì

#### Scenario: Chỉ cổng của tổ chức
- **GIVEN** chính sách chỉ cho dùng Claude và có cổng AI của tổ chức
- **WHEN** ứng dụng kiểm tra một cổng khác địa chỉ
- **THEN** cổng đó bị từ chối, còn cổng của tổ chức được dùng

#### Scenario: Không có cổng
- **GIVEN** chính sách không đặt cổng AI
- **WHEN** người dùng mở danh sách tài khoản AI
- **THEN** không có thẻ "Tài khoản tổ chức"

### Requirement: Dùng Claude Code đã đăng nhập trên máy (AI-F01, AI-F02)
Danh sách tài khoản AI SHALL có thẻ "Claude Code trên máy". Bấm thẻ, ứng dụng SHALL tìm chương trình `claude` mà người dùng đã cài (trong `PATH`, `%APPDATA%\npm` trên Windows, `~/.local/bin`; trên Windows chỉ nhận `.exe`, `.cmd`, `.bat`), hỏi nó đã đăng nhập chưa (`claude auth status`), rồi SHALL cho chọn mô hình (`sonnet`, `opus`, `haiku`) để dùng ngay, không có ô khóa nào. Người dùng đăng nhập Claude Code bằng gói Claude của chính họ qua luồng đăng nhập của Anthropic (`claude auth login`, mở trong cửa sổ dòng lệnh riêng khi bấm "Đăng nhập"); ứng dụng SHALL không đọc, lưu hay chuyển tiếp mã đăng nhập, SHALL không cài hay sửa Claude Code, và SHALL không trả tiền thay người dùng. Mỗi yêu cầu SHALL chạy `claude -p --output-format json --tools "" --no-session-persistence --safe-mode` trong một thư mục tạm rỗng (xóa sau khi xong), gửi hướng dẫn và nội dung qua stdin, ẩn cửa sổ dòng lệnh, chờ tối đa 5 phút; bấm Dừng SHALL dừng cả cây tiến trình. Nội dung đi tới Anthropic nên vẫn qua hộp thoại đồng ý và lớp che dữ liệu cá nhân như nhà cung cấp ngoài máy; gói thuê bao không tính theo token nên trần chi phí ngày không chặn. Điều kiện của Anthropic: [legal-and-compliance](https://code.claude.com/docs/en/legal-and-compliance), mục "Can customers offer Claude Code in their products?".

#### Scenario: Đã đăng nhập Claude Code
- **GIVEN** máy có Claude Code đã đăng nhập bằng gói Claude của người dùng
- **WHEN** người dùng bấm thẻ "Claude Code trên máy" và chọn một mô hình
- **THEN** Trợ lý AI dùng được ngay, người dùng không nhập khóa nào
- **AND** kho khóa của hệ điều hành không có thêm khóa nào

#### Scenario: Chưa đăng nhập Claude Code
- **GIVEN** Claude Code đã cài nhưng chưa đăng nhập
- **WHEN** người dùng bấm thẻ "Claude Code trên máy"
- **THEN** ứng dụng báo "Claude Code chưa đăng nhập" bằng tiếng Việt kèm nút "Đăng nhập", không treo

#### Scenario: Chưa cài Claude Code
- **WHEN** máy không có chương trình `claude`
- **THEN** ứng dụng báo chưa tìm thấy Claude Code kèm liên kết hướng dẫn cài, không tự cài

#### Scenario: Chạy cô lập
- **WHEN** Trợ lý AI gửi một yêu cầu qua Claude Code
- **THEN** chương trình chạy với công cụ tắt, không lưu phiên, không nạp cấu hình riêng của người dùng, trong một thư mục rỗng không còn lại sau đó
- **AND** nội dung tài liệu đi qua stdin, không nằm trên dòng lệnh

#### Scenario: Bấm Dừng khi Claude Code đang trả lời
- **WHEN** người dùng bấm Dừng lúc chương trình chưa trả lời xong
- **THEN** ứng dụng dừng cả cây tiến trình và báo đã dừng trong vài giây
- **AND** không chương trình nào khác của người dùng bị dừng

### Requirement: Dùng gói ChatGPT của người dùng (AI-F01, AI-F02)
Danh sách tài khoản AI SHALL có thẻ "Gói ChatGPT của bạn". Thẻ SHALL có nút "Tiếp tục với ChatGPT" mở trang đăng nhập của OpenAI trong trình duyệt theo luồng "ChatGPT plan usage" của Sign in with ChatGPT (OAuth PKCE S256, `https://auth.openai.com`): lần đầu `client_id=dynamic_agent_client` kèm `agent_name_hint=VietWord`, các lần sau `client_id` OpenAI đã cấp; `ext_agent_host_id` dạng `urn:uuid:` sinh một lần cho máy và giữ lại, không chứa thông tin người dùng; `redirect_uri` là `http://127.0.0.1:<cổng>/auth/callback`; phạm vi `openid profile email offline_access resource.invoke chatgpt.tokens.use.direct`; `resource=https://api.openai.com/v1`; `state`, `nonce`, mã PKCE mới cho mỗi lần. Ứng dụng SHALL chỉ nhận mã có `state` khớp, SHALL dừng khi người dùng từ chối (`error=access_denied`) mà không đổi mã, SHALL từ chối `client_id` khác với mã đã cấp, SHALL không dùng phiên thiếu phạm vi `chatgpt.tokens.use.direct`. Phiên (mã truy cập 1 giờ, mã gia hạn 30 ngày) SHALL nằm trong kho khóa của hệ điều hành; hết hạn thì ứng dụng SHALL tự gia hạn trước khi gửi và lưu mã mới. Yêu cầu SHALL đi tới `POST https://api.openai.com/v1/responses` với `store: false`, `stream: true`, và chỉ coi là xong khi nhận `response.completed`. Hết hạn mức (`subscription_sharing_usage_limit_exceeded`) SHALL báo rõ kèm liên kết "Quản lý hạn mức" (`https://chatgpt.com/settings/usage`), không chuyển sang cách tính tiền khác; tài khoản không đủ điều kiện (`subscription_sharing_user_not_eligible`) SHALL báo cần gói Plus hoặc Pro. Khi đang dùng, ngăn trợ lý SHALL ghi "Đang dùng gói ChatGPT". Nội dung đi tới OpenAI nên vẫn qua hộp thoại đồng ý và lớp che dữ liệu cá nhân; gói không tính theo token nên trần chi phí ngày không chặn. Tài liệu của OpenAI: [ChatGPT plan usage](https://developers.openai.com/siwc/token-sharing-open-source).

#### Scenario: Đăng nhập ChatGPT là dùng
- **GIVEN** người dùng có gói ChatGPT Plus và chưa kết nối tài khoản AI nào
- **WHEN** người dùng bấm "Tiếp tục với ChatGPT", đăng nhập và đồng ý trên trang mở ra, rồi chọn một mô hình
- **THEN** Trợ lý AI trả lời được, người dùng không dán khóa nào, và ngăn trợ lý ghi "Đang dùng gói ChatGPT"

#### Scenario: Người dùng không đồng ý
- **WHEN** trang của OpenAI trả về `error=access_denied`
- **THEN** ứng dụng không đổi mã lấy phiên và báo bằng tiếng Việt

#### Scenario: Phiên hết hạn
- **GIVEN** mã truy cập đã quá 1 giờ
- **WHEN** người dùng gửi yêu cầu
- **THEN** ứng dụng tự gia hạn, yêu cầu đi bằng mã mới, và mã gia hạn mới được lưu thay mã cũ

#### Scenario: Hết hạn mức gói ChatGPT
- **WHEN** OpenAI trả `subscription_sharing_usage_limit_exceeded`, trước hoặc giữa luồng trả lời
- **THEN** ứng dụng báo hết hạn mức kèm địa chỉ quản lý hạn mức, không gửi lại theo cách khác

#### Scenario: Đăng nhập lại dùng mã đã cấp
- **GIVEN** máy đã từng kết nối gói ChatGPT
- **WHEN** người dùng đăng nhập lại
- **THEN** yêu cầu dùng `client_id` đã cấp, không gửi `agent_name_hint`, cùng `ext_agent_host_id` như lần trước
- **AND** kết quả mang `client_id` khác thì bị từ chối

### Requirement: Cấu hình Trợ lý AI chung cho các ứng dụng VietSoft (AI-F01, AI-F07)
Mọi ứng dụng VietSoft SHALL dùng chung một hộp thoại "Cấu hình Trợ lý AI" (cùng bố cục với VietSlide): đầu hộp thoại có biểu tượng bánh răng, tiêu đề, dòng "Chọn nhà cung cấp, mô hình và xác thực khóa API" và nút đóng. Mục "Tài khoản AI của bạn" có nút "Kiểm tra lại" và mỗi tài khoản chạy bằng gói của người dùng là một dòng: "ChatGPT" (theo requirement "Dùng gói ChatGPT của người dùng") và "Claude Code" (theo requirement "Dùng Claude Code đã đăng nhập trên máy"). Mỗi dòng SHALL ghi trạng thái ("Đã đăng nhập", "Chưa đăng nhập", "Chưa cài", "Chưa kết nối", kèm "Đang dùng" cho tài khoản đang dùng) và có đúng một nút cho bước tiếp theo ("Dùng", "Đăng nhập", "Cách cài", "Tiếp tục với ChatGPT"). Tài khoản khác đã kết nối (khóa API, mô hình trên máy, cổng) SHALL hiện thành dòng cùng kiểu, có nút "Dùng" và "Gỡ". Mọi tài khoản đã thêm vào danh sách, ChatGPT và Claude Code cũng vậy, SHALL gỡ được bằng nút "Gỡ"; gỡ Claude Code chỉ bỏ nó khỏi danh sách tài khoản của ứng dụng, không đăng xuất Claude Code. Mục thu gọn "Tùy chọn khác: khóa API, Ollama, OpenRouter" SHALL có ba thẻ dịch vụ Google Gemini, OpenAI, Ollama, ô khóa hoặc mô hình của thẻ đang chọn, và mục "Thiết lập kết nối nâng cao" cho các cách kết nối còn lại. Dòng "Kiểm tra kết nối" SHALL kiểm tra thẻ đang mở, hoặc tài khoản đang dùng khi không mở thẻ nào. "Lưu cấu hình" SHALL dùng mô hình đã chọn rồi đóng hộp thoại; "Hủy" SHALL đóng mà không đổi tài khoản đang dùng. Riêng tư và chi phí, agent bên ngoài, nhật ký AI SHALL mở được từ hộp thoại này. Ngăn Trợ lý AI SHALL có thẻ "Kết nối AI một chạm" khi chưa kết nối (nút "Thiết lập tự động" và "Tùy chọn khác") và thẻ "AI đã kết nối" khi đã kết nối (nút "Kết nối lại" và "Tùy chọn khác"). Gemini CLI và Codex CLI không có dòng riêng (xem ghi chú ở task 1.14). Requirement mới, cần BA duyệt.

#### Scenario: Claude Code đã đăng nhập dùng được bằng một nút
- **GIVEN** máy có Claude Code đã đăng nhập, Trợ lý AI chưa kết nối
- **WHEN** người dùng mở "Cấu hình Trợ lý AI"
- **THEN** dòng "Claude Code" ghi "Đã đăng nhập" kèm nút "Dùng", dòng "ChatGPT" ghi "Chưa kết nối" kèm nút "Tiếp tục với ChatGPT"
- **AND** bấm "Dùng" thì Trợ lý AI dùng Claude Code ngay và dòng ghi "Đang dùng"

#### Scenario: Claude Code chưa cài hoặc chưa đăng nhập
- **WHEN** máy không có Claude Code, hoặc có mà chưa đăng nhập
- **THEN** dòng "Claude Code" ghi "Chưa cài" kèm nút "Cách cài", hoặc "Chưa đăng nhập" kèm nút "Đăng nhập"

#### Scenario: Tùy chọn khác rồi Lưu cấu hình
- **WHEN** người dùng mở "Tùy chọn khác", chọn một cách kết nối, bấm "Kiểm tra kết nối", chọn mô hình và bấm "Lưu cấu hình"
- **THEN** Trợ lý AI dùng mô hình đó và hộp thoại đóng

#### Scenario: Hủy không đổi gì
- **GIVEN** Trợ lý AI đang dùng một tài khoản
- **WHEN** người dùng kiểm tra một cách kết nối khác, chọn mô hình rồi bấm "Hủy"
- **THEN** Trợ lý AI vẫn dùng tài khoản cũ

#### Scenario: Kiểm tra tài khoản đang dùng
- **GIVEN** Trợ lý AI đang dùng một tài khoản và không mở thẻ nào
- **WHEN** người dùng bấm "Kiểm tra kết nối"
- **THEN** dòng kiểm tra ghi "Kết nối tốt" kèm tên tài khoản, hoặc lý do lỗi bằng tiếng Việt

#### Scenario: Kết nối AI một chạm
- **GIVEN** máy có Claude Code đã đăng nhập, Trợ lý AI chưa kết nối
- **WHEN** người dùng bấm "Thiết lập tự động" trên ngăn Trợ lý AI
- **THEN** Trợ lý AI dùng Claude Code và ngăn ghi "AI đã kết nối" kèm tên tài khoản

#### Scenario: Gỡ Claude Code khỏi danh sách tài khoản
- **GIVEN** người dùng đang dùng Claude Code đã đăng nhập trên máy
- **WHEN** người dùng bấm "Gỡ" trên dòng Claude Code
- **THEN** Claude Code không còn trong danh sách tài khoản đã kết nối và không còn là tài khoản đang dùng

#### Scenario: Một chạm khi máy chưa có tài khoản nào
- **GIVEN** máy không có Claude Code và chưa kết nối gói ChatGPT
- **WHEN** người dùng bấm "Thiết lập tự động"
- **THEN** hộp thoại "Cấu hình Trợ lý AI" mở ra và nói chưa tìm thấy tài khoản AI đã đăng nhập trên máy

### Requirement: Mô hình chạy trên máy (AI-F01, AI-F03)
Ứng dụng SHALL tự dò Ollama tại `http://localhost:11434` và LM Studio tại `http://127.0.0.1:1234/v1` khi người dùng chọn "Mô hình trên máy", không cần khóa; mỗi tác vụ AI SHALL khai báo năng lực tối thiểu (gọi công cụ, độ dài ngữ cảnh, đọc ảnh) và tác vụ vượt năng lực mô hình đang chọn SHALL bị làm mờ kèm lý do.

#### Scenario: Ollama đang chạy
- **GIVEN** máy đang chạy Ollama có mô hình `qwen2.5:7b`
- **WHEN** người dùng chọn "Mô hình trên máy"
- **THEN** ứng dụng liệt kê `qwen2.5:7b` mà người dùng không phải gõ địa chỉ
- **AND** khi rút dây mạng, tác vụ "Viết lại đoạn này" vẫn chạy

#### Scenario: Mô hình không đọc được ảnh
- **GIVEN** mô hình đang chọn không hỗ trợ đầu vào ảnh
- **WHEN** người dùng mở menu AI trên một hình trong VietSlide
- **THEN** mục "Gợi ý alt text" bị làm mờ, chú thích "Mô hình đang chọn không đọc được ảnh"

#### Scenario: Chưa cài phần mềm chạy mô hình
- **GIVEN** máy không chạy Ollama hay LM Studio
- **WHEN** người dùng chọn "Mô hình trên máy"
- **THEN** ứng dụng hiện "Không tìm thấy mô hình trên máy" kèm liên kết hướng dẫn cài, không treo

### Requirement: Đồng ý, ước tính chi phí và nhật ký trên máy (AI-F04, AI-F05, AI-F13)
Lần đầu gửi dữ liệu tới một nhà cung cấp ngoài máy, ứng dụng SHALL hỏi đồng ý và nêu rõ dữ liệu đi đâu, xử lý ở nước nào, gói đang dùng có cho nhà cung cấp dùng dữ liệu để huấn luyện không; trước mỗi yêu cầu tới nhà cung cấp tính tiền, ứng dụng SHALL hiện ước tính số token và tiền, và SHALL dừng khi chạm trần chi phí theo ngày người dùng đã đặt; người dùng SHALL xem và xóa được nhật ký AI trên máy (đã gửi gì, cho ai, lúc nào, bao nhiêu token), nhật ký SHALL không được gửi đi.

#### Scenario: Lần đầu gửi ra ngoài máy
- **WHEN** người dùng lần đầu dùng tóm tắt với nhà cung cấp ngoài máy
- **THEN** hộp thoại nêu tên nhà cung cấp, quốc gia xử lý và chính sách huấn luyện của gói
- **AND** chọn "Không đồng ý" thì không có dữ liệu nào được gửi

#### Scenario: Chạm trần chi phí
- **GIVEN** trần chi phí ngày là 20.000 ₫ và người dùng đã dùng 19.500 ₫
- **WHEN** người dùng gửi yêu cầu ước tính 2.000 ₫
- **THEN** ứng dụng không gửi và hiện "Vượt trần chi phí hôm nay", cho phép nâng trần hoặc dùng mô hình trên máy

#### Scenario: Xóa nhật ký
- **WHEN** người dùng chọn "Xóa nhật ký AI"
- **THEN** nhật ký trên máy trống và không còn bản sao trong thư mục tạm

### Requirement: Che dữ liệu cá nhân trên máy (AI-F06)
Khi gửi tới nhà cung cấp ngoài máy, ứng dụng SHALL mặc định thay CCCD, SĐT, email, MST và số tài khoản bằng placeholder ngay trên máy trước khi gửi, kể cả dạng có dấu cách, dấu chấm hoặc tiền tố +84, và SHALL khôi phục ở kết quả hiển thị; với mô hình trên máy, việc che SHALL là tùy chọn.

#### Scenario: Danh sách lớp
- **GIVEN** bảng có cột "SĐT" với giá trị "0912.345.678" và "+84 912 345 679"
- **WHEN** người dùng yêu cầu AI tóm tắt bảng bằng nhà cung cấp ngoài máy
- **THEN** dữ liệu gửi đi không chứa "0912345678" hay "912345679"
- **AND** kết quả hiển thị cho người dùng có số điện thoại thật nếu mô hình nhắc tới

#### Scenario: Mô hình trên máy
- **GIVEN** người dùng dùng mô hình trên máy và tắt tùy chọn che
- **WHEN** gửi cùng bảng đó
- **THEN** dữ liệu không bị thay và không có cảnh báo
