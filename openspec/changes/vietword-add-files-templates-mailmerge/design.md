# Design: vietword-add-files-templates-mailmerge

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA, dựa trên [ghi chép tham khảo WordCraft §4.8, §5.1, §5.2](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md). **LamTHH hoàn thiện** các mục có nhãn [PIC]. Tech Lead duyệt trước Cổng 2.

## Context

- **Trộn thư** [Đã kiểm]: upstream có `engine/src/cmd/mailings/` (`merge.rs`, `recipients.rs`, `filter.rs`, `labels.rs`).
  - Nguồn dữ liệu: CSV/TSV/TXT nhiều bảng mã, .xlsx/.xlsm, .xls, .ods, danh sách gõ tay.
  - Field: `MERGEFIELD`, `IF`, `SKIPIF`, `NEXT`, `NEXTIF`, `MERGEREC`, `ADDRESSBLOCK`, `GREETINGLINE`.
  - Xem trước; trộn ra tài liệu mới; phong bì, nhãn.
  - Chưa có: trộn ra email, nguồn Outlook/Access.
- **Định dạng khác** [Đã kiểm]: các crate `docx`, `docbin` (đọc .doc), `formats` (TXT/MD/HTML/RTF/ODT/LaTeX).
- **PDF/A** [Đã kiểm]: `craft-pdf` có `PdfA2b` và `with_archival_validator`, nhưng `wordcraft-pdf` chưa gọi tới.
- **Mẫu**: là phần xây mới (nguồn M trong PRD). Mẫu FPT và NĐ 30 đã có requirement riêng (WRD-F9.1, F9.2).
- **Desktop-first** ([ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md)): bấm đúp tệp phải mở đúng app. Tên tệp từ macOS có thể ở dạng NFD (PLT-NFR-VI-02).
- ADR liên quan: ADR-0003 (OOXML native), ADR-0007 (xử lý tiếng Việt), ADR-0011.

## Goals / Non-Goals

**Goals**

- US-WRD-08: 200 giấy báo có số tiền bằng chữ trong 1 phút.
- Tệp trộn thư, tệp .docx tạo từ mẫu vẫn mở được bằng Word, không báo lỗi.
- Không mất dữ liệu âm thầm khi lưu sang định dạng kém hơn.

**Non-Goals**

- Ghi .doc nhị phân.
- Nguồn trộn thư trên cloud, trộn ra email.

## Decisions

### D1. Trộn thư: giữ engine upstream, thêm ba điểm

1. **Nhận diện bảng mã CSV.** [PIC] Kiểm tra upstream có đề xuất Windows-1258 không. Nếu không: thử UTF-8 trước, sau đó chấm điểm Windows-1258 theo tần suất ký tự có dấu tiếng Việt, rồi hiện đề xuất để người dùng xác nhận.
2. **Ánh xạ trường không khớp.** Trước khi trộn, so tên trường trong tài liệu với tên cột của nguồn. Trường thiếu thì hiện hộp thoại ánh xạ, lưu kết quả ánh xạ vào phần cấu hình trộn của tài liệu.
3. **Không tự kết nối (WRD-SEC-08).** `w:connectString` và `w:dataSource` trỏ ra ổ mạng UNC hoặc tệp ngoài chỉ được đọc sau khi người dùng đồng ý trên thanh thông báo. [PIC] Ghi lại hành vi hiện tại của upstream (T-WRD-24).

### D2. Đọc số thành chữ bằng cột dẫn xuất

Theo [ghi chép tham khảo WordCraft §4.8](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md):

- Người dùng chọn cột `SoTien` và kiểu "Số tiền bằng chữ". VietWord thêm cột ảo `SoTien_BangChu` vào nguồn dữ liệu lúc trộn.
- Tài liệu dùng `{ MERGEFIELD SoTien_BangChu }`, là field chuẩn của Word.
- Khai báo cột dẫn xuất (cột gốc, kiểu đọc, miền, đơn vị) lưu trong part `customXml` của VietSoft. Word bỏ qua part này, nên khi trộn bằng Word, field này để trống mà không báo lỗi.
- Quy tắc đọc số dùng `vs-text-vi::numwords`, chọn miền Bắc (linh, nghìn) hoặc miền Nam (lẻ, ngàn), có bộ test vector do kế toán duyệt.

