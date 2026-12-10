# ADR-0013: VietWord tự phát triển, chỉ tham khảo cách làm của WordCraft

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đã quyết định** (PO, 10/12/2026) |
| Ngày | 10/12/2026 |
| Người đề xuất | PO |
| Phạm vi | VietWord. VietCell, VietSlide, VietPDF vẫn theo ADR-0002 cho tới khi có ADR riêng |
| Thay thế | [ADR-0002](ADR-0002-fork-artcraft-cho-office.md) cho phần VietWord ← WordCraft |
| Repo | `Qaci-Vietsoft/VietWord` |

## 1. Bối cảnh

ADR-0002 chọn soft fork WordCraft: giữ lịch sử upstream, merge hằng tuần, phần riêng nằm ở crate `vs-*`. Làm vậy thì sản phẩm mang mã, tên crate (`wordcraft-*`), tệp license, tài sản và quy tắc đóng góp của ArtCraft, và VietWord phụ thuộc định hướng của họ. PO quyết định VietWord là sản phẩm của VietSoft, mã do đội viết, tên và thương hiệu riêng.

WordCraft vẫn là nguồn học rất tốt. Mã của họ license MIT OR Apache-2.0, đọc công khai được. Họ đã giải nhiều bài toán VietWord cũng gặp: mô hình tài liệu, lớp lệnh, hoàn tác, giữ nguyên phần .docx chưa hiểu, lưu an toàn, máy chủ MCP.

## 2. Phương án

| Phương án | Kết luận |
|---|---|
| A. Tự phát triển, tham khảo cách làm của WordCraft | **Chọn** |
| B. Soft fork (ADR-0002) | Loại cho VietWord: mang tên, mã và license của bên khác vào sản phẩm |
| C. Hard fork rồi đổi tên | Loại: vẫn là mã của họ, phải giữ thông báo license; đổi tên 421.000 dòng không làm nó thành mã của đội |

## 3. Quyết định

1. Repo `Qaci-Vietsoft/VietWord` chỉ chứa mã đội VietSoft viết. Không merge, không vendor, không thêm git dependency tới repo của storytold/ArtCraft.
2. **Được** đọc mã, tài liệu, issue của WordCraft (MIT/Apache) để học kiến trúc, thuật toán, cách kiểm thử, và các bẫy của .docx.
3. **Không** chép mã. Đọc xong thì tự viết lại theo cách hiểu của mình, theo spec của VietSoft. Nếu buộc phải dùng nguyên một đoạn (bảng số liệu, hằng số đặc tả), phải ghi nguồn và giữ thông báo license MIT/Apache của đoạn đó trong `THIRD_PARTY_NOTICES.md`; Tech Lead duyệt từng trường hợp.
4. Không dùng tên "Craft", "WordCraft", "ArtCraft" trong tên crate, tên lệnh, giao diện hay tài liệu người dùng. Crate dùng tiền tố `vw-` (riêng VietWord) và `vs-` (dùng chung các app VietSoft).
5. Không đọc mã GPL/LGPL/AGPL (giữ quy tắc clean-room ở [03-reverse-engineering-hop-phap.md](../../01-quy-trinh/03-reverse-engineering-hop-phap.md)).
6. Trong design của các change, mục nói "upstream đã có" được hiểu là **"bản tham khảo đã làm thế này"**, không phải "có sẵn để dùng". Không gửi PR upstream như một phần công việc của VietWord.
7. Phát triển theo **test-driven**: mỗi scenario trong `spec.md` thành một test viết trước khi cài đặt.
8. License của chính VietWord chờ trả lời câu hỏi Q4 (có mở mã nguồn không). Tới khi đó repo không kèm tệp license.

## 4. Kiến trúc khởi đầu

Học cách phân tầng của bản tham khảo, nhưng cắt gọn cho MVP:

| Tầng | Crate | Việc |
|---|---|---|
| L0 | `vs-text-vi` | Chữ tiếng Việt: gấp dấu kèm ánh xạ offset, collation, danh sách chữ có dấu (ADR-0007) |
| L1 | `vw-doc` | Mô hình tài liệu: khối (đoạn, bảng), run, style; **ID ổn định** cho mọi khối (WRD-F14.1) |
| L2 | `vw-docx` | Đọc, ghi .docx; giữ nguyên phần chưa hiểu (ADR-0003) |
| L2 | `vw-layout` | Ngắt dòng, ngắt trang |
| L3 | `vw-engine` | Phiên, lớp lệnh có schema, hoàn tác, lô nguyên tử, cờ nguồn gốc của thay đổi (người hay agent) |
| L4 | `vw-agent` | Dàn ý, đọc theo khoảng, tìm, kiểm tra dạng dữ liệu (`vietword-agent`) |
| L5 | `vw-mcp`, `vw-cli` | Cổng MCP, dòng lệnh |
| L6 | `vw-app` | Giao diện egui. **Làm tạm**, chờ design system của viện |

Tầng dưới không phụ thuộc tầng trên; không crate nào dưới L6 phụ thuộc egui.

## 5. Hệ quả

**Tích cực**

- Sản phẩm, tên và mã thuộc VietSoft; trả lời được câu hỏi tự chủ trục T1 mà không vướng thương hiệu bên khác.
- Thiết kế agent-ready (AR-01..AR-10) đưa vào lõi ngay từ đầu, không phải vá vào mã của người khác.
- Không tốn công merge upstream hằng tuần.

**Tiêu cực, phải xử lý**

- **Khối lượng tăng mạnh.** Bản tham khảo có khoảng 421.000 dòng Rust; ước lượng 115–160 ngày công trong ghi chép tham khảo WordCraft §8 giả định có sẵn upstream và **không còn đúng**. PO và Tech Lead phải thu hẹp phạm vi MVP và lập lại kế hoạch trước Cổng 1. Rủi ro R-01 (phạm vi 8 app với đội thực tập) tăng.
- Cột "Nguồn" trong PRD (C có sẵn, V Việt hóa, M xây mới): mọi tính năng VietWord giờ là M. PIC ước lượng lại effort.
- Độ trung thực .docx và phân trang (WRD-R1) phải tự giải; corpus kiểm thử càng quan trọng.

## 6. Chỉ số theo dõi

| Chỉ số | Mục tiêu |
|---|---|
| Tỷ lệ scenario trong spec có test tự động | 100% cho requirement đã cài |
| Đoạn mã có nguồn ngoài ghi trong `THIRD_PARTY_NOTICES.md` | 0 là tốt nhất; mỗi mục có Tech Lead duyệt |
| Phụ thuộc mới có license nằm trong checklist L1–L7 | 100% |

## 7. Điều kiện xem lại

- Sau 2 sprint, nếu tốc độ không đủ cho phạm vi MVP đã thu hẹp, PO xem lại phạm vi trước, không quay lại fork.
