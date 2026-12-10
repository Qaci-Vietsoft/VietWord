## Purpose
Cổng MCP "VietSoft" dùng chung cho 8 ứng dụng để agent bên ngoài (Claude Desktop, Claude Code, Cursor, LM Studio) điều khiển ứng dụng qua lớp lệnh: quy ước tên công cụ, an toàn theo mặc định, thay đổi là đề xuất và hành động nhạy cảm cần người xác nhận (ADR-0012: `02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md`; nguyên tắc AR-01..AR-10 trong VS-DIR-05: `00-dinh-huong/05-ai-native-va-agent-ready.md`).

## ADDED Requirements

### Requirement: Một cổng MCP "VietSoft" cho cả bộ ứng dụng (AI-F10, AR-09)
Hệ thống SHALL cung cấp một mục kết nối MCP tên "VietSoft" để agent bên ngoài (Claude Desktop, Claude Code, Cursor, LM Studio) điều khiển các ứng dụng VietSoft đang cài; công cụ SHALL dùng chung quy ước tên `<app>.<đối tượng>.<hành động>`, ID ổn định của đối tượng và mã lỗi; mỗi ứng dụng SHALL có tài liệu cho agent bằng tiếng Việt và tiếng Anh mô tả các công cụ (AR-08).

#### Scenario: Agent liệt kê công cụ
- **GIVEN** người dùng đã thêm "VietSoft" vào Claude Desktop và đang mở VietWord, VietCell
- **WHEN** agent gọi `tools/list`
- **THEN** danh sách có công cụ của VietWord và VietCell, tên theo dạng `word.paragraph.set_style`, `cell.range.read`

#### Scenario: Chuyển số liệu giữa hai ứng dụng
- **WHEN** agent đọc vùng B2:B13 trong VietCell rồi tạo biểu đồ cột trong slide 4 của VietSlide
- **THEN** biểu đồ trong VietSlide có 12 giá trị khớp vùng B2:B13
- **AND** thay đổi trong VietSlide hiện dưới dạng đề xuất chờ duyệt

#### Scenario: Ứng dụng chưa mở
- **WHEN** agent gọi công cụ của VietPDF trong khi VietPDF chưa chạy
- **THEN** cổng trả lỗi có mã `app_not_running` và thông điệp tiếng Việt, không treo

### Requirement: Cổng MCP an toàn theo mặc định (AI-F10, AR-06)
Cổng MCP SHALL tắt mặc định; khi bật SHALL chỉ nhận kết nối trên máy (stdio hoặc loopback có mã truy cập), SHALL từ chối yêu cầu mang header `Origin` của trình duyệt; agent SHALL chỉ đọc, ghi tệp trong "thư mục agent" người dùng đã chọn; ứng dụng SHALL hiện danh sách agent đang kết nối và cho ngắt từng agent.

#### Scenario: Cổng tắt mặc định
- **GIVEN** người dùng mới cài VietSoft
- **WHEN** một chương trình khác trên máy thử kết nối cổng MCP
- **THEN** kết nối bị từ chối vì cổng chưa bật

#### Scenario: Trang web gọi cổng trên localhost
- **GIVEN** cổng MCP đã bật kiểu loopback
- **WHEN** một trang web đang mở trong trình duyệt gửi yêu cầu tới cổng
- **THEN** yêu cầu bị từ chối vì có `Origin` của trình duyệt

#### Scenario: Ngoài thư mục agent
- **GIVEN** thư mục agent là "D:\Đồ án\AI"
- **WHEN** agent yêu cầu mở "C:\Users\An\Documents\Bảng điểm.xlsx"
- **THEN** cổng từ chối với mã `outside_agent_folder`

### Requirement: Thay đổi của agent là đề xuất, hành động nhạy cảm cần người xác nhận (AR-05, PLT-SEC-07)
Mọi thay đổi do agent thực hiện qua MCP SHALL đi qua lớp lệnh của ứng dụng, hiện dưới dạng theo dõi thay đổi hoặc đề xuất với tác giả "AI (<tên agent>)", và một lô lệnh SHALL là một bước hoàn tác; hành động không hoàn tác được hoặc ra ngoài máy (gửi thư, chia sẻ link, xóa tệp, gửi biểu mẫu, ký số) SHALL chỉ thực hiện sau khi người dùng xác nhận trong giao diện của ứng dụng, không xác nhận qua agent; cổng SHALL giới hạn số lệnh mỗi lô và số lô mỗi phút.

#### Scenario: Agent sửa tài liệu
- **WHEN** agent sửa 5 đoạn trong VietWord qua một lô lệnh
- **THEN** 5 thay đổi hiện dạng theo dõi thay đổi, tác giả "AI (Claude Desktop)"
- **AND** bấm Hoàn tác một lần thì cả 5 thay đổi bị bỏ

#### Scenario: Agent đòi gửi thư
- **WHEN** agent gọi công cụ gửi thư trong VietMail
- **THEN** VietMail hiện hộp thoại xác nhận có người nhận, tiêu đề, nội dung
- **AND** thư chỉ được gửi khi người dùng bấm "Gửi" trong VietMail

#### Scenario: Agent chạy vòng lặp
- **GIVEN** giới hạn là 30 lô mỗi phút
- **WHEN** agent gửi lô thứ 31 trong cùng một phút
- **THEN** cổng trả lỗi `rate_limited` và ứng dụng không thực hiện lô đó