### D3. Mở và lưu định dạng khác

- Mở .doc: đọc bằng `docbin`. Lệnh Lưu trên tệp .doc chuyển thành "Lưu thành .docx" cùng tên, giữ tệp gốc.
- Cảnh báo nội dung sẽ mất: mỗi định dạng đích khai báo một bảng năng lực (bình luận, thay đổi được theo dõi, field, chú thích cuối trang, section, hình nổi…). Trước khi lưu, đếm các đối tượng tài liệu có mà định dạng đích không chứa được, rồi hiện danh sách. [PIC] Lập bảng năng lực cho .odt, .rtf, .html, .md, .txt dựa trên mã của crate `formats`.
- Văn bản thuần: nhận BOM UTF-8, UTF-16 LE/BE. Không có BOM thì thử UTF-8 hợp lệ trước, sau đó Windows-1258, rồi hiện đề xuất.

### D4. Đăng ký loại tệp

- Windows: bộ cài khai báo ProgID và mục "Default Apps" cho .docx, .doc, .odt, .rtf, .md, .txt. Windows 10/11 không cho ứng dụng tự đặt làm mặc định, nên người dùng tự chọn; VietWord mở trang cài đặt tương ứng khi người dùng bấm "Đặt làm mặc định".
- macOS: khai báo `CFBundleDocumentTypes` trong `Info.plist` của gói ứng dụng.
- Đường dẫn tệp chuẩn hóa NFC trước khi đưa vào danh sách gần đây (PLT-NFR-VI-02), để cùng một tệp không hiện hai lần.

### D5. PDF/A-2b

- Nối `PdfA2b` và `with_archival_validator` của `craft-pdf` vào `wordcraft-pdf`, hộp thoại xuất và lệnh CLI (T-WRD-23).
- Kiểm tra trước khi xuất:
  - tùy chọn mã hóa (PDF/A không cho phép);
  - phông có cờ cấm nhúng;
  - đối tượng không chuyển được.
- CI chạy veraPDF như công cụ ngoài trên bộ tài liệu mẫu tiếng Việt.

### D6. Thư viện mẫu

- Mẫu là tệp `.dotx` đóng gói cùng ứng dụng, nên dùng được offline (T3). Mỗi mẫu có một tệp mô tả đi kèm (tên, nhóm, từ khóa, ảnh xem trước).
- Ô tìm kiếm dùng `vs-text-vi::fold`, khớp không dấu trên tên và từ khóa.
- "Mẫu của tôi" lưu trong thư mục dữ liệu người dùng của hệ điều hành.
- Chỗ cần điền dùng content control (`w:sdt`) có chữ hướng dẫn, để Word cũng hiển thị được.
- Nội dung mẫu do BA soạn mới, không sao chép mẫu của Microsoft hay nguồn không rõ license.

### D7. Vị trí mã

| Phần | Nơi đặt | Upstream |
|---|---|---|
| Nhận diện bảng mã CSV, ánh xạ trường | `engine/src/cmd/mailings/` | Có thể |
| Không tự kết nối nguồn trộn | `mailings`, `docx` | Có, nếu thiếu |
| Cột dẫn xuất, đọc số | `vs-text-vi::numwords`, lớp mở rộng trộn thư của VietSoft | Không |
| Bảng năng lực định dạng, cảnh báo mất nội dung | `formats`, `engine` | Có thể |
| PDF/A | `wordcraft-pdf` | Có |
| Thư viện mẫu, "Mẫu của tôi" | Crate giao diện VietSoft (`vs-*`) và gói mẫu | Không |
| Đăng ký loại tệp | Bộ cài Windows, `Info.plist` macOS | Không |

## License của phụ thuộc mới

| Phụ thuộc | License | Ghi chú |
|---|---|---|
| veraPDF | Kép GPL-3.0+ / MPL-2.0 [Cần kiểm chứng] | Chỉ chạy trong CI như công cụ ngoài, không liên kết và không phân phối cùng VietWord |
| Nội dung mẫu | Do VietSoft soạn | Ghi nguồn cho ảnh minh họa nếu có |

