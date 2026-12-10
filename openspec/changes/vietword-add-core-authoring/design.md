# Design: vietword-add-core-authoring

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA, dựa trên [technical-design.md](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md) (đọc mã WordCraft commit `2f964f5`). **LamTHH hoàn thiện** các mục có nhãn [PIC]. Tech Lead duyệt trước Cổng 2.

## Context

- Phần lớn 16 requirement ứng với tính năng upstream đã có, theo ghi chép tham khảo WordCraft §4.1–4.4 [Đã kiểm]:
  - thuộc tính ký tự và đoạn, chuỗi kế thừa style;
  - danh sách 9 cấp;
  - tìm và thay thế có biểu thức chính quy;
  - style, mục lục và danh mục hình/bảng dạng field;
  - bảng (upstream tự chấm 78%); hình, shape, text box (64%);
  - section, header/footer (74%);
  - chính tả tiếng Anh dùng SCOWL;
  - tham chiếu chéo (`REF`, `SEQ`).
- Việc của VietSoft gồm ba phần:
  1. Việt hóa: tìm không dấu, collation, đếm từ, bộ kiểu, nhãn chú thích.
  2. Đo độ trung thực với Word bằng corpus.
  3. Sửa lỗi upstream khi scenario không đạt.
- Ràng buộc:
  - Độ trễ gõ p95 ≤ 16 ms (PLT-NFR-02).
  - Mọi tính năng là lệnh chạy qua `Session::run` (`AGENTS.md` mục 14 của upstream).
  - Không tự chuẩn hóa NFC khi mở tệp (ghi chép tham khảo WordCraft §3.1), để giữ XML gốc của đoạn chưa sửa.
- ADR liên quan: [ADR-0002](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0002-fork-artcraft-cho-office.md) (fork ArtCraft), [ADR-0003](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0003-dinh-dang-file-ooxml-native.md) (OOXML native), [ADR-0007](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0007-xu-ly-tieng-viet.md) (xử lý tiếng Việt).

## Goals / Non-Goals

**Goals**

- Mọi scenario khứ hồi đạt trên corpus 30 tệp ở Sprint 0 và 300 tệp trước Beta.
- Tìm không dấu, sắp xếp tiếng Việt và đếm từ nằm trong `vs-text-vi` để các app khác dùng lại.
- Thay đổi dùng chung (collation) đi upstream trước, tránh fork lâu dài phần lõi.

**Non-Goals**

- Khớp bố cục Word tuyệt đối. Ngưỡng là WRD-NFR-06: lệch ≤ 1 trang ở ≥ 90% tài liệu corpus.
- Các tính năng Beta/GA của E3 và E4 (công thức, nhúng VietCell, watermark).

## Decisions

### D1. Tìm trên bản gấp, thay thế trên văn bản gốc

- `vs-text-vi::fold` tạo bản gấp: NFD, bỏ dấu thanh và dấu mũ/móc, `đ` → `d`, hạ chữ thường. Kèm theo là `Vec<u32>` ánh xạ offset bản gấp về offset gốc. Biểu thức chính quy chạy trên bản gấp; kết quả ánh xạ ngược trước khi trả về engine.
- Bản gấp tính một lần cho mỗi đoạn, cache theo bộ đếm thay đổi của `Paragraph`. Chỉ dựng khi hộp thoại tìm được mở.
- Khi bật "Phân biệt dấu": so khớp trên bản NFC (giữ dấu), nên chữ NFD trong tài liệu vẫn khớp chữ NFC người dùng gõ.
- [PIC] Kiểm tra Find của upstream (`engine/src/cmd/find_pattern.rs`) có điểm nối để thay bộ so khớp không, hay phải sửa trực tiếp.

### D2. Collation tiếng Việt

- Bảng `vi` trong `crates/doc/src/collate.rs`:
  - `ă`, `â`, `đ`, `ê`, `ô`, `ơ`, `ư` là chữ cái riêng, có trọng số chính.
  - Dấu thanh là trọng số phụ theo thứ tự ngang, huyền, hỏi, ngã, sắc, nặng (khớp CLDR `vi`, PLT-NFR-VI-04).
  - Chữ ghép (ch, ng, nh…) không tách thành chữ cái riêng.
- Dùng cho sắp xếp bảng (WRD-F3.1). Về sau dùng cho chỉ mục và danh mục tài liệu tham khảo.
- Làm thành PR upstream trước (T-WRD-09).

### D3. Đếm từ

- "Số từ" giữ cách đếm của upstream (theo khoảng trắng), trùng với field `NUMWORDS` của Word.
- "Số từ (ước lượng theo tách từ)": tách từ bằng từ điển từ ghép của `vs-proof-vi` (tầng 2, T-WRD-07). Task này xếp sau T-WRD-07.

### D4. Bộ kiểu và nhãn chú thích

- Không tạo style mới tên "Tiêu đề 1". Giữ `w:name="heading 1"`, chỉ dịch tên hiển thị qua catalog giao diện. Style riêng của VietSoft dùng tiền tố `VS` trong `styleId`.
- Nhãn "Hình", "Bảng", "Biểu đồ", "Công thức" ghi dạng chữ trong tài liệu (`SEQ Hình`), nên người mở bằng Word tiếng Anh vẫn thấy "Hình".

