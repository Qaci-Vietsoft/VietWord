# Threat model ngắn: vietword-add-collab-versioning

| Thuộc tính | Giá trị |
|---|---|
| Phạm vi | Link chia sẻ và trang xem trước; giao thức `vietsoft://`; lịch sử phiên bản; kênh presence và khóa theo đoạn; so sánh và gộp tệp do người khác gửi |
| Ranh giới tin cậy | TB1 (tệp do người khác tạo: bản sửa của thành viên khi gộp); TB2 (app ↔ cloud VietSoft: lưu trữ, quyền, phiên bản, presence) ([VS-SEC-03](../../../docs/vietsoft/02-nen-tang-chung/03-threat-model-nen-tang.md)) |
| Người viết | BA (bản đầu); LamTHH và người làm backend review |

## Luồng dữ liệu

```mermaid
flowchart LR
    A[VietWord máy A] -- TB2: lưu, phiên bản --> S[(Cloud VietSoft<br/>tệp, quyền, phiên bản)]
    A <-- TB2: presence, khóa đoạn --> R[Máy chủ chuyển tiếp]
    B[VietWord máy B] <-- TB2 --> R
    L[Người nhận bấm link] --> W[Trang link<br/>kiểm tra quyền]
    W -->|đã cài| P["vietsoft://open?doc=id"] --> B
    W -->|chưa cài| V[Trang xem trước chỉ đọc]
    S --> V
    F[Tệp .docx thành viên gửi] -- TB1 --> A
```

## Mối đe dọa

| ID | STRIDE | Kịch bản | Mức | Biện pháp | Kiểm chứng |
|---|---|---|---|---|---|
| COL-T1 | I | Link "Ai có link" bị chuyển tiếp ra ngoài, người lạ đọc tài liệu (PLT-SEC-05) | Trung bình | Mặc định phạm vi Trong tổ chức; tổ chức cấm được link công khai; thu hồi có hiệu lực ≤ 60 giây; nhật ký truy cập | Scenario "Thu hồi link", "Người ngoài tổ chức mở link nội bộ" |
| COL-T2 | E | Đoán ID tài liệu hoặc ID phiên bản để đọc hay khôi phục tài liệu của người khác (IDOR, PLT-SEC-06) | Cao | ID ngẫu nhiên ≥ 128 bit; kiểm tra quyền ở mọi API theo tài nguyên, gồm API phiên bản, xem trước và presence | Bộ test phân quyền tự động (task 7.1); scenario "Người chỉ có quyền Bình luận" |
| COL-T3 | T, E | Link `vietsoft://` dựng sẵn chứa tham số độc (đường dẫn `file://`, `\\máy\chia sẻ`, URL máy chủ lạ, chuỗi rất dài) khiến app mở tệp tùy ý hoặc gửi token tới máy chủ lạ | Cao | Chỉ nhận tham số `doc` đúng định dạng ID; chỉ kết nối máy chủ VietSoft đã cấu hình; bỏ qua mọi tham số khác; giới hạn độ dài | Fuzz bộ phân tích link (task 7.2) |
| COL-T4 | I | Phiên bản cũ chứa nội dung đã xóa, bình luận đã giải quyết, thông tin cá nhân; người chỉ được xem lại đọc được (WRD-SEC-06) | Trung bình | Chỉ người có quyền Sửa xem lịch sử; gợi ý chạy kiểm tra tài liệu (Document Inspector) trước khi chia sẻ ra ngoài tổ chức | Scenario "Người chỉ có quyền Bình luận" |
| COL-T5 | I | Presence để lộ tên người đang xem cho người lạ có link | Thấp | Với phạm vi "Ai có link", người ngoài tổ chức hiện là "Người xem ẩn danh"; không hiện email ở bất kỳ phạm vi nào | Task 7.3 |
| COL-T6 | D | Một thành viên giữ khóa đoạn mãi, hoặc khóa nhiều đoạn, chặn cả nhóm | Thấp | Mỗi người tối đa một khóa; nhả khi rời đoạn hoặc mất heartbeat quá 60 giây; chủ tài liệu nhả khóa cưỡng bức được | Scenario "Mất kết nối khi đang giữ khóa"; task 6.4 |
| COL-T7 | T | Tệp .docx độc do thành viên gửi khi gộp (khai thác parser, trường tải dữ liệu từ xa) | Trung bình | Gộp dùng cùng parser đã fuzz (PLT-SEC-01, WRD-SEC-04); không cập nhật trường lấy dữ liệu từ xa (WRD-SEC-02) | Bộ fuzz hiện có; thêm ca gộp vào bộ quét đầu vào độc |
| COL-T8 | T, R | Mất chữ khi xung đột offline hoặc khi khóa hết hạn đang gõ dở | Trung bình | Không bao giờ ghi đè âm thầm; giữ cả hai bản và mở so sánh; mọi lần khôi phục tạo phiên bản mới | Scenario "Xung đột khi offline", "Mất kết nối khi đang giữ khóa" |
| COL-T9 | D | Tạo phiên bản hoặc tải tệp lớn liên tục làm cạn dung lượng lưu trữ | Thấp | Tối đa một phiên bản tự động mỗi 10 phút; hạn mức dung lượng theo tài khoản | Test hạn mức (task 5.4) |

## Kết luận

Hai mục mức Cao (COL-T2, COL-T3) đã có biện pháp, và kiểm chứng nằm trong `tasks.md` (7.1, 7.2). Change đủ điều kiện qua Cổng 1 về mặt bảo mật khi người làm backend xác nhận cách kiểm tra quyền theo tài nguyên ở D5, D6 của design.
