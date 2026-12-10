# Design: platform-add-desktop-distribution-sharing

## Context

Bốn app soạn thảo là soft fork của upstream Rust + egui, chạy native trên Windows và macOS. Upstream đã có CLI xuất PNG/PDF và lớp lệnh dùng chung. VietSoft chưa có thành phần nào cho cài đặt, cập nhật, liên kết loại tệp và chia sẻ. Bối cảnh đầy đủ ở [ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md) và [VS-ARC-04](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md).

## Goals / Non-Goals

**Goals:** một cách cài, cập nhật, mở tệp và chia sẻ cho cả 8 app; chạy được hoàn toàn offline; chuẩn bị sẵn chỗ cho link VietSoft ở Beta.

**Non-Goals:** bản web, bản di động, máy chủ chia sẻ (change riêng).

## Decisions

### D1. Đóng gói
- Windows: MSI (WiX) cho quản trị cài hàng loạt, kèm bộ cài .exe cho người dùng. Ký bằng chứng thư OV/EV, có dấu thời gian.
- macOS: `.app` universal (`lipo` hai bản build `aarch64` và `x86_64`), ký Developer ID, notarize bằng `notarytool`, đóng `.dmg`.
- Phương án khác: MSIX. Chưa chọn vì Store của viện có thể chưa nhận MSIX (DQ1).

### D2. Cập nhật
- Nếu Store hỗ trợ cập nhật: dùng cơ chế của Store.
- Nếu không: trình cập nhật trong `vs-desktop`, đọc tệp kê khai ký bằng khóa Ed25519 của VietSoft, tải gói, kiểm chữ ký, cài khi app đóng. Giữ bản cũ để quay lui.
- Tổ chức đặt chính sách qua registry/GPO (Windows) hoặc configuration profile (macOS): tắt lời mời cập nhật, bắt buộc bản vá.

### D3. `vietsoft://` và liên kết sâu
- Dạng: `vietsoft://<app>/open?file=<mã>&<vị trí>`. Vị trí dùng ID ổn định của đối tượng (AR-02).
- Liên kết sâu chỉ có động từ `open`. Mọi tham số khác bị bỏ qua và ghi nhật ký (PLT-DSK-05).
- Windows: khóa registry `HKCU\Software\Classes\vietsoft`. macOS: `CFBundleURLTypes`. Một app nhận rồi chuyển cho app đúng nếu cần.

### D4. Clipboard định dạng chung
Ghi đồng thời ba dạng: định dạng nội bộ VietSoft (giữ cấu trúc), HTML, chữ thường. Dán từ VietSoft sang VietSoft dùng dạng nội bộ.

### D5. Menu chia sẻ chung
`vs-share` cung cấp một menu cho 8 app. Mỗi bậc là một "nhà cung cấp" khai báo trạng thái (có, cần đăng nhập, tổ chức tắt, chưa có ở bản này). Thư mục đồng bộ được dò theo đường dẫn chuẩn của OneDrive và Google Drive for desktop.

### D6. Đăng nhập desktop
OIDC Authorization Code + PKCE theo RFC 8252: trình duyệt hệ thống, redirect về loopback `127.0.0.1:<cổng ngẫu nhiên>` hoặc `vietsoft://auth`. Token trong keychain hệ điều hành (crate `keyring`).

### D7. Vị trí mã

| Thành phần | Nơi |
|---|---|
| `vs-desktop` (loại tệp, giao thức, cập nhật, chính sách) | crate mới trong repo nền tảng |
| `vs-share` | crate mới, giao diện dùng `vs-ui` |
| Kịch bản đóng gói, ký | `packaging/` trong từng repo app, dùng chung template |

## License của phụ thuộc mới

| Phụ thuộc | License | Ghi chú |
|---|---|---|
| WiX Toolset | MS-RL | Chỉ dùng lúc build, không phân phối kèm |
| `keyring` (crate) | MIT/Apache-2.0 | |
| `ed25519-dalek` | BSD-3-Clause | Kiểm chữ ký gói cập nhật |

## Hiệu năng trên máy chuẩn (i5 thế hệ 10, 8 GB RAM)

| Chỉ số | Ngưỡng |
|---|---|
| Kiểm tra bản mới khi khởi động | Chạy nền, không làm chậm mở app quá 50 ms |
| Mở app từ liên kết sâu tới đúng vị trí | ≤ 3 giây với tài liệu 50 trang khi app chưa chạy |
| Dò thư mục đồng bộ khi mở menu Chia sẻ | ≤ 100 ms |

## Risks / Trade-offs

- Trình cập nhật riêng là thêm một thành phần phải bảo trì. Bỏ được nếu Store hỗ trợ cập nhật.
- Gói universal to gấp đôi. Tách hai gói nếu Store phân biệt được chip.

## Migration Plan

Change mới, không có dữ liệu cũ. Bản MVP dùng S0–S2; khi máy chủ chia sẻ sẵn sàng, bật S3 bằng cờ tính năng.

## Open Questions

- DQ1–DQ6 trong [VS-ARC-04 §7](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md#7-câu-hỏi-cần-trả-lời).
