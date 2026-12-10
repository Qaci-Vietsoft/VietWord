# ADR-0007: Gom xử lý tiếng Việt vào crate dùng chung `vs-text-vi`, dựa trên ICU4X và encoding_rs

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | Mọi app |
| Spec | `openspec/specs/platform-vietnamese-text/spec.md` |

## 1. Bối cảnh

Mọi app cần cùng một bộ xử lý tiếng Việt: chuẩn hóa, tìm không dấu, sắp xếp, chuyển mã cũ, đọc số. Nếu mỗi app tự làm, "Nguyễn" sẽ được sắp xếp khác nhau ở VietCell và VietNotion.

## 2. Quyết định

Tạo crate `vs-text-vi` (Rust, chạy cả native và WASM) với các module:

| Module | Chức năng | Nền tảng đề xuất | Ghi chú kỹ thuật cho dev |
|---|---|---|---|
| `normalize` | Chuyển về NFC; phát hiện NFD | ICU4X `icu_normalizer` | Gọi ở mọi điểm nhận chữ: dán, mở file, nhận từ bộ gõ |
| `fold` | Gập dấu để tìm kiếm: NFD → bỏ dấu kết hợp → đ/Đ → d/D → chữ thường | Tự viết (nhỏ) | Giữ thêm khóa có dấu để xếp hạng khớp đúng dấu lên trước |
| `collate` | So sánh theo thứ tự tiếng Việt | ICU4X `icu_collator` với locale `vi` | Không tự viết bảng thứ tự |
| `names` | Tách họ, đệm, tên; khóa sắp xếp theo tên | Tự viết | Xử lý họ kép (ví dụ "Tôn Nữ", "Công Tằng Tôn Nữ") bằng danh sách cấu hình được; người dùng chỉnh tay khi tách sai |
| `numwords` | Đọc số thành chữ: "1.250.000" → "Một triệu hai trăm năm mươi nghìn" | Tự viết | Tùy chọn "nghìn"/"ngàn", "linh"/"lẻ", "mươi"/"mười", đơn vị tiền tệ, chữ hoa đầu câu; số âm và số thập phân |
| `legacy` | Giải mã/mã hóa TCVN3 (ABC), VNI, VIQR, VISCII; Windows-1258 | `encoding_rs` cho Windows-1258 (có trong chuẩn WHATWG); bảng ánh xạ tự xây cho TCVN3, VNI | **Windows-1258 dùng dấu thanh tổ hợp**: giải mã xong phải chuẩn hóa NFC. Font TCVN3/VNI trong docx: chuyển cả chữ lẫn tên font |
| `detect` | Đoán bảng mã của file văn bản/CSV | Tự viết: thống kê byte + kiểm tra âm tiết hợp lệ | Trả về danh sách ứng viên có điểm tin cậy |
| `syllable` | Kiểm tra một âm tiết tiếng Việt có hợp lệ không (phụ âm đầu + vần + thanh) | Tự viết theo quy tắc ngữ âm | Nền cho chính tả và cho `detect` |
| `tone_style` | Chuyển giữa kiểu bỏ dấu cũ ("hoà", "thuý") và mới ("hòa", "thúy") | Tự viết | Tùy chọn cho người dùng, mặc định giữ nguyên |
| `format` | Định dạng số, ngày, tiền tệ vi-VN | ICU4X | |

Chính tả là crate riêng `vs-proof-vi` (cắm vào `craft-proof`), gồm 3 tầng: (1) âm tiết hợp lệ; (2) từ điển từ nhiều âm tiết; (3) mô hình ngữ cảnh (n-gram hoặc mô hình nhỏ) để bắt lỗi "đúng âm tiết, sai từ" như "sử lý", "chuẩn đoán", "dành giật".

## 3. Đóng góp ngược

`legacy` (bảng mã) và dữ liệu `syllable` là ứng viên đóng góp cho `craft-codepage` và `craft-proof` của ArtCraft (ADR-0002).

## 4. Hệ quả

- Một nơi duy nhất để sửa lỗi tiếng Việt; mọi app hưởng lợi cùng lúc.
- Bộ test dùng chung (mỗi module ≥ 200 ca, có ca biên) là tài sản quan trọng; QA và BA cùng viết.
- Dữ liệu từ điển và n-gram phải có nguồn và license rõ ràng (không lấy từ điển có bản quyền khi chưa được phép).

## 5. Việc phải làm

| Mã | Việc | Người làm |
|---|---|---|
| VI-1 | Viết bộ test `names` (500 họ tên thật đã ẩn danh, có họ kép, tên một chữ) | BA + HuyNV99 |
| VI-2 | Viết bộ test `numwords` theo cách đọc chuẩn trên chứng từ kế toán | HuyNV99 |
| VI-3 | Thu thập 50 file TCVN3/VNI thật (docx, xls, csv, pdf) | LamTHH, trinm94 |
| VI-4 | Khảo sát nguồn dữ liệu từ điển tiếng Việt có license mở | LamTHH |
