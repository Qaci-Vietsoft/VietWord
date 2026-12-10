# Tasks: vietword-add-vietnamese-spellcheck

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH. Đánh dấu `[x]` khi xong, kèm link pull request.

## 1. Chuẩn bị

- [ ] 1.1 Đọc `craft-proof` của bản tham khảo để học cách tổ chức chính tả theo ngôn ngữ, trả lời D-Q2 (không phụ thuộc crate này)
- [ ] 1.2 Chốt nguồn từ điển và kho ngữ liệu theo VI-4, ghi license vào bảng trong design.md (D-Q1)
- [ ] 1.3 Tạo crate `vs-proof-vi`, cấu hình CI (fmt, clippy, test, benchmark)

## 2. Tầng 1: âm tiết

- [ ] 2.1 Nối `vs-text-vi::syllable` vào `vs-proof-vi`
- [ ] 2.2 Bộ test 10.000 âm tiết hợp lệ và 2.000 âm tiết không hợp lệ (SPK-WRD-01: nhận đúng ≥ 99%)
- [ ] 2.3 Test scenario "Âm tiết không tồn tại" ("nghành" → "ngành")

## 3. Tầng 2: từ điển và gợi ý

- [ ] 3.1 Script dựng từ điển FST từ nguồn đã chốt (chạy lại được, có kiểm tra NFC)
- [ ] 3.2 Bảng cặp lỗi thường gặp (s/x, tr/ch, d/gi/r, l/n, hỏi/ngã) ở dạng dữ liệu, không viết cứng trong mã
- [ ] 3.3 Sinh ứng viên và xếp hạng gợi ý (D2), giới hạn 5 gợi ý
- [ ] 3.4 Test scenario "Lỗi phụ âm đầu thường gặp" ("sử lý" → "xử lý", "chuẩn đoán" → "chẩn đoán")
- [ ] 3.5 Test scenario "Tên riêng và thuật ngữ"

## 4. Vùng bỏ qua và ngôn ngữ đoạn

- [ ] 4.1 Bộ lọc vùng bỏ qua (D5) + test scenario "Vùng không phải văn xuôi"
- [ ] 4.2 Nhận diện ngôn ngữ đoạn (D6) + test scenario "Đoạn tiếng Anh xen kẽ" và "Đoạn tiếng Việt có thuật ngữ tiếng Anh"
- [ ] 4.3 Gắn cờ tiếng Việt không dấu + test scenario "Tiếng Việt không dấu"
- [ ] 4.4 Tôn trọng ngôn ngữ gán thủ công + test scenario "Người dùng gán ngôn ngữ thủ công"

## 5. Tích hợp VietWord

- [ ] 5.1 Nối `vs-proof-vi` vào đường chính tả của VietWord (`vw-engine`, luồng nền) cho ngôn ngữ `vi`
- [ ] 5.2 Lập lịch kiểm tra nền và debounce (D4) trên luồng nền
- [ ] 5.3 Việt hóa menu gợi ý, "Bỏ qua", "Thêm vào từ điển" theo bảng thuật ngữ (NFR §9)
- [ ] 5.4 Test scenario "Không có mạng" và "Không có nội dung rời khỏi máy" (ghi lưu lượng mạng trong test)

## 6. Từ điển cá nhân

- [ ] 6.1 Lưu cục bộ, thêm/xóa/xuất + test scenario "Xóa từ đã thêm nhầm"
- [ ] 6.2 Đồng bộ qua dịch vụ cài đặt người dùng + test scenario "Đồng bộ sang máy khác"
- [ ] 6.3 Test scenario "Không đăng nhập" (không có yêu cầu đồng bộ)

## 7. Hiệu năng, IME, chất lượng

- [ ] 7.1 Benchmark tài liệu 100 trang trên máy chuẩn (scenario "Tài liệu dài", WRD-NFR-04)
- [ ] 7.2 Đo độ trễ gõ khi đang kiểm tra nền (PLT-NFR-02)
- [ ] 7.3 Chạy ma trận IME (I1–I12 × C1–C14) với chính tả bật, đặc biệt C6, C7, C11
- [ ] 7.4 Fuzz `vs-proof-vi` với chuỗi dài bất thường, ký tự tổ hợp lặp (theo threat model)

## 8. Tài liệu

- [ ] 8.1 Cập nhật hướng dẫn người dùng tiếng Việt: bật/tắt chính tả, từ điển cá nhân
- [ ] 8.2 Ghi nguồn dữ liệu vào NOTICE
- [x] 8.3 ~~Mở issue/PR upstream cho điểm nối ngôn ngữ trong `craft-proof`~~ Bỏ (ADR-0013)
- [ ] 8.4 Chạy `openspec validate vietword-add-vietnamese-spellcheck`; nhờ BA archive sau Cổng 3
