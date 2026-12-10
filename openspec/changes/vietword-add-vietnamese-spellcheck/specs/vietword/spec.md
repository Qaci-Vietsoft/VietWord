## MODIFIED Requirements

### Requirement: Chính tả tiếng Việt (WRD-F5.1)
Hệ thống SHALL gạch chân từ sai chính tả tiếng Việt trong đoạn có ngôn ngữ tiếng Việt, SHALL đưa tối đa 5 gợi ý sửa theo thứ tự khả năng, SHALL hoạt động khi không có mạng và không gửi nội dung tài liệu ra khỏi máy, SHALL không làm chậm thao tác gõ, và SHALL bỏ qua URL, email, đường dẫn tệp, đoạn mã, từ viết hoa toàn bộ và từ có chữ số.

#### Scenario: Lỗi phụ âm đầu thường gặp
- **GIVEN** đoạn văn tiếng Việt chứa "sử lý số liệu" và "chuẩn đoán bệnh"
- **WHEN** kiểm tra chính tả chạy
- **THEN** "sử lý" được gạch chân với gợi ý đầu tiên "xử lý"
- **AND** "chuẩn đoán" được gạch chân với gợi ý đầu tiên "chẩn đoán"

#### Scenario: Âm tiết không tồn tại
- **GIVEN** người dùng gõ "nghành"
- **WHEN** kiểm tra chính tả chạy
- **THEN** "nghành" được gạch chân với gợi ý "ngành"

#### Scenario: Tên riêng và thuật ngữ
- **GIVEN** đoạn văn chứa "Rust", "egui" và "Nguyễn Văn Tèo"
- **WHEN** người dùng chọn "Thêm vào từ điển" cho "egui"
- **THEN** "egui" không bị gạch chân nữa trong mọi tài liệu của người dùng đó
- **AND** tên riêng viết hoa đúng quy tắc âm tiết không bị gạch chân

#### Scenario: Không có mạng
- **GIVEN** máy không có kết nối mạng
- **WHEN** người dùng gõ "sử lý"
- **THEN** từ vẫn được gạch chân và có gợi ý

#### Scenario: Đoạn tiếng Anh xen kẽ
- **GIVEN** tài liệu có một đoạn tiếng Anh giữa các đoạn tiếng Việt
- **WHEN** kiểm tra chính tả chạy
- **THEN** đoạn tiếng Anh được kiểm tra bằng từ điển tiếng Anh, không bị gạch chân toàn bộ

#### Scenario: Vùng không phải văn xuôi
- **GIVEN** đoạn văn tiếng Việt chứa "https://fpt.edu.vn/tuyen-sinh", "sv123@example.com", "CNTT", "IoT2026" và một khối mã
- **WHEN** kiểm tra chính tả chạy
- **THEN** không mục nào trong số đó bị gạch chân

#### Scenario: Tài liệu dài
- **GIVEN** tài liệu 100 trang vừa được mở trên máy chuẩn
- **WHEN** kiểm tra chính tả chạy nền
- **THEN** toàn bộ tài liệu được kiểm tra trong ≤ 10 giây
- **AND** độ trễ từ lúc gõ phím đến lúc hiện chữ trong thời gian đó vẫn đạt p95 ≤ 16 ms (PLT-NFR-02)

#### Scenario: Không có nội dung rời khỏi máy
- **WHEN** quan sát lưu lượng mạng trong lúc kiểm tra chính tả một tài liệu
- **THEN** không có yêu cầu mạng nào chứa nội dung tài liệu

## ADDED Requirements

### Requirement: Nhận diện ngôn ngữ theo đoạn (WRD-F5.3)
Hệ thống SHALL tự xác định ngôn ngữ (tiếng Việt hoặc tiếng Anh) cho từng đoạn chưa được người dùng gán ngôn ngữ, SHALL kiểm tra chính tả đoạn bằng từ điển của ngôn ngữ đó, và SHALL tôn trọng ngôn ngữ người dùng gán thủ công.

#### Scenario: Đoạn tiếng Việt có thuật ngữ tiếng Anh
- **GIVEN** đoạn văn tiếng Việt "Nhóm em dùng framework React và database PostgreSQL"
- **WHEN** kiểm tra chính tả chạy
- **THEN** đoạn được xác định là tiếng Việt
- **AND** "framework", "React", "database", "PostgreSQL" không bị gạch chân vì có trong từ điển tiếng Anh hoặc là tên riêng viết hoa

#### Scenario: Tiếng Việt không dấu
- **GIVEN** đoạn văn gõ không dấu "toi di hoc" do người dùng quên bật bộ gõ
- **WHEN** kiểm tra chính tả chạy
- **THEN** đoạn không bị coi là tiếng Anh sai chính tả toàn bộ
- **AND** hệ thống hiển thị gợi ý "Đoạn này có vẻ là tiếng Việt không dấu"

#### Scenario: Người dùng gán ngôn ngữ thủ công
- **GIVEN** người dùng gán ngôn ngữ "Tiếng Anh" cho một đoạn có vài từ tiếng Việt
- **WHEN** kiểm tra chính tả chạy
- **THEN** đoạn được kiểm tra bằng từ điển tiếng Anh, hệ thống không tự đổi lại

### Requirement: Từ điển cá nhân (WRD-F5.1)
Người dùng SHALL thêm, xóa và xuất danh sách từ trong từ điển cá nhân; khi đăng nhập, từ điển cá nhân SHALL được đồng bộ giữa các máy của người dùng qua tài khoản VietSoft và được mã hóa khi lưu trên máy chủ.

#### Scenario: Đồng bộ sang máy khác
- **GIVEN** người dùng thêm "egui" vào từ điển cá nhân trên laptop
- **WHEN** người dùng đăng nhập VietWord trên máy phòng lab
- **THEN** "egui" không bị gạch chân trên máy phòng lab

#### Scenario: Xóa từ đã thêm nhầm
- **GIVEN** người dùng đã thêm nhầm "sử lý" vào từ điển cá nhân
- **WHEN** người dùng xóa "sử lý" trong trang quản lý từ điển
- **THEN** "sử lý" lại được gạch chân với gợi ý "xử lý"

#### Scenario: Không đăng nhập
- **GIVEN** người dùng dùng VietWord không đăng nhập
- **WHEN** người dùng thêm từ vào từ điển cá nhân
- **THEN** từ được lưu trên máy và hoạt động bình thường, không có yêu cầu đồng bộ nào được gửi
