## ADDED Requirements

### Requirement: Đăng nhập trên ứng dụng desktop qua trình duyệt hệ thống (PLT-ID-06)
Ứng dụng desktop SHALL đăng nhập theo OIDC Authorization Code + PKCE, mở trang đăng nhập trong trình duyệt mặc định của hệ thống (không nhúng ô mật khẩu trong cửa sổ ứng dụng) và nhận kết quả qua `vietsoft://` hoặc địa chỉ loopback; token SHALL được lưu trong Windows Credential Manager hoặc macOS Keychain, không ghi vào tệp cấu hình.

#### Scenario: Đăng nhập lần đầu
- **WHEN** sinh viên bấm "Đăng nhập" trong VietWord
- **THEN** trình duyệt mặc định mở trang đăng nhập F-Eco
- **AND** sau khi đăng nhập xong, VietWord hiện tên sinh viên mà sinh viên không phải gõ mật khẩu vào cửa sổ VietWord

#### Scenario: Token không nằm trong tệp
- **GIVEN** người dùng đã đăng nhập
- **WHEN** QA tìm chuỗi token trong thư mục cài đặt và thư mục cấu hình của người dùng
- **THEN** không tìm thấy token

#### Scenario: Bỏ dở đăng nhập
- **WHEN** người dùng đóng trình duyệt giữa chừng
- **THEN** ứng dụng quay về trạng thái chưa đăng nhập sau tối đa 5 phút, không treo, tài liệu đang mở vẫn sửa được
