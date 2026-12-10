# ADR-0004: Cộng tác theo thang L0–L3; dùng Loro làm thư viện CRDT

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | VietNotion (CRDT gốc từ MVP), VietWord/VietCell/VietSlide (L0–L2 trước, L3 sau) |
| Cập nhật | 07/12/2026: với desktop-first ([ADR-0011](ADR-0011-desktop-first-windows-macos.md)), L2 của VietSlide có thể dời Beta nếu MVP chưa có backend; xem [5 bậc chia sẻ](../04-desktop-first-va-chia-se.md) |

## 1. Bối cảnh

Sinh viên chọn Google Docs vì cộng tác qua link. ArtCraft không có cloud. VietNotion xây mới nên có thể đặt CRDT làm mô hình dữ liệu từ đầu. Bốn app văn phòng có mô hình tài liệu riêng, đưa CRDT vào cần thiết kế lớn.

## 2. Thư viện CRDT ứng viên

| Tiêu chí | **Loro** | Yrs (Yjs bản Rust) | Automerge |
|---|---|---|---|
| License | MIT | Kiểm tra lại (repo yjs báo NOASSERTION trên GitHub API ngày 07/12/2026) | MIT |
| Lõi Rust, chạy WASM | Có | Có | Có |
| Văn bản có định dạng (rich text) | Có | Có (qua Y.Text + định dạng) | Có (mark) |
| Cây di chuyển được (cây trang, khối lồng) | **Có (movable tree)** | Không có sẵn, tự mô phỏng | Không có sẵn |
| Danh sách di chuyển phần tử (kéo thả khối) | Có (movable list) | Hạn chế | Hạn chế |
| Lịch sử, quay về phiên bản cũ (time travel) | Có | Hạn chế | Có |
| Hệ sinh thái, editor tích hợp sẵn | Đang phát triển | **Lớn nhất** (ProseMirror, Tiptap, BlockNote…) | Trung bình |
| Hoạt động (GitHub, 07/12/2026) | 6,3 nghìn sao, commit ngày 06/12/2026 | 23 nghìn sao (Yjs) | 6,8 nghìn sao |

## 3. Quyết định

1. **Thang cộng tác** như [kiến trúc tổng thể §4](../01-kien-truc-tong-the.md#4-thang-cộng-tác-l0l3): L0 (lưu, chia sẻ) và L1 (bình luận, đề xuất sửa) cho mọi app ở MVP; L2 (cùng có mặt + khóa theo đối tượng) cho VietSlide ở MVP; L3 cho VietNotion ở MVP.
2. **Loro** là thư viện CRDT mặc định, vì VietNotion cần cây trang và kéo thả khối (movable tree, movable list) và lịch sử phiên bản; đều là tính năng có sẵn của Loro. Yrs là phương án dự phòng nếu cần tương thích hệ sinh thái Yjs.
3. Server cộng tác chỉ chuyển tiếp và lưu bản cập nhật CRDT; xử lý quyền ở server.
4. Với Word/Cell/Slide, L3 cần một ADR riêng sau khi có spike: ánh xạ mô hình tài liệu ArtCraft sang cấu trúc CRDT.

## 4. Hệ quả

- VietNotion có cộng tác thời gian thực ngay MVP, là "app trình diễn" cho năng lực cộng tác của VietSoft.
- Bốn app văn phòng ra MVP nhanh hơn nhờ không phải giải bài toán CRDT trên OOXML.
- Rủi ro: hệ sinh thái Loro nhỏ hơn Yjs; phải tự viết lớp editor egui. Giảm thiểu: spike 1 tuần (SPK-NTN-01) đo hiệu năng với trang 5.000 khối.

## 5. Cách kiểm chứng

| Spike | Câu hỏi | Ngưỡng |
|---|---|---|
| SPK-NTN-01 | Loro chịu được trang 5.000 khối, 5 người sửa cùng lúc? | Đồng bộ ≤ 300 ms p95 trong LAN; tải trang ≤ 500 ms |
| SPK-SLD-01 | Khóa theo slide + presence cho VietSlide trên mô hình DeckCraft | 5 người cùng sửa 5 slide khác nhau không mất dữ liệu |
