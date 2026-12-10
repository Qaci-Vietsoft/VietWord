## Purpose
Cài đặt, cập nhật, mở tệp và liên kết giữa các ứng dụng VietSoft bản desktop cho Windows và macOS, phát hành qua Store của viện (ADR-0011: `02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md`). Áp dụng cho cả 8 ứng dụng; VietBrowser tự cập nhật theo cơ chế riêng (BRW-F3.8).

## ADDED Requirements

### Requirement: Cài đặt qua Store của viện (PLT-DSK-01)
Mỗi ứng dụng VietSoft SHALL có bộ cài Windows (.msi hoặc .exe, Windows 10 22H2 trở lên, x64) và macOS (.dmg hoặc .pkg, macOS 13 trở lên, gói universal chạy cả Apple Silicon và Intel) phát hành qua Store của viện; bộ cài Windows SHALL được ký mã, bộ cài macOS SHALL được ký và notarize, để người dùng không phải tắt cảnh báo bảo mật của hệ điều hành khi cài.

#### Scenario: Cài trên Windows
- **GIVEN** máy Windows 11 của sinh viên chưa cài VietSoft
- **WHEN** sinh viên tải VietWord từ Store của viện và chạy bộ cài
- **THEN** SmartScreen không chặn bộ cài với cảnh báo "Unknown publisher"
- **AND** VietWord xuất hiện trong menu Start với tên "VietWord" có dấu đúng

#### Scenario: Cài trên MacBook chip Apple và chip Intel
- **GIVEN** một MacBook Air M2 và một MacBook Pro chip Intel, cùng macOS 13
- **WHEN** người dùng mở tệp .dmg tải từ Store và kéo VietCell vào Applications
- **THEN** cả hai máy mở được VietCell mà Gatekeeper không báo "không xác minh được nhà phát triển"
- **AND** trên máy chip Apple, VietCell chạy native, không qua Rosetta

#### Scenario: Bộ cài bị sửa
- **GIVEN** tệp cài đặt đã bị thay đổi sau khi ký
- **WHEN** người dùng chạy tệp đó
- **THEN** hệ điều hành báo chữ ký không hợp lệ và không cài

### Requirement: Cập nhật có chữ ký (PLT-DSK-02)
Ứng dụng SHALL kiểm tra bản mới khi khởi động và tối đa mỗi 24 giờ; gói cập nhật SHALL được kiểm chữ ký trước khi cài; người dùng SHALL chọn "Cập nhật khi đóng app" hoặc "Để sau", trừ bản vá bảo mật mức nghiêm trọng mà tổ chức đặt là bắt buộc; cập nhật hỏng SHALL quay về bản cũ và không làm mất tài liệu đang mở.

#### Scenario: Có bản mới
- **GIVEN** VietSlide 1.2.0 đang chạy và Store có bản 1.2.1
- **WHEN** người dùng mở VietSlide
- **THEN** thông báo "Đã có VietSlide 1.2.1" hiện kèm danh sách thay đổi bằng tiếng Việt
- **AND** bài trình chiếu đang mở không bị đóng cho tới khi người dùng chọn cập nhật

#### Scenario: Gói cập nhật giả
- **GIVEN** máy nhận một gói cập nhật có chữ ký không khớp khóa phát hành của VietSoft
- **WHEN** trình cập nhật kiểm tra gói
- **THEN** gói bị loại, ứng dụng giữ bản đang dùng
- **AND** nhật ký ghi lý do "chữ ký không hợp lệ"

#### Scenario: Máy phòng lab không có quyền quản trị
- **GIVEN** máy phòng lab do quản trị cài VietSoft cho mọi người dùng và sinh viên không có quyền admin
- **WHEN** có bản mới
- **THEN** sinh viên không thấy lời mời cập nhật
- **AND** quản trị cập nhật được bằng gói cài đặt im lặng (silent install)

### Requirement: Dùng được không cần đăng nhập và không cần mạng (PLT-DSK-03)
Các ứng dụng soạn thảo (VietWord, VietCell, VietSlide, VietPDF) SHALL mở, sửa, lưu tệp trên máy mà không cần đăng nhập và không cần mạng; tính năng cần máy chủ (chia sẻ link, lịch sử trên cloud, AI ngoài máy) SHALL hiện trạng thái "cần mạng" hoặc "cần đăng nhập" thay vì báo lỗi chung.

