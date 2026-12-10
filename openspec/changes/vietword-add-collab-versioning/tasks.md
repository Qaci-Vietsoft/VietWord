# Tasks: vietword-add-collab-versioning

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH; [BE] là việc của người làm backend. Đánh dấu `[x]` khi xong, kèm link pull request. Nhóm 2–3 không cần máy chủ và làm được ở MVP; nhóm 4–6 cần backend (COL-Q1).

## 1. Chuẩn bị

- [ ] 1.1 Chạy SPK-WRD-05 (Unikey khi bật theo dõi thay đổi), QA ghi hành vi của Word thành đặc tả
- [ ] 1.2 Kiểm tra `Paragraph` có ID ổn định qua chỉnh sửa không (COL-Q3)
- [ ] 1.3 Nhờ QA (người vận hành Word) ghi kết quả tham chiếu cho các scenario khứ hồi bình luận và theo dõi thay đổi

## 2. Theo dõi thay đổi và bình luận (dòng 6, MVP)

- [ ] 2.1 Xóa chữ trong thay đổi chèn của cùng tác giả thì xóa hẳn (D2); test "Gõ Unikey khi bật theo dõi thay đổi"
- [ ] 2.2 Lọc thay đổi theo người sửa; test "Lọc theo người sửa"
- [ ] 2.3 Test "Giảng viên sửa, sinh viên chấp nhận", "Tương thích Word", "Từ chối từng thay đổi"
- [ ] 2.4 Đọc/ghi `people.xml` và danh tính tác giả (D3, T-WRD-17)
- [ ] 2.5 Test "Khứ hồi bình luận với Word"
- [ ] 2.6 Test "Bình luận khi offline" (lưu cục bộ; phần đồng bộ chạy lại sau nhóm 4)

## 3. So sánh và gộp (dòng 13, MVP)

- [ ] 3.1 Chuẩn hóa NFC trên bản gấp trước khi so sánh (D4); test "Chữ giống nhau khác dạng Unicode"
- [ ] 3.2 Test "So sánh bản nộp lần 1 và lần 2" và benchmark 80 trang
- [ ] 3.3 Test "Gộp bản sửa của ba thành viên", "Hai người sửa cùng một câu"

## 4. Lưu đám mây và chia sẻ link (dòng 12, cần backend)

- [ ] 4.1 [BE] API lưu tệp, quyền, link; ID ngẫu nhiên ≥ 128 bit
- [ ] 4.2 [BE] Trang link: kiểm tra đăng nhập và quyền, chuyển tới `vietsoft://` hoặc trang xem trước
- [ ] 4.3 [BE] Dựng bản xem trước bằng chế độ không cửa sổ của VietWord (`vw-cli`)
- [ ] 4.4 Đăng ký giao thức `vietsoft://` trên Windows và macOS; bộ xử lý chỉ nhận `doc` hợp lệ (D5)
- [ ] 4.5 Test "Bạn cùng nhóm mở link khi đã cài VietWord", "Người nhận chưa cài VietWord"
- [ ] 4.6 Test "Người ngoài tổ chức mở link nội bộ", "Thu hồi link"
- [ ] 4.7 Test "Xung đột khi offline" (D8), "Nhắc tên bạn cùng nhóm"

## 5. Lịch sử phiên bản (dòng 12, cần backend)

- [ ] 5.1 [BE] Lưu phiên bản, quy tắc 10 phút, giữ 30 ngày, phiên bản đặt tên (D6)
- [ ] 5.2 Giao diện lịch sử phiên bản: xem, đặt tên, so sánh, khôi phục; test "Khôi phục bản trước khi gộp"
- [ ] 5.3 Test "Tài liệu chỉ lưu trên máy", "Người chỉ có quyền Bình luận"
- [ ] 5.4 [BE] Hạn mức dung lượng theo tài khoản và test vượt hạn mức (COL-T9)

## 6. Cùng có mặt và khóa theo đoạn (dòng 12, Beta)

- [ ] 6.1 Spike SPK-WRD-08: 5 người, 5 đoạn, có chèn đoạn mới; đo độ trễ p95 (COL-Q4)
- [ ] 6.2 [BE] Máy chủ chuyển tiếp WebSocket, quyết định khóa, heartbeat 60 giây
- [ ] 6.3 Client presence: tên, màu, đoạn đang sửa; lệnh "thay đoạn từ xa" không vào ngăn hoàn tác
- [ ] 6.4 Khóa đoạn, mỗi người một khóa, chủ tài liệu nhả khóa cưỡng bức (COL-T6)
- [ ] 6.5 Test "Hai thành viên sửa hai chương", "Hai người cùng vào một đoạn"
- [ ] 6.6 Test "Gõ tiếng Việt khi người khác đang xem", "Mất kết nối khi đang giữ khóa"

## 7. Bảo mật (theo threat-model.md)

- [ ] 7.1 [BE] Bộ test phân quyền tự động cho API tài liệu, link, phiên bản, xem trước, presence (COL-T2)
- [ ] 7.2 Fuzz bộ phân tích link `vietsoft://` với `file://`, `\\`, `..`, URL máy chủ lạ, chuỗi rất dài (COL-T3)
- [ ] 7.3 Hiện "Người xem ẩn danh" cho người ngoài tổ chức; kiểm tra không lộ email trong presence (COL-T5)
- [ ] 7.4 Thêm ca gộp tệp độc vào bộ quét đầu vào độc (COL-T7)

## 8. IME, hiệu năng, tài liệu

- [ ] 8.1 Chạy ma trận IME cho ô bình luận, ô trả lời, ô đặt tên phiên bản; ca C15 với theo dõi thay đổi
- [ ] 8.2 Đo độ trễ gõ khi đang nhận cập nhật presence (PLT-NFR-02)
- [ ] 8.3 Cập nhật hướng dẫn người dùng tiếng Việt: theo dõi thay đổi, so sánh và gộp bài nhóm, chia sẻ link, lịch sử phiên bản, làm việc cùng lúc
- [ ] 8.4 Sửa liên kết trong PRD và ghi chép tham khảo WordCraft §4.6 sang `vietword-collaboration` sau khi archive
- [ ] 8.5 Chạy `openspec validate vietword-add-collab-versioning --strict`; nhờ BA archive sau Cổng 3
