## ADDED Requirements

### Requirement: Tệp gần đây (WRD-F10.8)
Hệ thống SHALL liệt kê tối đa 10 tệp mở hoặc lưu gần nhất, tệp mới nhất đứng đầu, kèm thư mục của mỗi tệp; danh sách SHALL còn khi mở lại VietWord, SHALL hiện một tệp một lần dù tên ở dạng NFC hay NFD, và người dùng SHALL xóa được danh sách. Trước khi mở một tệp khác, hệ thống SHALL hỏi lưu nếu tài liệu đang mở có thay đổi chưa lưu.

#### Scenario: Mở lại tệp gần đây
- **GIVEN** người dùng đã mở "Kế hoạch.docx" rồi "Báo cáo.docx" và đóng VietWord
- **WHEN** người dùng mở VietWord và bấm Tệp › Gần đây
- **THEN** danh sách có "Báo cáo.docx" rồi "Kế hoạch.docx", mỗi tệp một dòng
- **AND** bấm "Kế hoạch.docx" thì tệp mở ra

#### Scenario: Tệp gần đây không còn
- **GIVEN** "Báo cáo.docx" có trong danh sách nhưng đã bị xóa hoặc chuyển chỗ
- **WHEN** người dùng bấm tên tệp
- **THEN** VietWord báo tệp không còn ở chỗ cũ và bỏ tệp khỏi danh sách
- **AND** tài liệu đang mở không đổi

#### Scenario: Mở tệp gần đây khi có thay đổi chưa lưu
- **GIVEN** tài liệu đang mở có chữ mới gõ, chưa lưu
- **WHEN** người dùng bấm một tệp trong danh sách
- **THEN** VietWord hỏi Lưu, Không lưu hay Hủy
- **AND** bấm Hủy thì chữ mới gõ còn nguyên

## MODIFIED Requirements

### Requirement: Xuất PDF (WRD-F10.3)
Hệ thống SHALL xuất PDF có chữ chọn và tìm được (kể cả chữ tiếng Việt có dấu), có bookmark theo cấu trúc tiêu đề và giữ liên kết; PDF SHALL có đúng số trang, chỗ ngắt dòng, bảng, ảnh, đầu trang, chân trang và chú thích như trên màn hình, và không nội dung nào vượt ra ngoài trang.

#### Scenario: Tìm chữ có dấu trong PDF đã xuất
- **GIVEN** báo cáo có cụm "phương pháp nghiên cứu"
- **WHEN** xuất PDF và mở bằng một trình đọc PDF khác
- **THEN** tìm "phương pháp" ra kết quả
- **AND** sao chép đoạn văn ra cho chữ Unicode đúng, không vỡ dấu

#### Scenario: Bookmark và liên kết mục lục
- **GIVEN** báo cáo có 5 chương, mỗi chương có mục con, và mục lục tự động
- **WHEN** xuất PDF
- **THEN** PDF có bookmark cho 5 chương và các mục con
- **AND** bấm một dòng trong mục lục chuyển tới đúng trang

#### Scenario: Giữ nguyên bố cục
- **GIVEN** báo cáo có chữ, bảng, ảnh, đầu trang, số trang và chú thích cuối trang
- **WHEN** người dùng bấm Xuất PDF ở bất kỳ mức thu phóng nào
- **THEN** PDF có đúng số trang ghi ở thanh trạng thái, mỗi trang có đúng chữ của trang đó trên màn hình
- **AND** bảng và ảnh nằm đúng chỗ, không vượt lề
