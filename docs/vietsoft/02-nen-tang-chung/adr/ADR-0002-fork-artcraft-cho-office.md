# ADR-0002: Soft fork bốn app ArtCraft làm nền cho VietWord, VietCell, VietSlide, VietPDF

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất**; phần VietWord ← WordCraft **bị thay thế** bởi [ADR-0013](ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026) |
| Ngày | 07/12/2026 |
| Người đề xuất | BA |
| Người quyết định | Tech Lead + Mentor/PO |
| Phạm vi | VietWord ← WordCraft, VietCell ← GridCraft, VietSlide ← DeckCraft, VietPDF ← PdfCraft |
| Tài liệu chi tiết | [../../00-dinh-huong/03-artcraft-va-chien-luoc-fork.md](../../00-dinh-huong/03-artcraft-va-chien-luoc-fork.md) |

## 1. Bối cảnh

ArtCraft có 4 app văn phòng viết bằng Rust, license MIT OR Apache-2.0, tự đánh giá "sẵn sàng cho công việc thật" khoảng 50–60% (tháng 10–11/2026). Đội VietSoft chủ yếu là thực tập sinh; tự xây từ đầu sẽ mất 1–2 năm mới tới mức đó.

## 2. Phương án

| Phương án | Mô tả | Kết luận |
|---|---|---|
| A. Xây từ đầu | Chỉ tham khảo ArtCraft | Loại: quá chậm |
| B. Hard fork | Sao chép một lần | Chỉ dùng làm dự phòng |
| **C. Soft fork** | Theo dõi upstream, merge hằng tuần, phần riêng nằm ở crate `vs-*`, đóng góp ngược phần dùng chung | **Chọn** |
| D. Plugin không fork | Chỉ viết plugin | Chưa khả thi: thiếu API plugin, không đổi được thương hiệu |

## 3. Quyết định

Chọn **C. Soft fork** theo quy tắc:

1. Nhánh `upstream/main` gương của storytold; nhánh `vietsoft/main` là sản phẩm.
2. Merge upstream mỗi thứ Hai qua PR tự động; PIC review, chạy test + corpus tiếng Việt + ma trận bộ gõ (rút gọn).
3. Tính năng VietSoft nằm trong crate riêng; sửa file upstream phải có đánh dấu `// VIETSOFT-PATCH:`. Mục tiêu: số dòng sửa trực tiếp vào file upstream < 2.000 dòng/app.
4. Đóng góp ngược các thay đổi chung (bảng mã tiếng Việt, locale công thức, dữ liệu chính tả, sửa lỗi IME). Mỗi quý đặt mục tiêu ít nhất 3 PR được upstream nhận/app.
5. Tuân thủ checklist license và thương hiệu L1–L7.

## 4. Hệ quả

**Tích cực:** Có ngay sản phẩm alpha để thử với sinh viên trong Sprint 0; đội tập trung vào khác biệt (Việt hóa, cloud, AI); hưởng cải tiến liên tục của upstream.

**Tiêu cực, chấp nhận:**
- Công merge hằng tuần (ước 0,5–1 ngày công/app/tuần).
- Phụ thuộc định hướng của upstream (ví dụ upstream không muốn có cloud).
- Phải kiểm soát chất lượng mã do AI của upstream sinh.

## 5. Chỉ số theo dõi

| Chỉ số | Mục tiêu |
|---|---|
| Độ trễ so với upstream | ≤ 2 tuần |
| Số dòng `VIETSOFT-PATCH` trong file upstream | < 2.000/app, giảm dần |
| PR đóng góp ngược được nhận | ≥ 3/app/quý |
| Thời gian merge upstream hằng tuần | ≤ 1 ngày công/app |

## 6. Điều kiện xem lại

- Upstream đổi license sang không mã nguồn mở, hoặc ngừng hoạt động > 3 tháng → chuyển hard fork.
- Công merge > 2 ngày công/app/tuần trong 4 tuần liên tiếp → rà soát lại kiến trúc cô lập.