#### Scenario: Mất mạng khi đang làm bài
- **GIVEN** sinh viên đang sửa "Báo cáo thực tập.docx" trên máy, máy mất Wi-Fi
- **WHEN** sinh viên tiếp tục gõ và bấm Lưu
- **THEN** tệp được lưu bình thường, không có hộp thoại lỗi

#### Scenario: Bấm chia sẻ khi chưa đăng nhập
- **GIVEN** người dùng chưa đăng nhập
- **WHEN** người dùng bấm "Chia sẻ"
- **THEN** ứng dụng đề nghị gửi tệp đính kèm (không cần đăng nhập) hoặc đăng nhập để tạo link
- **AND** không có thông báo lỗi kỹ thuật

### Requirement: Mở tệp bằng đúng ứng dụng (PLT-DSK-04)
Bộ cài SHALL đăng ký loại tệp với hệ điều hành (.docx, .doc, .odt cho VietWord; .xlsx, .xls, .csv, .ods cho VietCell; .pptx, .ppt, .odp cho VietSlide; .pdf cho VietPDF) nhưng SHALL hỏi trước khi đặt VietSoft làm ứng dụng mặc định; ứng dụng SHALL mở đúng tệp được bấm, kể cả khi đường dẫn có dấu tiếng Việt hoặc khoảng trắng.

#### Scenario: Đường dẫn tiếng Việt
- **GIVEN** tệp "D:\Học kỳ 5\Đồ án tốt nghiệp\Báo cáo cuối kỳ.docx"
- **WHEN** người dùng bấm đúp vào tệp trong File Explorer
- **THEN** VietWord mở đúng tệp đó và thanh tiêu đề hiện "Báo cáo cuối kỳ.docx"

#### Scenario: Không chiếm quyền mặc định
- **GIVEN** máy đã đặt Microsoft Word làm ứng dụng mặc định cho .docx
- **WHEN** người dùng cài VietWord và bỏ chọn "Đặt VietWord làm ứng dụng mặc định"
- **THEN** bấm đúp tệp .docx vẫn mở bằng Microsoft Word
- **AND** menu "Open with" có VietWord

### Requirement: Liên kết sâu và chuyển dữ liệu giữa các ứng dụng (PLT-DSK-05)
Ứng dụng SHALL đăng ký giao thức `vietsoft://` để mở đúng ứng dụng tại đúng tài liệu và vị trí (đoạn, ô, slide, trang, thư, sự kiện, trang ghi chú); dữ liệu sao chép giữa các ứng dụng VietSoft SHALL giữ cấu trúc (bảng từ VietCell dán vào VietWord vẫn là bảng, biểu đồ dán vào VietSlide vẫn sửa được dữ liệu) và SHALL có bản chữ thường cho ứng dụng khác; liên kết sâu SHALL không tự thực hiện hành động thay đổi dữ liệu.

#### Scenario: Liên kết tới một ô
- **WHEN** người dùng bấm `vietsoft://cell/open?file=<mã tệp>&sheet=Điểm&cell=D12` trong VietNotion
- **THEN** VietCell mở tệp, chọn trang tính "Điểm" và ô D12

#### Scenario: Dán bảng từ VietCell sang VietWord
- **GIVEN** vùng A1:D20 trong VietCell có tiêu đề "Họ và tên", "Điểm giữa kỳ"
- **WHEN** người dùng sao chép vùng và dán vào VietWord
- **THEN** VietWord tạo bảng 20 hàng 4 cột, chữ tiếng Việt giữ nguyên dấu
- **AND** dán cùng vùng đó vào Notepad cho ra chữ phân cách bằng tab

#### Scenario: Liên kết đòi xóa dữ liệu
- **WHEN** người dùng bấm một liên kết `vietsoft://` có tham số yêu cầu xóa hoặc gửi
- **THEN** ứng dụng chỉ mở tài liệu, không xóa và không gửi gì
