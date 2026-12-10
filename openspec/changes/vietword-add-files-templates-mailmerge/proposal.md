# vietword-add-files-templates-mailmerge

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Change ID | `vietword-add-files-templates-mailmerge` |
| Tác giả proposal + specs | BA |
| Tác giả design + tasks | LamTHH (BA viết bản phác thảo) |
| Dòng trong sheet phân công | 8 Trộn thư (mail merge); 10 Nhập, xuất file; 11 Template các kiểu văn bản phổ biến |
| Tính năng PRD | WRD-F8.1, F8.2, F9.3, F10.4, F10.5 ([PRD VietWord](../../../docs/vietsoft/03-ung-dung/vietword/PRD.md)) |
| Persona | P4 Văn phòng (trộn thư, PDF/A, mở tệp cũ); P1 Sinh viên (mẫu đơn, thư, CV; mở và lưu .md, .odt) |
| Trục tự chủ | T4 (định dạng mở: .odt, PDF/A, đọc .doc cũ); T3 (mẫu đóng gói cùng ứng dụng, dùng được offline) |
| Cần threat model | Không. Change không thêm ranh giới tin cậy mới. Hai mối đe dọa đã có trong PRD được viết thành scenario hoặc task: WRD-SEC-08 (nguồn trộn thư trỏ ra ổ mạng), WRD-SEC-04 (parser các định dạng nhập) |
| Trạng thái | Draft, chờ Cổng 1 |

## Why

Mentor bổ sung ba dòng vào sheet phân công: trộn thư, nhập/xuất file, mẫu văn bản phổ biến. Spec hiện hành mới có một phần nhỏ của ba dòng này. Có đọc số thành chữ trong trộn thư (WRD-F8.2), mở/lưu .docx (WRD-F10.1), xuất PDF (WRD-F10.3), mẫu báo cáo FPT và mẫu NĐ 30 (WRD-F9.1, F9.2). Chưa có:

- trộn thư nói chung;
- mở .doc, .odt, .rtf, .md và lưu sang các định dạng đó;
- PDF/A cho hồ sơ lưu trữ;
- mẫu đơn, thư, CV mà sinh viên và nhân viên văn phòng dùng thường xuyên.

Nhân viên văn phòng (P4) gửi giấy mời, giấy báo cho hàng trăm người từ danh sách Excel (US-WRD-08) và phải mở file .doc cũ. Sinh viên (P1) cần mẫu đơn xin nghỉ học, thư xin việc, CV tiếng Việt viết đúng xưng hô.

## What Changes

- Thêm "Trộn thư từ danh sách (WRD-F8.1)":
  - nguồn CSV, .xlsx, .xls, .ods hoặc gõ tay;
  - xem trước, lọc bản ghi, ánh xạ trường không khớp;
  - trộn 200 bản ghi ≤ 60 giây;
  - không tự kết nối nguồn dữ liệu ngoài khi mở tài liệu (WRD-SEC-08).
- Thêm "Mở và lưu các định dạng khác (WRD-F10.5)":
  - mở .doc, .odt, .rtf, .html, .md, .txt; lưu sang .odt, .rtf, .html, .md, .txt;
  - cảnh báo nội dung sẽ mất khi lưu sang định dạng kém hơn;
  - đọc đúng bảng mã văn bản thuần;
  - đăng ký loại tệp với Windows và macOS (desktop-first, [ADR-0011](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md)).
- Thêm "Xuất PDF/A để lưu trữ (WRD-F10.4)": PDF/A-2b đạt kiểm định độc lập, báo trước khi tùy chọn không tương thích.
- Thêm "Thư viện mẫu văn bản thông dụng (WRD-F9.3)": thư viện mẫu tiếng Việt theo nhóm, tìm không dấu, dùng offline, lưu mẫu riêng.
- Sửa "Trường đọc số thành chữ trong trộn thư (WRD-F8.2)":
  - thêm cách đọc miền Nam;
  - thêm yêu cầu mẫu mở bằng Word không báo lỗi trường, theo thiết kế "cột dẫn xuất" đã chốt trong [technical-design §4.8](../../../docs/vietsoft/03-ung-dung/vietword/technical-design.md).
- Số liệu mới, **cần PO và Tech Lead chốt ở Cổng 1**: trộn 200 bản ghi ≤ 60 giây (lấy từ US-WRD-08); danh sách 7 mẫu tối thiểu của WRD-F9.3.

## Capabilities

### New Capabilities

Không có.

### Modified Capabilities

- `vietword`: thêm 4 requirement; sửa "Trường đọc số thành chữ trong trộn thư (WRD-F8.2)".

## Impact

| Mục | Ảnh hưởng |
|---|---|
| Mã | Trộn thư, định dạng khác và PDF/A chủ yếu nối hoặc kiểm thử phần upstream có sẵn (`engine/src/cmd/mailings/`, crate `formats`, `craft-pdf` có `PdfA2b`). Mã mới: cột dẫn xuất đọc số, cảnh báo nội dung sẽ mất, thư viện mẫu, đăng ký loại tệp trong bộ cài |
| Nội dung | 7 mẫu tối thiểu do BA soạn, có người dùng thật (sinh viên, nhân viên văn phòng) góp ý |
| Upstream | Nối PDF/A vào `wordcraft-pdf` đề xuất làm PR upstream (T-WRD-23). Chặn tự kết nối nguồn trộn thư gửi PR nếu upstream đang tự kết nối (T-WRD-24) |
| Bộ cài | Bộ cài Windows và gói macOS khai báo loại tệp (.docx, .doc, .odt, .rtf, .md, .txt) |
| CI | Thêm bước kiểm định PDF/A bằng veraPDF, chạy như công cụ ngoài |
| Tài liệu người dùng | Hướng dẫn trộn thư có số tiền bằng chữ, xuất PDF/A, tạo và lưu mẫu |

## Ngoài phạm vi

- Nguồn dữ liệu trộn thư từ VietCell trên cloud (WRD-F8.3, GA), trộn thư gửi email.
- Nguồn CSV dùng bảng mã TCVN3 hoặc VNI: dùng chức năng chuyển mã của VietCell trước; xem lại nếu khảo sát pilot cho thấy cần.
- Ghi tệp .doc (định dạng nhị phân cũ): chỉ đọc.
- Thư viện mẫu tải từ máy chủ hoặc mẫu do trường phát hành qua mạng: change sau, khi có S3.

## Rủi ro

| Rủi ro | Giảm thiểu |
|---|---|
| Upstream chưa tự nhận diện Windows-1258 cho CSV | Kiểm tra ở task 1.1; nếu thiếu, cho người dùng chọn bảng mã và thêm nhận diện theo thống kê ký tự |
| Mẫu đơn, CV bị coi là "kém chuyên nghiệp" nếu soạn vội | Mỗi mẫu có ít nhất 2 người dùng thật góp ý; PO duyệt danh sách trước khi soạn |
| Định dạng số trong trường trộn phụ thuộc vùng của máy (SPK-WRD-06) | Cột dẫn xuất tính sẵn chuỗi kết quả trong VietWord, không dựa vào switch định dạng của Word |
| PDF/A-2b chưa đủ cho một số quy định lưu trữ | Câu hỏi FT-Q4 trong design; mức PDF/A là tham số, đổi được mà không sửa kiến trúc |
