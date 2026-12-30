# Tasks: platform-add-desktop-distribution-sharing

> Mỗi task nhỏ hơn 1 ngày công. PIC: Tech Lead, KhoaHLD. Đánh dấu `[x]` khi xong, kèm link pull request.

## 1. Chuẩn bị

- [ ] 1.1 Hỏi đơn vị quản lý Store về macOS, MSIX, tự cập nhật (DQ1, DQ3); ghi câu trả lời vào VS-ARC-04
- [ ] 1.2 Lập yêu cầu mua chứng thư ký mã Windows và tài khoản Apple Developer (DQ2)
- [x] 1.3 Thêm máy build macOS vào CI — *VietWord, nhánh `feat/macos-release`: `.github/workflows/release.yml` build và chạy test trên máy Windows, macOS và Linux của GitHub mỗi lần đẩy lên `main` hay nhánh làm việc*

## 2. Đóng gói và cài đặt (PLT-DSK-01)

- [ ] 2.1 Template WiX cho MSI và bộ cài .exe, ký kèm dấu thời gian
- [ ] 2.2 Build universal macOS, ký, notarize, đóng .dmg — *một phần, VietWord: build universal và đóng .dmg (`tools/macos/package.sh`), chỉ ký ad hoc; chờ tài khoản Apple Developer để ký và notarize*
- [ ] 2.3 Test "Cài trên Windows", "Cài trên MacBook chip Apple và chip Intel", "Bộ cài bị sửa"

## 3. Cập nhật (PLT-DSK-02)

- [ ] 3.1 Tệp kê khai bản phát hành ký Ed25519 và trình kiểm chữ ký
- [ ] 3.2 Luồng tải, cài khi đóng app, quay lui bản cũ
- [ ] 3.3 Đọc chính sách tổ chức từ registry/GPO và configuration profile
- [ ] 3.4 Test "Có bản mới", "Gói cập nhật giả", "Máy phòng lab không có quyền quản trị"

## 4. Offline, loại tệp, liên kết sâu (PLT-DSK-03..05)

- [ ] 4.1 Trạng thái "cần mạng", "cần đăng nhập" trong `vs-ui`; test các scenario của PLT-DSK-03 (2)
- [ ] 4.2 Đăng ký loại tệp, hỏi đặt mặc định; test "Đường dẫn tiếng Việt", "Không chiếm quyền mặc định"
- [ ] 4.3 Đăng ký `vietsoft://`, bộ phân tích chỉ nhận `open`; test "Liên kết tới một ô", "Liên kết đòi xóa dữ liệu"
- [ ] 4.4 Clipboard ba dạng; test "Dán bảng từ VietCell sang VietWord"

## 5. Chia sẻ (PLT-SHR-01..03)

- [ ] 5.1 `vs-share`: menu chung, trạng thái từng bậc, dò thư mục đồng bộ; test các scenario của PLT-SHR-01 (2)
- [ ] 5.2 Khung client cho link VietSoft sau cờ tính năng; test PLT-SHR-02 bằng máy chủ giả (4)
- [ ] 5.3 Bản tạm offline và phát hiện xung đột; test các scenario của PLT-SHR-03 (2)

## 6. Đăng nhập (PLT-ID-06)

- [ ] 6.1 OIDC + PKCE qua trình duyệt hệ thống, redirect loopback và `vietsoft://auth`
- [ ] 6.2 Lưu token trong keychain; test các scenario của PLT-ID-06 (3)

## 7. Tài liệu

- [ ] 7.1 Hướng dẫn tiếng Việt: cài trên Windows và macOS, gỡ cài, cách chia sẻ theo từng bậc