Phần mở .doc, PDF và lưu PDF dùng các crate ghi trong [design của vietword-fix-tester-files](../vietword-fix-tester-files/design.md#license-của-phụ-thuộc-mới). Ngoài ra không thêm crate bên ngoài nào cho phần mã chạy trong ứng dụng. Crate mới `vw-mailmerge` (tầng L2) của VietWord chỉ dùng các phụ thuộc đã có trong workspace: `quick-xml` và `zip` (MIT) để đọc .xlsx, `unicode-normalization` (MIT/Apache-2.0). Bảng mã Windows-1258 là bảng 128 ký tự tự viết theo bảng mã của Microsoft, không cần crate.

## Hiệu năng trên máy chuẩn

| Chỉ tiêu | Mục tiêu | Cách đo |
|---|---|---|
| Trộn 200 bản ghi ra tài liệu mới | ≤ 60 giây (spec) | Benchmark với tệp .xlsx mẫu |
| Mở .doc 50 trang | ≤ 3 giây (đề xuất) | Benchmark corpus |
| Xuất PDF/A-2b 50 trang | ≤ 8 giây (đề xuất; PDF thường là 5 giây theo WRD-NFR-05) | Benchmark |
| Mở thư viện mẫu | ≤ 1 giây (đề xuất) | Đo thủ công và benchmark giao diện |

## Risks / Trade-offs

- Cột dẫn xuất làm trường số tiền bằng chữ để trống khi trộn bằng Word. Chấp nhận, vì phương án switch riêng làm Word báo lỗi và phá tương thích (US-WRD-05).
- Đóng gói mẫu cùng ứng dụng làm bộ cài lớn thêm và chỉ cập nhật được qua bản phát hành. Chấp nhận ở MVP; mẫu qua mạng để sau khi có S3.

## Migration Plan

Không có dữ liệu cũ. Tài liệu trộn thư tạo bằng Word mở bình thường; chỉ hỏi khi có nguồn dữ liệu ngoài.

## Đã làm (17/12/2026)

> Nhánh `feat/mail-merge`. Ghi lại chỗ cài đặt khác bản phác thảo ở trên.

- **Vị trí mã (D7):** đọc danh sách và trộn nằm trong crate `vw-mailmerge` (L2); trường trộn là định dạng của chữ (`TextFormat::merge`, `vw-doc`); lệnh chèn trường là `merge.insert_field` của `vw-engine`; đọc/ghi `MERGEFIELD` và đọc `w:mailMerge` trong `vw-docx`; dòng lệnh `vietword-cli merge`. Trộn tạo tài liệu mới, không sửa tài liệu đang mở, nên không đi qua `Session::run`.
- **D1.1:** thử BOM, rồi UTF-8 hợp lệ, còn lại coi là Windows-1258 và báo trong `List::encoding` để giao diện đề xuất; người dùng đổi được.
- **D1.3:** `vw_docx::read` chỉ trả đường dẫn nguồn (`Loaded::merge_source`), không mở gì.
- **D2:** cột dẫn xuất nhận theo tên: trường `<cột>_BangChu` đọc số tiền của `<cột>` thành chữ, kèm "đồng", miền chọn lúc trộn. **Chưa** lưu khai báo cột dẫn xuất trong `customXml`; cần Tech Lead quyết có giữ cách đặt tên này không.
- **Chưa làm:** nguồn .xls, .ods, danh sách gõ tay; lọc bản ghi; IF, SKIPIF, ADDRESSBLOCK, GREETINGLINE; phong bì, nhãn; trường trộn trong đầu/chân trang (không được điền); bộ 50 test vector do kế toán duyệt (mới có bộ test của nhóm, task 2.5); QA chạy mẫu bằng Word (task 2.8).

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| FT-Q1 | Upstream có nhận diện CSV Windows-1258 không? | LamTHH | S1. Đã trả lời bằng cách làm: VietWord tự nhận diện (mục "Đã làm") |
| FT-Q2 | Khi mở tài liệu, upstream có tự đọc nguồn `mailMergeSource` không? | LamTHH (T-WRD-24) | S1. VietWord không đọc; test `a_network_data_source_is_named_in_full_and_not_opened` |
| FT-Q3 | Danh sách 7 mẫu tối thiểu đã đủ chưa, nhóm nào cần thêm? | PO, giảng viên, khảo sát M1 | Cổng 1 |
| FT-Q4 | Hồ sơ lưu trữ mà P4 nộp yêu cầu PDF/A mức nào (2b, 2u, 3)? | BA hỏi văn thư, pháp chế | Beta |
