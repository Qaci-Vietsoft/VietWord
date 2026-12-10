# Design: vietword-add-vietnamese-spellcheck

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA. **LamTHH hoàn thiện** các mục có nhãn [PIC] sau khi làm A1–A5 với WordCraft và SPK-WRD-01. Tech Lead duyệt trước Cổng 2.

## Context

- `craft-proof` của ArtCraft là khung kiểm tra chính tả chạy offline, dùng chung cho các app. Chưa có dữ liệu và quy tắc tiếng Việt.
- ADR-0007 quyết định chính tả tiếng Việt là crate riêng `vs-proof-vi` gồm 3 tầng; change này làm tầng 1 và 2.
- Hàm chuẩn hóa NFC, gập dấu và kiểm tra âm tiết lấy từ `vs-text-vi` (`normalize`, `fold`, `syllable`).
- Ràng buộc hiệu năng: PLT-NFR-02 (độ trễ gõ p95 ≤ 16 ms), WRD-NFR-04 (100 trang ≤ 10 giây).

## Goals / Non-Goals

**Goals**

- Bắt lỗi âm tiết không tồn tại ("nghành", "ngiệp") và các cặp nhầm lẫn phổ biến có trong từ điển ("sử lý", "chuẩn đoán").
- Gợi ý sửa xếp theo khả năng, tối đa 5.
- Không gửi nội dung ra khỏi máy.
- Dùng lại được cho VietSlide, VietMail, VietNotion.

**Non-Goals**

- Lỗi cần ngữ cảnh câu (tầng 3), ngữ pháp, văn phong.
- Kiểm tra chính tả tiếng Anh (đã có ở upstream, giữ nguyên).

## Decisions

### D1. Kiến trúc 2 tầng

| Tầng | Đầu vào | Cách làm | Kết quả |
|---|---|---|---|
| 1. Âm tiết | Một token đã NFC | `vs-text-vi::syllable`: tách phụ âm đầu, vần, thanh; kiểm tra tổ hợp hợp lệ (ví dụ "ngh" chỉ đi trước i, e, ê) | Hợp lệ / không hợp lệ |
| 2. Từ điển | Chuỗi 1–4 âm tiết liên tiếp | Tra từ điển từ nhiều âm tiết + bảng cặp lỗi thường gặp | Lỗi + danh sách gợi ý |

Một âm tiết hợp lệ đứng riêng **không** bị gạch chân ở tầng 2 trừ khi nằm trong bảng cặp lỗi (tránh báo sai cho từ hiếm hoặc tên riêng).

### D2. Sinh và xếp hạng gợi ý

- Ứng viên sinh từ: (a) bảng cặp lỗi (s↔x, tr↔ch, d↔gi↔r, l↔n, hỏi↔ngã, các vần dễ nhầm như "uyên/uyêng"); (b) khoảng cách chỉnh sửa trên chuỗi đã gập dấu, sau đó khôi phục dấu theo từ điển.
- Xếp hạng: tần suất từ trong kho ngữ liệu × trọng số loại lỗi. [PIC] chọn công thức cụ thể và đo trên bộ test.

### D3. Cấu trúc dữ liệu từ điển

- Từ điển lưu dạng FST (crate `fst`, MIT/Unlicense) để tra cứu nhanh, bộ nhớ nhỏ; khóa là dạng NFC, có thêm chỉ mục theo dạng gập dấu để sinh ứng viên.
- Đóng gói cùng ứng dụng; bản cập nhật tải về có chữ ký của VietSoft (dùng chung cơ chế với dữ liệu ngày lễ, PLT-LEG-40).
- [PIC] ước lượng kích thước sau khi có nguồn từ điển (VI-4). Ngân sách đề xuất: ≤ 15 MB trên đĩa, ≤ 40 MB RAM.

### D4. Lập lịch kiểm tra

- Kiểm tra đoạn đang sửa sau 300 ms không gõ (debounce), chạy trên luồng nền; không bao giờ chặn luồng giao diện.
- Kiểm tra nền toàn tài liệu khi mở, theo từng đoạn, ưu tiên đoạn đang hiển thị.
- Kết quả gắn theo phiên bản đoạn; bỏ kết quả cũ nếu đoạn đã đổi.

