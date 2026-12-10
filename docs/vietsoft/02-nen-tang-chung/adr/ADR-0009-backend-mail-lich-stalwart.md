# ADR-0009: Dùng Stalwart làm máy chủ thư, lịch, danh bạ; client nói JMAP với máy chủ VietSoft

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | VietMail, VietCalendar (và danh bạ dùng chung) |

## 1. Bối cảnh

VietMail và VietCalendar cần máy chủ: SMTP, IMAP, lọc spam, CalDAV, CardDAV, lời mời họp. Xây từ đầu là rủi ro lớn về bảo mật và khả năng gửi thư (deliverability).

## 2. Phương án

| Phương án | Ưu | Nhược |
|---|---|---|
| **A. Stalwart** (Rust; SMTP, IMAP, POP3, JMAP Mail/Calendars/Contacts/Files, CalDAV + Scheduling, CardDAV, WebDAV; lọc spam tích hợp) | Một hệ thống cho cả mail và lịch; cùng ngôn ngữ Rust; JMAP hiện đại cho client; hoạt động tích cực (16,7 nghìn sao, commit 03/12/2026) | License **AGPL-3.0** hoặc thương mại SELv2; dự án không nhận mã do LLM sinh khi đóng góp |
| B. Postfix + Dovecot + Rspamd + Radicale | Lâu đời, được tin cậy | Nhiều thành phần, nhiều ngôn ngữ, khó vận hành cho đội nhỏ; không có JMAP lịch |
| C. Tự xây | Toàn quyền | Rủi ro bảo mật, spam, deliverability quá cao |

## 3. Quyết định

**A. Stalwart**, kèm điều kiện:

1. **License:** Hoặc (a) chấp nhận AGPL: công bố mã nguồn các sửa đổi trên Stalwart cho người dùng dịch vụ, hoặc (b) mua giấy phép SELv2. Quyết định (a)/(b) thuộc PO + pháp chế, phụ thuộc câu hỏi Q4 (VietSoft có mở mã nguồn không).
2. Không chép mã Stalwart vào client (client có license khác). Client chỉ giao tiếp qua giao thức chuẩn.
3. **Client VietMail/VietCalendar** nói **JMAP** với máy chủ VietSoft (nhanh, đồng bộ hiệu quả, push), và **IMAP/SMTP/CalDAV** với máy chủ ngoài (Gmail, Outlook, máy chủ của trường), để sinh viên dùng VietMail cho cả hộp thư hiện có.
4. Phần mở rộng riêng (lọc lừa đảo cho tiếng Việt, lịch âm, đặt phòng) làm ở dịch vụ bên cạnh hoặc plugin, hạn chế sửa lõi Stalwart.

## 4. Hệ quả

- Tiết kiệm nhiều tháng công; đội Mail/Calendar tập trung vào client và trải nghiệm.
- Phải học vận hành mail server (DNS, SPF, DKIM, DMARC, danh tiếng IP). Đề xuất: pilot bằng tên miền riêng, chưa thay hộp thư chính thức của trường.
- Nếu đóng góp ngược cho Stalwart, phải tuân thủ quy định không dùng mã do LLM sinh và ký FLA.
