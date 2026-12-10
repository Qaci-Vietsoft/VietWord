# vietword-add-core-authoring

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-core-authoring` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo) |
| Dòng trong sheet phân công | 1 Soạn và định dạng văn bản; 2 Kiểu và mục lục tự động; 3 Bảng, hình ảnh, hình vẽ; 4 Đầu trang, chân trang, số trang; 5 (phần chính tả tiếng Anh); 7 (phần tham chiếu chéo) |
| Tính năng PRD | WRD-F1.1–F1.4, F2.1–F2.4, F3.1–F3.3, F4.1–F4.3, F5.2, F5.6, F7.3 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Persona | P1 Sinh viên (chính); P4 Văn phòng; P3 Giảng viên (người kiểm tra số trang, mục lục, đánh số chương) |
| Trục tự chủ | T4 (định dạng mở: .docx khứ hồi được với Word); T3 (mọi tính năng chạy offline) |
| Cần threat model | Không. Change không thêm ranh giới tin cậy mới. Hai mối đe dọa liên quan đã có trong PRD và được viết thành scenario: WRD-SEC-02 (ảnh liên kết từ Internet), WRD-SEC-04 (parser docx) |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Spec `vietword` chưa có requirement nào cho bốn nhóm tính năng sinh viên dùng hằng ngày khi viết báo cáo: định dạng chữ và đoạn, kiểu và danh mục, bảng và hình, bố cục trang. Không có scenario thì QA thiếu tiêu chí chấp nhận, AI agent thiếu căn cứ khi triển khai.

Phần lớn các tính năng này upstream WordCraft đã có (nguồn C trong PRD), nên rủi ro không nằm ở việc thiếu lệnh. Rủi ro nằm ở ba chỗ: chữ tiếng Việt; tìm và sắp xếp theo tiếng Việt; độ trung thực khi mở lại bằng Microsoft Word, vì giảng viên kiểm tra số trang, mục lục và đánh số chương trên Word ([technical-design §4.1–4.4](../../../docs/vietsoft/03-ung-dung/vietword/technical-design.md)).

## What Changes

- Thêm 16 requirement cho dòng 1–4 của sheet, cộng chính tả tiếng Anh (dòng 5) và tham chiếu chéo (dòng 7). Tính năng nào ghi vào tệp đều có scenario khứ hồi với Microsoft Word. Tính năng nào nhập, hiển thị, tìm hoặc sắp xếp chữ đều có scenario dữ liệu tiếng Việt có dấu.
- Sửa requirement "Mục lục tự động (WRD-F2.2)": số trang trong mục lục phải đúng cả khi chính mục lục dài thêm làm các trang sau bị đẩy đi; dòng mục lục bấm được.
- Viết thành hành vi bắt buộc các điểm riêng của tiếng Việt:
  - Tìm không phân biệt dấu. Chữ dựng sẵn (NFC) và chữ tổ hợp (NFD) khớp nhau.
  - Sắp xếp bảng theo thứ tự chữ cái tiếng Việt: ă, â, đ, ê, ô, ơ, ư là chữ cái riêng.
  - "Số từ" đếm theo khoảng trắng như Word, cộng một dòng số từ ước lượng theo tách từ có nhãn riêng.
  - Kiểu dựng sẵn lưu dưới tên chuẩn của Word, chỉ đổi tên hiển thị.
  - Nhãn chú thích "Hình", "Bảng" lưu dạng chữ trong tệp, không đổi theo ngôn ngữ giao diện của người mở.
  - Căn đều hai bên không ngắt âm tiết bằng gạch nối.
- Số liệu mới, **cần PO và Tech Lead chốt ở Cổng 1**: tìm trong tài liệu 300 trang ra kết quả đầu tiên ≤ 1 giây trên máy chuẩn.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `vietword`: thêm 16 requirement; sửa "Mục lục tự động (WRD-F2.2)". Change này không đụng tới "Chính tả tiếng Việt (WRD-F5.1)", requirement mà change `vietword-add-vietnamese-spellcheck` đang sửa.

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Chủ yếu là kiểm thử và Việt hóa tính năng upstream. Mã mới: `vs-text-vi::fold` cho tìm không dấu; bảng collation `vi` trong `crates/doc/src/collate.rs`; dòng đếm từ ước lượng; bộ kiểu và nhãn chú thích tiếng Việt; cảnh báo phông thiếu chữ tiếng Việt |
| Upstream | Bảng collation `vi` làm PR upstream trước. Lỗi độ trung thực tìm ra qua corpus gửi thành issue upstream |
| Kiểm thử | Corpus docx (PLT-NFR-20, WRD-NFR-06) là căn cứ cho mọi scenario khứ hồi. Người vận hành Word (QA) ghi bản tham chiếu theo quy tắc tách vai trò ([technical-design §2.3](../../../docs/vietsoft/03-ung-dung/vietword/technical-design.md)) |
| Hiệu năng | Không làm chậm gõ (PLT-NFR-02). Tìm không dấu dùng bản gấp có cache theo đoạn |
| App khác | `vs-text-vi::fold` và collation `vi` dùng lại cho VietCell, VietPDF, VietNotion |
| Tài liệu người dùng | Hướng dẫn tiếng Việt cho tìm không dấu, đánh số chương, danh mục hình và bảng, đầu trang theo phần |

## Ngoài phạm vi

- Công thức toán (WRD-F3.4, Beta), nhúng bảng hoặc biểu đồ VietCell (WRD-F3.5, GA), cột, watermark, viền trang (WRD-F4.4, Beta). Mỗi mục sẽ là change riêng.
- Chính tả tiếng Việt và nhận diện ngôn ngữ đoạn: thuộc change `vietword-add-vietnamese-spellcheck`.
- Chú thích cuối trang, trích dẫn và đánh số trang theo phần: đã có trong spec hiện hành (WRD-F7.1, WRD-F7.2, WRD-F4.3).

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Phân trang khác Word làm số trang trong mục lục và danh mục lệch (WRD-R1) | Đo các scenario khứ hồi bằng corpus; WRD-NFR-06 là ngưỡng chấp nhận; ưu tiên font tương thích mét |
| PR collation `vi` lên upstream bị chậm | Vá tạm trong fork, theo dõi PR (SPK-WRD-07) |
| Danh sách đa cấp của upstream còn thiếu một số trường hợp (`isLgl`, list style) | Scenario "Chương số La Mã, mục số Ả Rập" là tiêu chí; sửa ở upstream nếu thiếu |
| Số từ khác số "thật" của tiếng Việt khiến người dùng thắc mắc | Giữ "Số từ" theo cách Word đếm; số ước lượng theo tách từ hiện riêng, có nhãn rõ |
| Dòng đếm từ ước lượng phụ thuộc từ điển từ ghép của `vs-proof-vi` (T-WRD-07) | Xếp task 2.8 sau T-WRD-07; nếu trễ, tách dòng này sang change sau mà không chặn các requirement khác |