### D5. Vùng bỏ qua

Bỏ qua token khớp: URL, email, đường dẫn tệp, chuỗi viết hoa toàn bộ (≥ 2 ký tự), chuỗi có chữ số, nội dung trong kiểu "Code"/khối mã, trường (field) và siêu liên kết.

### D6. Nhận diện ngôn ngữ đoạn

- Tỷ lệ âm tiết tiếng Việt hợp lệ có dấu trong đoạn; nếu đa số âm tiết hợp lệ nhưng không có dấu, gắn cờ "tiếng Việt không dấu".
- [PIC] so sánh với thư viện nhận diện ngôn ngữ có sẵn (kiểm tra license) trên 500 đoạn mẫu.

### D7. Từ điển cá nhân

- Lưu cục bộ dạng văn bản NFC, mỗi dòng một từ.
- Đồng bộ qua dịch vụ cài đặt người dùng của VietSoft, mã hóa phía máy chủ khi lưu (at rest). Xem [threat-model.md](threat-model.md).

### D8. Vị trí mã và upstream

| Phần | Nơi đặt |
|---|---|
| Quy tắc âm tiết, bảng cặp lỗi, từ điển | `vs-proof-vi` (repo VietSoft) |
| Điểm nối ngôn ngữ mới trong `craft-proof` | Đã xác nhận là thiếu: ngôn ngữ chọn bằng `enum ProofLang` và mảng tĩnh `LANGUAGES`, không có plug-in. Đề xuất PR upstream thêm `ProofLang::Vi` và điểm đăng ký engine ngoài; tạm thời patch trong fork |
| Giao diện gạch chân, menu gợi ý | Dùng của WordCraft, chỉ Việt hóa chuỗi |

## License của phụ thuộc mới

| Phụ thuộc | License | Ghi chú |
|---|---|---|
| `fst` | MIT hoặc Unlicense | Tương thích |
| Nguồn từ điển tiếng Việt | Chờ VI-4 | Không dùng nguồn không rõ license; ghi nguồn trong NOTICE |
| Kho ngữ liệu tính tần suất | Chờ VI-4 | Chỉ dùng thống kê tần suất, không phân phối văn bản gốc |

## Hiệu năng trên máy chuẩn

| Chỉ tiêu | Mục tiêu | Cách đo |
|---|---|---|
| Kiểm tra 1 đoạn 100 từ | ≤ 5 ms | Benchmark trong CI |
| Toàn tài liệu 100 trang | ≤ 10 giây (WRD-NFR-04) | Tài liệu mẫu trong corpus |
| Độ trễ gõ khi đang kiểm tra nền | p95 ≤ 16 ms (PLT-NFR-02) | Đo bằng công cụ đo độ trễ gõ của dự án |
| RAM thêm | ≤ 40 MB | Đo khi mở tài liệu 100 trang |

## Risks / Trade-offs

- Ưu tiên độ chính xác (ít báo sai) hơn độ phủ ở bản đầu: chấp nhận bỏ sót một số lỗi để người dùng không tắt tính năng.
- Không gạch chân âm tiết hợp lệ đứng riêng: bỏ sót lỗi kiểu "dành" thay "giành"; để tầng 3 xử lý.

## Migration Plan

Không có dữ liệu cũ cần chuyển. Tính năng bật mặc định cho đoạn tiếng Việt; người dùng tắt được trong cài đặt.

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| D-Q1 | Nguồn từ điển nào đạt yêu cầu license và chất lượng? | LamTHH (VI-4) | S0 |
| D-Q2 | `craft-proof` có hỗ trợ kiểm tra theo cụm nhiều token không, hay chỉ từng từ? | **Đã trả lời (07/12/2026):** chính tả từng từ; hàm ngữ pháp của mỗi ngôn ngữ nhận cả đoạn, đủ để cài tầng ngữ cảnh. Xem [ghi chép tham khảo WordCraft §4.5](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md#45-kiểm-tra-chính-tả-tiếng-việt-và-tiếng-anh-wrd-f51f55) | Xong |
| D-Q3 | Có thu thập được bài viết sinh viên (đã ẩn danh, có đồng ý) để xây bảng cặp lỗi không? | BA, mentor | S1 |
