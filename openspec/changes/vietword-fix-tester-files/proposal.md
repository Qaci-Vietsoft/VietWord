# vietword-fix-tester-files

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-fix-tester-files` |
| Tác giả proposal + specs | LamTHH; BA duyệt lại khi review |
| Tác giả design + tasks | LamTHH |
| Nguồn | Báo lỗi của Tester ngày 25/12/2026, sheet VietWord, phần thẻ "Tệp" (TC_FILE_03, 05, 06, 07, 08, 09) |
| Tính năng PRD | WRD-F10.3, F10.5, F10.7; thêm mã WRD-F10.8 cho tệp gần đây ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Persona | P1 Sinh viên (nộp bài bằng PDF, in bài); P4 Văn phòng (mở .doc cũ, in công văn) |
| Trục tự chủ | T4 (đọc .doc và PDF, ghi PDF bằng mã của mình); T3 (chạy ngoại tuyến) |
| Cần threat model | Không. Tệp .doc và PDF từ ngoài là đầu vào không tin cậy đã có trong PRD (WRD-SEC-04) |
| Trạng thái | Đã cài đặt trong nhánh `fix/loi-tester-tep` |

## Why

Tester chạy 10 tình huống trên thẻ "Tệp" của v0.1.0, 6 tình huống không đạt:

| Tình huống | Tester ghi | Change này |
|---|---|---|
| TC_FILE_03 mở .docx, .doc, .pdf | Chỉ mở được một loại tệp | Mở được cả ba (WRD-F10.5) |
| TC_FILE_05 lưu thành định dạng khác (.pdf) | Chưa đổi được định dạng | "Lưu thành…" ghi được .docx và .pdf (WRD-F10.5) |
| TC_FILE_06 xuất PDF giữ bố cục | Chưa xuất được | Nút "Xuất PDF" (WRD-F10.3) |
| TC_FILE_07 xem trước và thiết lập in | Chưa có | Hộp thoại "In" (WRD-F10.7) |
| TC_FILE_09 tệp gần đây | Chưa có | Nút "Gần đây" (WRD-F10.8, mới) |
| TC_FILE_08 đặt mật khẩu, giới hạn sửa | Chưa có | Ngoài phạm vi, xem dưới |

## What Changes

- Sửa "Xuất PDF (WRD-F10.3)": thêm yêu cầu bản PDF có đúng các trang trên màn hình.
- Thêm "Tệp gần đây (WRD-F10.8)".
- Thêm scenario cho hai requirement đang nằm trong change khác, sửa ngay tại change đó vì chưa archive:
  - "Mở và lưu các định dạng khác (WRD-F10.5)" trong `vietword-add-files-templates-mailmerge`: mở PDF, lưu thành PDF;
  - "In và thiết lập in (WRD-F10.7)" trong `vietword-add-page-design-fields`: khổ giấy in, máy in báo lỗi.
- Phát hành cùng lúc cho Windows, macOS và Linux.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `vietword`: sửa WRD-F10.3, thêm WRD-F10.8.

## Impact

- Crate mới ở tầng L2: `vw-import` (đọc .doc và PDF), `vw-pdf` (ghi PDF, xem trước).
- `vw-layout` nhận phần vẽ trang của `vw-app` để màn hình và giấy vẽ từ một chỗ.
- `vietword-cli` có lệnh `pdf` và đọc được .doc, .pdf.

## Ngoài phạm vi

- TC_FILE_08: mật khẩu mở tệp và giới hạn chỉnh sửa. Đây là mã hóa tệp .docx, thuộc WRD-F10.6 trong `vietword-add-page-design-fields`, cần thiết kế riêng.
- Ghi .doc; mở và lưu .odt, .rtf, .html, .md, .txt (task 3.2, 3.3 của `vietword-add-files-templates-mailmerge`).
- PDF/A (WRD-F10.4), nhận dạng chữ trong PDF quét.
- Bảng và ảnh trong PDF mở ra để sửa: chỉ lấy chữ, VietWord báo phần không lấy được.

## Rủi ro

- PDF không lưu cấu trúc đoạn văn. VietWord đoán đoạn từ vị trí các dòng nên bài nhiều cột hoặc trình bày lạ có thể ngắt đoạn sai.
- Máy in có nhiều kiểu trình điều khiển. CI chỉ in vào máy in ảo, cần Tester in thử trên máy in thật.
