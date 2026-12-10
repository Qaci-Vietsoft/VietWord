# ADR-0008: VietBrowser là bản fork Chromium theo mô hình lớp patch (kiểu Brave)

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | VietBrowser |

## 1. Bối cảnh

Không có app ArtCraft tương ứng. Tự viết engine trình duyệt là không khả thi. Người dùng Việt Nam cần tương thích tối đa với web ngân hàng, cổng dịch vụ công, hệ thống học tập. Statcounter tháng 10/2026: Chrome chiếm 82,04% desktop tại Việt Nam, nên web Việt Nam được tối ưu cho Chromium.

## 2. Phương án

| Phương án | Ưu | Nhược | Đánh giá |
|---|---|---|---|
| **A. Fork Chromium, lớp patch (như Brave: `brave-core` ghi đè qua thư mục `chromium_src`)** | Tương thích web cao nhất; tái dùng adblock-rust (MPL-2.0) và nhiều ý tưởng của Brave; Cốc Cốc, Edge, Brave đều đi đường này | Build rất nặng (hàng giờ trên máy 32 nhân, >100 GB); phải theo kịp bản vá bảo mật hằng tuần của Chrome | **Chọn** |
| B. Fork Firefox/Gecko (như Zen) | Engine độc lập với Google; MPL-2.0 | Tương thích web VN thấp hơn; ít nhân lực Gecko | Dự phòng |
| C. Bọc WebView hệ thống (WebView2, WKWebView) | Rất nhanh để làm | Phụ thuộc Microsoft/Apple; không kiểm soát engine; không đạt tự chủ | Loại |
| D. Servo / Ladybird | Engine mới, Rust (Servo) | Chưa đủ tương thích cho người dùng phổ thông năm 2026 | Theo dõi dài hạn |

## 3. Quyết định

**A**, với các cam kết vận hành:

| Mã | Cam kết |
|---|---|
| BRW-OPS-01 | Bản vá bảo mật Critical của Chromium được phát hành trong VietBrowser ≤ 72 giờ sau Chrome; High ≤ 7 ngày |
| BRW-OPS-02 | Theo Chrome stable mỗi bản lớn (~4 tuần), chậm tối đa 2 tuần |
| BRW-OPS-03 | Hạ tầng build riêng (máy build mạnh, cache build phân tán); thời gian build bản phát hành ≤ 6 giờ |
| BRW-OPS-04 | Gỡ các dịch vụ gửi dữ liệu về Google không cần thiết (tham khảo các patch của ungoogled-chromium, Brave), thay bằng dịch vụ VietSoft hoặc tắt |
| BRW-OPS-05 | Phần tùy biến (giao diện, Store, trợ lý AI, chặn quảng cáo, chống lừa đảo) nằm trong lớp patch, không sửa trực tiếp mã Chromium khi tránh được |

## 4. Hệ quả

- VietBrowser là app tốn chi phí vận hành nhất trong bộ. Cần ít nhất 1 người chuyên trách build/release ngoài 2 PIC.
- Chu kỳ phát hành của VietBrowser tách riêng khỏi các app khác.
- Không thể là "100% mã của FPT", nhưng đáp ứng trục T1 (FPT tự build, tự vá, tự phát hành).
- Cần đánh giá rủi ro pháp lý và kỹ thuật của các dịch vụ Google bị gỡ (Safe Browsing, đồng bộ) và thay thế tương ứng (xem PRD VietBrowser).
