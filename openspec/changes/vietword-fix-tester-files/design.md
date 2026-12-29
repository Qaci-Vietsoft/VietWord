# Design: vietword-fix-tester-files

ADR liên quan: [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (tự phát triển), [ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md) (desktop trước).

## Decisions

### D1. Một chỗ vẽ cho màn hình và giấy

`vw-layout::draw` cho ra danh sách hình, dòng chữ và ảnh của từng trang. Cửa sổ vẽ danh sách đó lên màn hình, `vw-pdf` ghi nó thành PDF. Khi xuất, cửa sổ dàn trang bằng chính phông và mức thu phóng đang dùng, nên trang PDF bằng trang trên màn hình.

### D2. Chữ trong PDF

`vw-pdf` nhúng phần phông đã dùng và gắn mỗi hình chữ với chữ Unicode của nó, chuẩn hóa NFC. Chữ gõ ở dạng tổ hợp (NFD) vẫn tìm và chép được.

### D3. Mở .doc và PDF

- Nhận loại tệp theo nội dung, không theo đuôi tên.
- `.doc`: tự đọc theo tài liệu công khai [MS-DOC] và [MS-CFB] của Microsoft. Lấy chữ, định dạng, kiểu đề mục, bảng, ảnh PNG/JPEG, danh sách, liên kết, chú thích, đầu/chân trang, khổ giấy và lề.
- PDF: đọc vị trí từng chữ, ghép thành dòng rồi thành đoạn; bỏ đầu trang, chân trang và số trang lặp lại.
- Tài liệu mở ra chưa có tệp .docx. "Lưu" hỏi chỗ lưu, đề xuất cùng tên và cùng thư mục. Tệp gốc không bị ghi đè.
- Mọi độ dài và vị trí trong tệp được kiểm tra trước khi đọc (WRD-SEC-04). Tệp hỏng, có mật khẩu, quá cũ hoặc là ảnh quét cho một câu báo riêng.

### D4. In

- Bản in là một PDF do `vw-pdf` tạo theo thiết lập trong hộp thoại; ô xem trước vẽ lại chính PDF đó.
- Hộp thoại do VietWord vẽ vì hộp thoại in của mỗi hệ điều hành khác nhau và không có xem trước. Việc in vẫn đi qua hệ thống in của máy: Windows dùng Print Ticket (`winprint`), macOS và Linux dùng `lp` của CUPS.
- Tìm máy in và gửi lệnh in chạy ở luồng riêng. Đóng cửa sổ khi đang gửi thì chờ tối đa 2 phút.
- Máy in không tự đếm số bản thì VietWord gửi lại nhiều lần. Máy in không in được hai mặt thì báo người dùng.

### D5. Tệp gần đây

Lưu trong `recent.json` ở thư mục cài đặt trên máy, không gửi đi đâu. So tên ở dạng NFC, không phân biệt hoa thường trên Windows và macOS, nhưng giữ đường dẫn gốc để mở.

### D6. Phông trên macOS và Linux

Times New Roman, Arial, Tahoma, Verdana được tìm theo cả tên tệp của macOS. Trên Linux, Liberation, Carlito và Caladea thay cho Times New Roman, Arial, Calibri và Cambria vì có cùng độ rộng chữ.

### D7. Phát hành

`.github/workflows/release.yml` chạy test trên ba hệ điều hành (có in thử vào máy in ảo), đóng gói, giải nén và chạy thử từng gói. Đẩy tag `v*` thì tạo bản phát hành chỉ khi mọi bước đạt. Bản Windows liên kết tĩnh với thư viện C nên không cần cài Visual C++ Redistributable.

## Lệnh

Không thêm lệnh nào sửa tài liệu. Agent xuất PDF bằng `vietword-cli pdf <tệp> <ra.pdf> [--trang 1-3,10]`.

## License của phụ thuộc mới

| Phụ thuộc | License | Dùng để |
|---|---|---|
| `krilla` 0.8 | MIT hoặc Apache-2.0 | Ghi PDF |
| `harfrust` 0.15 | MIT | Chọn hình chữ khi nhúng phông |
| `kurbo` 0.13 | MIT hoặc Apache-2.0 | Hình học khi đọc PDF |
| `hayro`, `hayro-interpret`, `hayro-syntax` 0.10 | MIT hoặc Apache-2.0 | Đọc PDF, vẽ xem trước |
| `cfb` 0.17 | MIT | Đọc vỏ tệp .doc |
| `unicode-segmentation` 1 | MIT hoặc Apache-2.0 | Tách ký tự khi gắn chữ cho PDF |
| `winprint` 0.4 (chỉ Windows, tắt `pdfium`) | BSD-3-Clause | In trên Windows |
| `lopdf` 0.48 (chỉ trong test) | MIT | Đọc lại PDF đã ghi |

`cups-pdf` (GPL) chỉ được cài trên máy CI như một máy in ảo, không liên kết và không phân phối cùng VietWord.

## Hiệu năng

Đo trên máy của dev, bản release, tài liệu 50 trang căn đều hai bên:

| Việc | Đo được | Ngưỡng |
|---|---|---|
| Dàn trang mỗi khung hình | 0,4 ms | dưới 16 ms |
| Xuất PDF | 0,09 giây | 5 giây (WRD-NFR-05) |
| Vẽ một tờ xem trước | 8 ms | |

Chưa đo trên máy chuẩn (i5 thế hệ 10).
