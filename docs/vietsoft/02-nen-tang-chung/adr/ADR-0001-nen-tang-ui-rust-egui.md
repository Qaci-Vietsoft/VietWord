# ADR-0001: Dùng Rust + egui/wgpu làm nền giao diện cho các app (trừ VietBrowser)

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** (cột Technical trong bảng phân công đã chọn hướng này cho VietCell, VietSlide; ADR này chính thức hóa cho cả bộ) |
| Ngày | 07/12/2026 |
| Người đề xuất | BA (tổng hợp từ cột Technical của HuyNV99, LongTG) |
| Người quyết định | Tech Lead |
| Cập nhật | 07/12/2026: theo [ADR-0011](ADR-0011-desktop-first-windows-macos.md), MVP chỉ phát hành desktop Windows/macOS; yêu cầu "chạy web từ cùng mã nguồn" giữ làm định hướng, bản web dời GA |
| Phạm vi | VietWord, VietCell, VietSlide, VietPDF, VietMail, VietCalendar, VietNotion |

## 1. Bối cảnh

Cần chọn một nền giao diện chung cho 7 app (VietBrowser là ngoại lệ vì dùng Chromium). Yêu cầu: chạy native trên Windows/macOS/Linux, chạy trên web từ cùng mã nguồn, nhẹ trên máy sinh viên, và tận dụng được mã ArtCraft.

## 2. Tiêu chí

| Mã | Tiêu chí | Trọng số |
|---|---|---|
| TC1 | Dùng lại được mã ArtCraft (4 app văn phòng) | 30% |
| TC2 | Hiệu năng trên máy chuẩn/máy tối thiểu | 20% |
| TC3 | Một mã nguồn cho desktop và web | 15% |
| TC4 | Tự chủ (không phụ thuộc runtime đóng hoặc của một hãng) | 10% |
| TC5 | Trợ năng và IME tiếng Việt | 15% |
| TC6 | Đội ngũ học được nhanh, có nhiều người biết | 10% |

## 3. Phương án

| Phương án | TC1 | TC2 | TC3 | TC4 | TC5 | TC6 | Điểm |
|---|---|---|---|---|---|---|---|
| **A. Rust + egui/wgpu (như ArtCraft)** | 5 | 5 | 5 | 5 | 3 | 2 | **4,4** |
| B. Tauri (Rust lõi + giao diện web React) | 2 | 3 | 4 | 3 | 4 | 4 | 3,1 |
| C. Electron + TypeScript | 1 | 2 | 4 | 3 | 4 | 5 | 2,6 |
| D. Flutter (Dart) | 1 | 4 | 4 | 4 | 4 | 3 | 2,9 |
| E. Qt (C++/QML) | 1 | 4 | 2 | 3 | 5 | 2 | 2,5 |

Thang 1–5, điểm = tổng (điểm × trọng số).

**Ghi chú:**
- A: egui là immediate-mode GUI, vẽ bằng GPU, biên dịch được sang WASM. ArtCraft đã chứng minh làm được app văn phòng hoàn chỉnh bằng egui. Điểm yếu: trợ năng dựa trên AccessKit còn đang trưởng thành; IME tiếng Việt cần kiểm chứng (README GridCraft cũng ghi nhận lỗi driver đồ họa trên một số máy).
- B, C: giao diện web quen thuộc, trợ năng tốt nhờ trình duyệt, nhưng phải viết lại toàn bộ giao diện ArtCraft và nặng hơn (C).

## 4. Quyết định

Chọn **A. Rust + egui/wgpu**, dùng lại `craft-ui` và các crate giao diện của craft-libs để 7 app có cùng giao diện, phím tắt và hành vi.

## 5. Hệ quả

**Tích cực:** Kế thừa ngay 4 app; hiệu năng cao; bản web từ cùng mã; không phụ thuộc Chromium/Electron cho app văn phòng; dùng chung crate Rust với backend nếu backend cũng dùng Rust.

**Tiêu cực, chấp nhận:**
- Rust khó với thực tập sinh: cần kế hoạch đào tạo 2 tuần (Rust Book, khóa egui) và cặp đôi lập trình với người đã biết.
- Trợ năng và IME là rủi ro phải kiểm chứng ngay, không chờ đến beta.
- Bản web WASM có kích thước tải lớn; cần tối ưu (tách module, nén, cache).

**Việc phải làm ngay:**

| Mã | Việc | Người làm | Hạn |
|---|---|---|---|
| SPK-PLT-01 | Spike ma trận bộ gõ tiếng Việt trên WordCraft và GridCraft (desktop + web) | LamTHH, HuyNV99 | Tuần 2 |
| SPK-PLT-02 | Spike trợ năng: NVDA + Narrator đọc ribbon và nội dung WordCraft | LongTG | Tuần 3 |
| SPK-PLT-03 | Đo khởi động, bộ nhớ, khung hình trên máy tối thiểu ở phòng lab | trinm94 | Tuần 2 |

## 6. Điều kiện xem lại quyết định

Nếu SPK-PLT-01 cho thấy lỗi bộ gõ không sửa được trong egui/winit trong 4 tuần, xem xét phương án B cho riêng ba app xây mới (Mail, Calendar, Notion).
