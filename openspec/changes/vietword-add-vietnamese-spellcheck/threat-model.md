# Threat model ngắn: vietword-add-vietnamese-spellcheck

| Thuộc tính | Giá trị |
|---|---|
| Phạm vi | `vs-proof-vi`, dữ liệu từ điển, từ điển cá nhân và đồng bộ |
| Ranh giới tin cậy | TB1 (tài liệu do người khác tạo đi vào app); TB2 (app ↔ cloud VietSoft) cho đồng bộ từ điển cá nhân và kênh cập nhật dữ liệu từ điển ([VS-SEC-03](../../../docs/vietsoft/02-nen-tang-chung/03-threat-model-nen-tang.md)) |
| Người viết | BA (bản đầu), LamTHH review |

## Luồng dữ liệu

```mermaid
flowchart LR
    U[Người dùng gõ] --> E[Trình soạn thảo VietWord]
    E --> P[vs-proof-vi<br/>trên máy]
    D[(Từ điển đóng gói<br/>+ bản cập nhật có chữ ký)] --> P
    PD[(Từ điển cá nhân<br/>cục bộ)] --> P
    PD <-->|TB2: đồng bộ| S[(Dịch vụ cài đặt người dùng<br/>VietSoft Cloud)]
    UPD[Máy chủ cập nhật dữ liệu] -->|TB2: chữ ký số| D
```

## Mối đe dọa

| ID | STRIDE | Kịch bản | Mức | Biện pháp | Kiểm chứng |
|---|---|---|---|---|---|
| SPL-T1 | I | Nội dung tài liệu bị gửi ra ngoài để kiểm tra chính tả | Cao | Kiểm tra hoàn toàn trên máy; không có lời gọi mạng trong `vs-proof-vi` | Scenario "Không có nội dung rời khỏi máy"; review phụ thuộc không có crate mạng |
| SPL-T2 | I | Từ điển cá nhân chứa tên riêng, số điện thoại người dùng tự thêm; lộ khi đồng bộ hoặc máy chủ bị xâm nhập | Trung bình | Mã hóa khi truyền (TLS) và khi lưu; chỉ chủ tài khoản đọc được; không dùng để huấn luyện mô hình | Test phân quyền API cài đặt người dùng |
| SPL-T3 | T | Bản cập nhật từ điển bị giả mạo, chèn gợi ý xúc phạm hoặc sai lệch | Trung bình | Kiểm tra chữ ký trước khi áp dụng; giữ bản cũ nếu chữ ký sai; review nội dung trước khi phát hành | Test với gói có chữ ký sai |
| SPL-T4 | D | Chuỗi bất thường (token rất dài, hàng nghìn dấu tổ hợp liên tiếp) làm treo kiểm tra hoặc treo giao diện | Trung bình | Giới hạn độ dài token; chạy trên luồng nền có hạn thời gian; NFC trước khi xử lý | Task 7.4 (fuzz) |
| SPL-T5 | T | Tài liệu độc hại khai thác lỗi phân tích văn bản của `vs-proof-vi` | Thấp | Rust an toàn bộ nhớ; không dùng `unsafe`; fuzz | Task 7.4; clippy cấm `unsafe` trong crate |

## Kết luận

Không có rủi ro mức Cao chưa có biện pháp. Change đủ điều kiện qua Cổng 1 về mặt bảo mật khi các kiểm chứng trên có trong `tasks.md` (đã có ở mục 5.4, 6.2, 7.4).
