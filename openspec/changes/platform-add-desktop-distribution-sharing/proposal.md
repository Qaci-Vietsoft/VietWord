# platform-add-desktop-distribution-sharing

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `platform-add-desktop-distribution-sharing` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | Tech Lead, KhoaHLD (BA viết bản phác thảo) |
| Dòng trong sheet | Nền tảng chung: "Cài đặt, cập nhật qua Store của viện", "Đăng nhập", "Chia sẻ bằng link", "Liên kết giữa các app" ([bảng QACI](../../../03-ung-dung/02-tinh-nang-format-qaci.xlsx)) |
| Căn cứ | [ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md), [VS-ARC-04](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md) |
| Persona | P1 Sinh viên (cài trên laptop cá nhân, gửi bài cho nhóm); P3 Giảng viên (mở link khi chưa cài app); P5 Quản trị (máy phòng lab) |
| Trục tự chủ | T3 (chạy offline, không bắt buộc đăng nhập); T2 (máy chủ chia sẻ đặt tại Việt Nam) |
| Cần threat model | Không ở change này. Link chia sẻ có rủi ro lộ dữ liệu nhưng máy chủ chỉ làm ở Beta; threat model riêng sẽ đi kèm change dựng máy chủ chia sẻ. Ba rủi ro đã viết thành scenario: gói cập nhật giả, liên kết `vietsoft://` đòi hành động, link đã thu hồi |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Hướng mới là làm app desktop cho Windows và macOS trước, phát hành qua Store của viện ([ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md)). Spec hiện hành chưa có requirement nào cho việc cài, cập nhật, mở tệp, liên kết giữa app, và chưa nói chia sẻ hoạt động thế nào khi chưa có bản web. Không có các requirement này thì mỗi app tự làm một kiểu, và QA không có tiêu chí kiểm tra trên máy Mac.

## What Changes

- Thêm capability mới `platform-desktop`: cài qua Store có ký mã, cập nhật có chữ ký, dùng được không cần đăng nhập và mạng, liên kết loại tệp, giao thức `vietsoft://` và clipboard định dạng chung.
- Thêm capability mới `platform-sharing`: các bậc chia sẻ S0–S3 hiện rõ trong nút "Chia sẻ"; link VietSoft mở thẳng app hoặc trang xem trước; đồng bộ khi mở từ link.
- Sửa `platform-identity`: thêm requirement đăng nhập trên app desktop qua trình duyệt hệ thống (OIDC + PKCE).
- Số liệu **cần PO và Tech Lead chốt ở Cổng 1**: hệ điều hành tối thiểu (Windows 10 22H2, macOS 13); chu kỳ kiểm tra cập nhật 24 giờ.

## Capabilities

### New Capabilities

- `platform-desktop`: cài đặt, cập nhật, mở tệp và liên kết giữa các app desktop.
- `platform-sharing`: các bậc chia sẻ và link VietSoft.

### Modified Capabilities

- `platform-identity`: thêm PLT-ID-06.

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Crate mới `vs-desktop` (đăng ký loại tệp, `vietsoft://`, cập nhật); `vs-share` (menu chia sẻ chung). Định dạng clipboard chung dùng lại định dạng nội bộ của craft-libs |
| Hạ tầng | Chứng thư ký mã Windows (OV hoặc EV); tài khoản Apple Developer cho notarize; máy build macOS trong CI |
| Máy chủ | Chỉ cần từ Beta: lưu trữ, quyền, dựng bản xem trước (dùng CLI xuất PNG/PDF của upstream) |
| App | 8 app dùng chung; VietBrowser tự cập nhật theo cơ chế của Chromium (BRW-F3.8) nên chỉ áp dụng PLT-DSK-01, PLT-DSK-04, PLT-DSK-05 |
| Tài liệu người dùng | Hướng dẫn cài trên Windows và macOS, cách chia sẻ theo từng bậc |

## Ngoài phạm vi

- Bản web (WASM) và bản di động: dời sang GA theo ADR-0011.
- Cộng tác thời gian thực (S4): thuộc change riêng từng app (VietNotion từ MVP, các app khác GA).
- Máy chủ chia sẻ (API, lưu trữ, quyền): change riêng ở Beta, có threat model.
- Store trên Linux.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Store của viện chưa hỗ trợ macOS hoặc tự cập nhật (DQ1, DQ3) | Hỏi đơn vị quản lý Store trước Cổng 1; nếu không có, dùng trình cập nhật riêng có chữ ký (PLT-DSK-02) |
| Chưa có chứng thư ký mã, SmartScreen chặn bộ cài (DQ2) | Mua chứng thư trước bản Beta nội bộ; ghi rõ trong kế hoạch |
| Máy chủ chia sẻ trễ khiến S3 không có ở Beta | S0–S2 không cần máy chủ; nút chia sẻ ghi rõ bậc nào đang có (PLT-SHR-01) |
| Gói universal macOS làm tăng gấp đôi dung lượng | Chấp nhận ở MVP; đo dung lượng trong CI |
