# Tasks: vietword-add-files-templates-mailmerge

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH. Đánh dấu `[x]` khi xong, kèm link pull request. Số trong ngoặc là số scenario của requirement.

## 1. Chuẩn bị

- [x] 1.1 Viết test trộn thư với CSV Windows-1258 và .xlsx tiếng Việt; đọc cách bản tham khảo đọc nguồn dữ liệu, trả lời FT-Q1 (`feat/mail-merge`; VietWord tự nhận diện, xem design.md mục "Đã làm")
- [x] 1.2 Viết test: mở tệp có `mailMergeSource` không tự kết nối nguồn, trả lời FT-Q2 (T-WRD-24) (`feat/mail-merge`)
- [ ] 1.3 Lập bảng năng lực của .odt, .rtf, .html, .md, .txt (D3)

## 2. Trộn thư (dòng 8)

- [x] 2.1 Nhận diện bảng mã CSV (D1.1); test "CSV lưu bằng Windows-1258" (`feat/mail-merge`)
- [x] 2.2 Hộp thoại ánh xạ trường không khớp (D1.2); test "Thiếu cột trong nguồn dữ liệu" (`feat/mail-merge`; ánh xạ chưa lưu vào tài liệu)
- [x] 2.3 Chặn tự kết nối nguồn ngoài (D1.3); test "Nguồn dữ liệu trỏ tới ổ mạng" (`feat/mail-merge`; test chưa ghi lưu lượng mạng, chỉ kiểm tra danh sách chưa được đọc trước khi bấm "Kết nối")
- [x] 2.4 Test "Giấy mời từ danh sách Excel" và benchmark 200 bản ghi (`feat/mail-merge`; đo thời gian trong test, chưa có benchmark trong CI)
- [ ] 2.5 `vs-text-vi::numwords` có tùy chọn miền Bắc/miền Nam và 50 test vector do kế toán duyệt (`feat/mail-merge`: hàm và tùy chọn miền xong, 23 test vector của nhóm và test thuộc tính; chờ kế toán duyệt bộ 50 vector)
- [ ] 2.6 Cột dẫn xuất `<cột>_BangChu` và khai báo trong `customXml` (D2) (`feat/mail-merge`: cột dẫn xuất xong, nhận theo tên; khai báo trong `customXml` chưa làm)
- [x] 2.7 Test "Giấy báo học phí", "Ô trống", "Cách đọc miền Nam" (`feat/mail-merge`)
- [ ] 2.8 Nhờ QA chạy "Mở mẫu trộn bằng Word" và ghi kết quả
- [x] 2.9 Tab "Gửi thư" xếp theo bước 1–4; cách đọc số chỉ hiện khi có trường bằng chữ; test "Tab nói rõ từng bước"
- [x] 2.10 "Sửa danh sách người nhận": bỏ chọn, xếp theo cột (vần tiếng Việt), tìm; test "Chỉ trộn những người được chọn, theo thứ tự đã xếp"
- [x] 2.11 "Nhập danh sách mới…"; test "Nhập danh sách mới"
- [x] 2.12 "Dòng chào…"; test "Dòng chào"
- [x] 2.13 Bản đầu, bản cuối, tìm người nhận; test "Duyệt và tìm bản xem trước"
- [x] 2.14 "Kiểm tra lỗi"; test "Kiểm tra lỗi trước khi trộn"
- [x] 2.15 "Lưu mỗi người một tệp"; test "Lưu mỗi người một tệp" (`feat/mailings-like-word` cho 2.9–2.15; CLI có `--bo-dong`, `--tung-nguoi`; lựa chọn người nhận và danh sách tự nhập chưa lưu vào tài liệu)
## 3. Nhập, xuất file (dòng 10)

- [x] 3.1 Lưu tệp .doc thành .docx cùng tên; test "Mở tệp .doc cũ" (`fix/loi-tester-tep`, xem `vietword-fix-tester-files`)
- [x] 3.1b Mở PDF có chữ, lưu thành PDF; test "Mở PDF để sửa chữ", "PDF là ảnh quét", "Lưu thành PDF" (`fix/loi-tester-tep`)
- [ ] 3.2 Cảnh báo nội dung sẽ mất theo bảng năng lực; test "Lưu sang Markdown làm mất bình luận"
- [ ] 3.3 Nhận diện bảng mã văn bản thuần; test "Tệp văn bản UTF-8 không BOM" và thêm ca UTF-16
- [ ] 3.4 Khai báo loại tệp trong bộ cài Windows và `Info.plist` macOS (D4)
- [ ] 3.5 Test "Bấm đúp tệp có tên tiếng Việt" trên Windows 11 và macOS, kiểm tra tên NFD
- [ ] 3.6 Xuất PDF/A-2b từ bộ xuất PDF của VietWord, hộp thoại xuất và CLI (T-WRD-23)
- [ ] 3.7 Kiểm tra mã hóa và phông cấm nhúng trước khi xuất; test "Chọn đồng thời mật khẩu và PDF/A", "Phông cấm nhúng"
- [ ] 3.8 Bước veraPDF trong CI; test "Công văn xuất PDF/A"
- [ ] 3.9 Thêm 10 tệp .doc, .odt, .rtf tiếng Việt vào bộ fuzz và corpus (WRD-SEC-04)

## 4. Thư viện mẫu (dòng 11)

- [ ] 4.1 BA soạn 7 mẫu tối thiểu; mỗi mẫu có 2 người dùng thật góp ý
- [ ] 4.2 Màn hình Tệp › Mới có nhóm, ảnh xem trước, tìm không dấu (D6)
- [ ] 4.3 Test "Tạo đơn xin nghỉ học"
- [ ] 4.4 Lưu thành mẫu và mục "Mẫu của tôi"; test "Lưu mẫu riêng"
- [ ] 4.5 Test "Không có mạng"
- [ ] 4.6 Nhờ QA mở tài liệu tạo từ 7 mẫu bằng Word, ghi khác biệt bố cục

## 5. IME, hiệu năng, tài liệu

- [ ] 5.1 Chạy ma trận IME cho ô tìm kiếm mẫu, hộp thoại lọc bản ghi và chỗ cần điền trong mẫu
- [ ] 5.2 Benchmark trong CI: trộn 200 bản ghi, mở .doc 50 trang, xuất PDF/A 50 trang
- [ ] 5.3 Cập nhật hướng dẫn người dùng tiếng Việt: trộn thư có số tiền bằng chữ, lưu sang định dạng khác, xuất PDF/A, tạo và lưu mẫu (phần trộn thư xong: `docs/vietsoft/03-ung-dung/vietword/huong-dan-tron-thu.md`)
- [ ] 5.4 Chạy `openspec validate vietword-add-files-templates-mailmerge --strict`; nhờ BA archive sau Cổng 3
