# platform-identity Specification

## Purpose
Đăng nhập, liên kết tài khoản và quản lý phiên dùng chung cho 8 ứng dụng. Tài khoản gốc là VietSoft (nhà cung cấp OIDC, kết nối F-Eco khi có API), liên kết được Google, Microsoft và SSO của trường ([ADR-0006](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0006-dinh-danh-f-eco-oidc.md)).

## Requirements

### Requirement: Đăng nhập bằng tài khoản trường (PLT-ID-01)
Hệ thống SHALL cho người dùng đăng nhập bằng SSO của trường (OIDC hoặc SAML 2.0) mà không cần tạo mật khẩu mới; khi tài khoản bị trường vô hiệu hóa, phiên VietSoft gắn với tài khoản đó SHALL hết hiệu lực ở lần làm mới token kế tiếp.

#### Scenario: Sinh viên đăng nhập lần đầu
- **WHEN** sinh viên chọn "Đăng nhập bằng tài khoản trường" và đăng nhập thành công trên trang của trường
- **THEN** tài khoản VietSoft được tạo, liên kết với tài khoản trường và người dùng vào thẳng ứng dụng

#### Scenario: Tài khoản trường bị vô hiệu hóa
- **GIVEN** trường vô hiệu hóa tài khoản của người dùng
- **WHEN** ứng dụng làm mới token
- **THEN** phiên hết hiệu lực và người dùng được yêu cầu đăng nhập lại

### Requirement: Liên kết Google, Microsoft (PLT-ID-02)
Người dùng SHALL liên kết và bỏ liên kết tài khoản Google, Microsoft trong trang tài khoản; hệ thống SHALL không cho bỏ liên kết phương thức đăng nhập cuối cùng còn lại.

#### Scenario: Liên kết Gmail
- **GIVEN** người dùng đã đăng nhập bằng tài khoản trường
- **WHEN** người dùng liên kết Google và lần sau chọn "Đăng nhập bằng Google"
- **THEN** người dùng vào đúng tài khoản VietSoft cũ, cùng dữ liệu

#### Scenario: Bỏ liên kết phương thức cuối
- **GIVEN** Google là phương thức đăng nhập duy nhất còn lại
- **WHEN** người dùng chọn bỏ liên kết Google
- **THEN** hệ thống từ chối và hướng dẫn thêm passkey hoặc phương thức khác trước

### Requirement: Passkey và xác thực nhiều lớp (PLT-ID-03)
Hệ thống SHALL hỗ trợ passkey (WebAuthn) và ứng dụng OTP làm lớp xác thực thứ hai; khi bật MFA, hệ thống SHALL cấp mã khôi phục dùng một lần.

#### Scenario: Đăng ký passkey
- **WHEN** người dùng thêm passkey trên laptop có Windows Hello
- **THEN** lần đăng nhập sau dùng được passkey thay cho mật khẩu

#### Scenario: Mất thiết bị OTP
- **GIVEN** người dùng mất điện thoại có ứng dụng OTP
- **WHEN** người dùng đăng nhập bằng một mã khôi phục
- **THEN** đăng nhập thành công, mã đó không dùng lại được và hệ thống nhắc thiết lập lại MFA

### Requirement: Đăng nhập một lần giữa các ứng dụng (PLT-ID-04)
Khi người dùng đã đăng nhập ở một ứng dụng VietSoft trên máy, các ứng dụng VietSoft khác trên cùng máy và cùng hồ sơ người dùng hệ điều hành SHALL không hỏi đăng nhập lại; khi đăng xuất, hệ thống SHALL hỏi đăng xuất chỉ ứng dụng này hay tất cả.

#### Scenario: Mở ứng dụng thứ hai
- **GIVEN** người dùng đã đăng nhập VietWord
- **WHEN** người dùng mở VietCell
- **THEN** VietCell ở trạng thái đã đăng nhập cùng tài khoản

#### Scenario: Đăng xuất tất cả
- **WHEN** người dùng đăng xuất trong VietWord và chọn "Tất cả ứng dụng"
- **THEN** VietCell và các ứng dụng khác đang mở chuyển sang trạng thái chưa đăng nhập

### Requirement: Thu hồi phiên từ xa (PLT-ID-05)
Người dùng SHALL xem danh sách thiết bị đang đăng nhập và thu hồi từng phiên hoặc tất cả; phiên bị thu hồi SHALL không truy cập được dữ liệu cloud sau tối đa 5 phút.

#### Scenario: Mất laptop
- **GIVEN** laptop của người dùng bị mất khi đang đăng nhập
- **WHEN** người dùng thu hồi phiên của laptop từ điện thoại
- **THEN** sau tối đa 5 phút, mọi yêu cầu từ laptop tới cloud bị từ chối

#### Scenario: Thu hồi phiên hiện tại
- **WHEN** người dùng chọn "Đăng xuất khỏi mọi thiết bị" từ chính thiết bị đang dùng
- **THEN** thiết bị hiện tại cũng bị đăng xuất sau khi người dùng xác nhận
