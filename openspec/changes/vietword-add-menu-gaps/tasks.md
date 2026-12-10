# Tasks: vietword-add-menu-gaps

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản nháp của BA. Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH. Đánh dấu `[x]` khi xong, kèm link pull request. Mỗi scenario có ít nhất một test tự động hoặc kịch bản QA.

## 1. Chuẩn bị

- [ ] 1.1 Đọc cách bản tham khảo (WordCraft) làm 12 requirement, ghi điều học được vào design (không chép mã); viết test scenario trước khi cài đặt
- [ ] 1.2 Thêm vào corpus: tệp có số dòng, gạch nối, đối tượng OLE (bảng Excel nhúng), trộn thư có IF/SKIPIF, chữ cái đầu lớn
- [ ] 1.3 Nhờ QA ghi kết quả tham chiếu trên Microsoft Word cho các scenario khứ hồi
- [ ] 1.4 Xin quy định trình bày tài liệu tham khảo của FPT University để chốt hai kiểu trích dẫn

## 2. Đổi chữ hoa thường, xóa định dạng, ký tự ẩn (WRD-F1.7)

- [ ] 2.1 Đổi hoa thường theo âm tiết, chuẩn hóa NFC trước và sau
- [ ] 2.2 Test "Viết hoa tên người có dấu", "Chữ NFD dán từ PDF"
- [ ] 2.3 Test "Xóa định dạng chữ dán từ web", "Tìm dấu cách thừa bằng ký tự ẩn"

## 3. Ký hiệu và đường kẻ ngang (WRD-F1.8)

- [ ] 3.1 Thêm tên tiếng Việt cho bảng ký hiệu, nhóm dùng gần đây
- [ ] 3.2 Test "Tìm ký hiệu bằng tiếng Việt", "Ký hiệu đồng khi phông thiếu", "Gõ nhanh đường kẻ ngang"

## 4. Chuyển chữ ↔ bảng (WRD-F3.7)

- [ ] 4.1 Đề xuất ký tự phân cách, cảnh báo dấu phẩy thập phân
- [ ] 4.2 Test "Danh sách sinh viên dán từ email", "Dấu phẩy thập phân", "Bảng có ô gộp thành chữ"

## 5. Gạch nối và đánh số dòng (WRD-F4.5)

- [ ] 5.1 Chỉ ngắt từ ở đoạn tiếng Anh
- [ ] 5.2 Test "Tài liệu song ngữ bật gạch nối", "Đánh số dòng để giảng viên góp ý"

## 6. Thước, lưới, chia cửa sổ, xem cạnh nhau (WRD-F2.6)

- [ ] 6.1 Đơn vị mặc định cm khi giao diện tiếng Việt; cuộn đồng bộ
- [ ] 6.2 Test "Thước đơn vị cm", "Đối chiếu bản sửa với bản gốc", "Chia cửa sổ để sửa chương cuối theo chương đầu"

## 7. Giao diện tiếng Việt (WRD-F2.7)

- [ ] 7.1 Rà chuỗi giao diện theo bảng thuật ngữ chung
- [ ] 7.2 Test "Máy cài Windows tiếng Việt", "Giao diện tiếng Anh, chính tả tiếng Việt", "Màn hình nhỏ"

## 8. Kiểu trích dẫn Việt Nam (WRD-F7.4)

- [ ] 8.1 Viết hai tệp CSL "APA 7 – Việt Nam", "IEEE – Việt Nam"
- [ ] 8.2 Khóa sắp xếp theo tên cho tác giả người Việt, nhóm theo ngôn ngữ nguồn
- [ ] 8.3 Test "Danh mục APA 7 – Việt Nam", "Ba tác giả người Việt", "IEEE – Việt Nam đánh số theo danh mục", "Mở bằng Word"
- [ ] 8.4 (Beta) Nhập CSL; test "Nhập tệp CSL lỗi"

## 9. Quy tắc trộn thư, khối địa chỉ, lời chào (WRD-F8.5, Beta)

- [ ] 9.1 Khối địa chỉ 2 cấp và lời chào bằng MERGEFIELD + IF
- [ ] 9.2 Test "Lời chào theo giới tính", "Bỏ qua người đã đóng học phí", "Khối địa chỉ thiếu số nhà", "Tài liệu mẫu mở bằng Word"

## 10. Phong bì và nhãn (WRD-F8.6, Beta)

- [ ] 10.1 Mẫu nhãn A4 2×7, 3×7, 3×8; đánh dấu nhãn tràn chữ
- [ ] 10.2 Test "In nhãn gửi giấy mời", "Địa chỉ quá dài", "Phong bì khổ DL"

## 11. Chữ cái đầu lớn và đối tượng nhúng (WRD-F3.8, Beta)

- [ ] 11.1 Chặn đối tượng nhúng chạy được theo danh sách dùng chung với VietMail
- [ ] 11.2 Test "Chữ đầu lớn có dấu", "Bảng Excel nhúng từ Word", "Đối tượng nhúng là tệp chạy được"

## 12. Dịch và tra cứu bằng AI (WRD-F12.3, WRD-F12.6, Beta)

- [ ] 12.1 Giữ chỗ trường, trích dẫn, công thức khi gửi mô hình và ghép lại
- [ ] 12.2 Test "Dịch tóm tắt đồ án sang tiếng Anh", "Bảng thuật ngữ", "AI chưa bật"
- [ ] 12.3 Test "Tra thuật ngữ khi viết đồ án", "Nguồn không kiểm chứng được", "Thêm nguồn có DOI"

## 13. Hoàn tất

- [ ] 13.1 Thêm 10 mã mới vào PRD VietWord
- [ ] 13.2 `openspec validate vietword-add-menu-gaps --strict`
- [ ] 13.3 Archive sau `vietword-add-ai-plugin` và `vietword-add-page-design-fields`
