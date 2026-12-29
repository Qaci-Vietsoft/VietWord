# Tasks: vietword-add-page-design-fields

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH. Đánh dấu `[x]` khi xong, kèm link pull request. Mỗi scenario có ít nhất một test tự động hoặc kịch bản QA.

## 1. Chuẩn bị

- [ ] 1.1 Đọc cách bản tham khảo (WordCraft) làm 13 requirement, ghi điều học được vào design (không chép mã); viết test scenario trước khi cài đặt
- [ ] 1.2 Thêm vào corpus 10 tệp: công thức OMML, SmartArt, chỉ mục, trường ngày, tệp có mật khẩu
- [ ] 1.3 Nhờ QA ghi kết quả tham chiếu trên Microsoft Word cho các scenario khứ hồi

## 2. Hoàn tác, cắt, dán và dán không định dạng (WRD-F1.5)

- [ ] 2.1 Chuẩn hóa NFC và bỏ ký tự điều khiển ẩn khi dán
- [ ] 2.2 Test "Dán từ trang web chỉ lấy chữ", "Dán chữ NFD từ PDF"
- [ ] 2.3 Test "Hoàn tác sau thao tác dài"

## 3. Sắp xếp đoạn theo thứ tự chữ cái (WRD-F1.6)

- [ ] 3.1 Sắp đoạn và dòng bảng bằng collation `vi`, nhận dạng ngày dd/mm/yyyy
- [ ] 3.2 Test "Danh sách từ khóa", "Sắp ngày kiểu Việt Nam"

## 4. Công thức toán (WRD-F3.4)

- [ ] 4.1 Test "Công thức hồi quy trong báo cáo", "Mở công thức từ Word"
- [ ] 4.2 Test "Cú pháp sai"

## 5. Biểu đồ và sơ đồ SmartArt (WRD-F3.6)

- [ ] 5.1 Test "Biểu đồ kết quả khảo sát", "SmartArt từ Word"

## 6. Thiết kế trang: theme, watermark, màu và viền trang, cột, trang bìa (WRD-F4.4)

- [x] 6.2 Hộp thoại Viền trang tùy chỉnh (8 kiểu nét, màu, độ dày, bóng, cách mép trang, mọi trang / chỉ trang đầu / trừ trang đầu, xem trước) và Màu trang › Màu khác; test "Viền trang tùy chỉnh", "Màu trang tự chọn" — *nhánh `feat/page-border-dialog`: khứ hồi docx đã kiểm bằng test; chưa mở bằng Microsoft Word thật*
- [ ] 6.1 Test "Watermark "BẢN NHÁP"", "Hai cột chỉ cho một phần" — *một phần, nhánh `feat/mvp-release`: thẻ Thiết kế có chủ đề, bộ màu đề mục, bộ phông, watermark chữ (có sẵn và tự gõ, chéo hoặc ngang), màu trang, viền trang; khứ hồi với Word đã kiểm bằng `tools/interop/check-in-word.ps1`; chưa có bước "xuất PDF vẫn có watermark" vì chưa có xuất PDF; chưa có watermark ảnh, chia cột, trang bìa*

## 7. Liên kết và bookmark (WRD-F7.5)

- [ ] 7.1 Test "Liên kết tới phụ lục", "Chữ hiển thị khác địa chỉ thật" — *một phần, nhánh `feat/ribbon-tabs`: liên kết http/https/mailto, chữ hiển thị khác địa chỉ, Ctrl+bấm để mở, đọc/ghi `w:hyperlink`; nhánh `feat/mvp-release`: rê chuột hiện địa chỉ thật, con trỏ trong liên kết hiện bong bóng Mở/Sửa/Sao chép/Bỏ liên kết, menu chuột phải cũng có; chưa có liên kết tới phụ lục (bookmark trong tài liệu)*

## 8. Trường ngày giờ kiểu Việt Nam (WRD-F8.4)

- [ ] 8.1 Mẫu trường ngày kiểu Việt, trường lồng IF cho quy tắc NĐ 30
- [ ] 8.2 Test "Dòng địa danh, ngày tháng của văn bản hành chính", "Ngày dưới 10 theo thể thức"

## 9. Thẻ thông minh @người và @ngày (WRD-F6.4)

- [ ] 9.1 Test "Giao việc trong biên bản", "Mở bằng Word"

## 10. Chỉ mục (WRD-F7.6)

- [ ] 10.1 Nhãn và thứ tự chỉ mục tiếng Việt
- [ ] 10.2 Test "Chỉ mục giáo trình", "Cập nhật sau khi thêm nội dung"

## 11. Gõ bằng giọng nói và đọc to (WRD-F5.7)

- [ ] 11.1 Nối API giọng đọc và nhận dạng của hệ điều hành, hộp thoại đồng ý
- [ ] 11.2 Test "Đọc to đoạn văn", "Gõ giọng nói lần đầu"

## 12. Chế độ xem (WRD-F2.5)

- [ ] 12.1 Test "Dàn ý để sắp lại chương", "Giữ vị trí con trỏ"

## 13. Bảo vệ và làm sạch tài liệu (WRD-F10.6)

- [ ] 13.1 Kiểm tra trước khi chia sẻ dùng chung với VietPDF
- [ ] 13.2 Test "Tệp có mật khẩu mở bằng Word", "Làm sạch trước khi nộp"

## 14. In và thiết lập in (WRD-F10.7)

- [x] 14.1 Test "In khoảng trang", "Khoảng trang sai", "Chọn khổ giấy và nhiều trang trên một tờ", "Máy in báo lỗi" (`fix/loi-tester-tep`, xem `vietword-fix-tester-files`)

## 15. Hiệu năng

- [ ] 15.1 Benchmark các ngưỡng trong design trên máy chuẩn, đưa vào CI

## 16. Tài liệu

- [ ] 16.1 Hướng dẫn tiếng Việt: công thức toán, chỉ mục, trường ngày theo thể thức, kiểm tra trước khi nộp bài
