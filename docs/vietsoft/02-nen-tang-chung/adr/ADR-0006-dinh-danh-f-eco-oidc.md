# ADR-0006: Tài khoản VietSoft/F-Eco là định danh gốc; Google, Microsoft, SSO trường là định danh liên kết

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** (phụ thuộc câu trả lời Q1 về F-Eco) |
| Ngày | 07/12/2026 |
| Phạm vi | Mọi app; mục "Đăng nhập bằng tài khoản gmail" (VietBrowser) và "Đăng nhập một lần bằng tài khoản F-Eco" (VietNotion) trong bảng phân công |

## 1. Bối cảnh

Bảng phân công có hai yêu cầu dễ mâu thuẫn: "đăng nhập bằng tài khoản gmail" (tiện cho sinh viên) và định vị "tự chủ" (không phụ thuộc Google). Nếu Google là định danh duy nhất, Google khóa tài khoản thì người dùng mất quyền truy cập dữ liệu trên VietSoft.

## 2. Quyết định

1. **Định danh gốc** là tài khoản VietSoft trên nền F-Eco (giao thức OpenID Connect, app dùng Authorization Code + PKCE).
2. **Định danh liên kết** (federation): SSO của trường (SAML 2.0/OIDC), Google, Microsoft. Người dùng đăng nhập bằng các nhà cung cấp này lần đầu sẽ được tạo tài khoản gốc và liên kết.
3. Mỗi tài khoản gốc luôn có ít nhất một cách đăng nhập không phụ thuộc bên ngoài (passkey hoặc mật khẩu + MFA). Nếu nhà cung cấp liên kết ngừng hoạt động, người dùng vẫn vào được.
4. App desktop dùng được **không cần đăng nhập** cho chức năng soạn thảo cục bộ (trục T3).
5. Quản trị tổ chức: tạo tài khoản hàng loạt (CSV, SCIM), gán nhóm, bắt buộc MFA, thu hồi phiên.
6. VNeID: ghi nhận là hướng tích hợp tương lai cho xác minh danh tính, cần hợp tác với cơ quan quản lý; không thuộc MVP.

## 3. Hệ quả

- Sinh viên đăng nhập bằng tài khoản trường một cú bấm (đáp ứng nhu cầu tiện lợi).
- Cần làm rõ với nhóm F-Eco: F-Eco đã có IdP chưa, hỗ trợ OIDC/SAML/SCIM chưa (câu hỏi Q1).
- Cần trang quản lý phiên và thiết bị trong tài khoản (đáp ứng PLT-SEC-04).

## 4. Yêu cầu kèm theo

| Mã | Yêu cầu |
|---|---|
| PLT-ID-01 | Đăng nhập bằng tài khoản trường qua SSO, không cần tạo mật khẩu mới |
| PLT-ID-02 | Liên kết/bỏ liên kết Google, Microsoft trong trang tài khoản |
| PLT-ID-03 | Passkey (WebAuthn) và MFA (ứng dụng OTP) |
| PLT-ID-04 | Đăng nhập một lần giữa 8 app: đăng nhập ở một app, app khác trên cùng máy không hỏi lại |
| PLT-ID-05 | Thu hồi phiên từ xa; đăng xuất khỏi mọi thiết bị |