### D5. Mục lục ổn định số trang

- Lặp: dàn trang, tính số trang, cập nhật field, dàn trang lại. Dừng khi số trang không đổi, tối đa 3 vòng.
- [PIC] Kiểm tra `references/toc.rs` đã lặp chưa (T-WRD-14). Nếu chưa, gửi PR upstream.

### D6. Ảnh liên kết từ xa (WRD-SEC-02)

- Khi mở tệp, không cập nhật field `INCLUDEPICTURE` hay `INCLUDETEXT` trỏ ra mạng. Hiển thị ảnh đã lưu sẵn trong tệp nếu có.
- Thanh thông báo kèm nút "Tải ảnh"; người dùng bấm mới tải.
- [PIC] Ghi lại hành vi hiện tại của upstream trước khi sửa.

### D7. Cảnh báo phông thiếu chữ tiếng Việt

- Khi người dùng chọn phông, kiểm tra phông có đủ 134 chữ cái có dấu (PLT-NFR-VI-05). Kết quả cache theo phông.
- Chữ thiếu glyph rơi sang phông dự phòng **cho cả cụm ký tự**, tránh chữ gốc một phông, dấu một phông.
- [PIC] Đo thời gian kiểm tra độ phủ một phông trên máy chuẩn.

### D8. Kiểm thử độ trung thực

- Scenario "mở bằng Microsoft Word" theo quy trình tách vai trò: QA vận hành Word, ghi kết quả thành đặc tả; PIC chỉ đọc đặc tả.
- Phần tự động: `cargo xtask docx-corpus` so chữ và số trang. Phần thuộc tính (tên style, ô gộp, liên kết header, kiểu bao chữ) kiểm bằng cách đọc lại XML đã lưu.

### D9. Vị trí mã

| Phần | Nơi đặt | Upstream |
|---|---|---|
| Bản gấp và ánh xạ offset | `vs-text-vi` | Không |
| Bộ so khớp Find dùng bản gấp | `engine/src/cmd/find_pattern.rs` | Có thể (điểm nối) |
| Collation `vi` | `crates/doc/src/collate.rs` | Có |
| Đếm từ ước lượng | Lệnh mới trong `engine`, dùng `vs-proof-vi` | Không |
| Bộ kiểu, nhãn chú thích | Catalog giao diện, mẫu mặc định | Một phần (catalog i18n) |
| Ảnh liên kết từ xa | `layout/src/fields.rs`, `engine` | Có, nếu upstream đang tự tải |
| Cảnh báo phông | `fonts`, `ui-egui` | Có thể |

## License của phụ thuộc mới

Không thêm phụ thuộc bên ngoài. Nếu `vs-text-vi` cần crate chuẩn hóa Unicode, [PIC] ghi tên, license và kiểm tra với `standards/licences.md` của craft-contrib trước khi dùng.

## Hiệu năng trên máy chuẩn

Máy chuẩn: i5 thế hệ 10, RAM 8 GB, GPU tích hợp.

| Chỉ tiêu | Mục tiêu | Cách đo |
|---|---|---|
| Tìm "nguyen" trong tài liệu 300 trang | Kết quả đầu tiên ≤ 1 giây (spec) | Benchmark trong CI |
| Thay tất cả 1.000 chỗ | ≤ 2 giây, một bước hoàn tác (đề xuất) | Benchmark |
| Gõ trong lúc dựng bản gấp | p95 ≤ 16 ms (PLT-NFR-02) | Công cụ đo độ trễ gõ của dự án |
| Cập nhật mục lục báo cáo 80 trang | ≤ 3 giây (đề xuất) | Benchmark |
| Sắp xếp bảng 1.000 hàng | ≤ 1 giây (đề xuất) | Benchmark |

## Risks / Trade-offs

- Giữ "Số từ" theo Word nghĩa là con số không phản ánh số từ thật của tiếng Việt. Chấp nhận, vì giảng viên kiểm tra bằng Word.
- Bản gấp tốn thêm bộ nhớ khoảng bằng lượng chữ của tài liệu. Chấp nhận, chỉ dựng khi mở hộp thoại tìm.
- Sửa lỗi độ trung thực ở upstream tốn thời gian hơn vá trong fork, nhưng tránh phải vá lại mỗi lần nâng commit upstream.

## Migration Plan

Không có dữ liệu cần chuyển. Tài liệu Word cũ dùng style tự đặt tên tiếng Việt được giữ nguyên.

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| CA-Q1 | Upstream có nhận PR collation `vi` không? Có cần RFC không? | Tech Lead (SPK-WRD-07) | S0 |
| CA-Q2 | Find của upstream có điểm nối để thay bộ so khớp không? | LamTHH | S1 |
| CA-Q3 | Ngưỡng 1 giây cho tìm trong 300 trang có hợp lý không? | PO, Tech Lead | Cổng 1 |
| CA-Q4 | Upstream xử lý `INCLUDEPICTURE` trỏ ra mạng thế nào khi mở tệp? | LamTHH | S1 |
