# Tasks: vietword-fix-tester-files

> PIC: LamTHH. Nhánh `fix/loi-tester-tep`.

## 1. Mở và lưu (TC_FILE_03, TC_FILE_05)

- [x] 1.1 `vw-import`: đọc .doc; test "Mở tệp .doc cũ"
- [x] 1.2 `vw-import`: đọc PDF có chữ; test "Mở PDF để sửa chữ", "PDF là ảnh quét"
- [x] 1.3 Cửa sổ và CLI mở .doc, .pdf; lưu thành .docx cùng tên, giữ tệp gốc
- [x] 1.4 "Lưu thành…" ghi .pdf; test "Lưu thành PDF"

## 2. Xuất PDF (TC_FILE_06)

- [x] 2.1 Chuyển phần vẽ trang vào `vw-layout::draw`
- [x] 2.2 `vw-pdf`; test "Tìm chữ có dấu trong PDF đã xuất", "Bookmark và liên kết mục lục", "Giữ nguyên bố cục"
- [x] 2.3 Nút "Xuất PDF", lệnh `vietword-cli pdf`
- [x] 2.4 Căn đều hai bên giữ thụt dòng đầu và dừng đúng lề phải

## 3. In (TC_FILE_07)

- [x] 3.1 Hộp thoại "In" và xem trước; test "In khoảng trang", "Khoảng trang sai", "Chọn khổ giấy và nhiều trang trên một tờ", "Máy in báo lỗi"
- [x] 3.2 In thử trên CI vào máy in ảo của Windows, macOS, Linux
- [ ] 3.3 Tester in thử trên máy in thật, cả hai mặt

## 4. Tệp gần đây (TC_FILE_09)

- [x] 4.1 Nút "Gần đây"; test "Mở lại tệp gần đây", "Tệp gần đây không còn", "Mở tệp gần đây khi có thay đổi chưa lưu"

## 5. Phát hành

- [x] 5.1 Workflow cho Windows, macOS, Linux; gói Linux có tệp cài cho người dùng
- [x] 5.1b Khi phát hành, tự chạy lại job mà GitHub không cấp được máy; job hỏng thật thì để nguyên
- [x] 5.2 Cập nhật README, danh sách kiểm thử, hướng dẫn trong từng gói
- [ ] 5.3 Tester chạy lại TC_FILE_03 đến TC_FILE_09 trên bản v0.2.0
- [ ] 5.4 Chạy thử trên máy Mac và Linux thật
