# Thiết kế kỹ thuật: VietWord

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | WRD-TDD |
| Phiên bản | 0.5 |
| Ngày | 14/12/2026 |
| PIC | LamTHH |
| Người duyệt | Tech Lead |
| Trạng thái | Đang làm; mô tả đúng mã trên nhánh `main` của repo VietWord |
| Liên quan | [PRD](PRD.md), [ADR-0013](../../02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md), [change agent-ready](../../../../openspec/changes/vietword-add-agent-ready-core/design.md), [ghi chép đọc bản tham khảo WordCraft](tham-khao-wordcraft.md) |

VietWord tự viết toàn bộ bằng Rust, theo cách test trước (ADR-0013). Đội được đọc mã nguồn mở license MIT/Apache của WordCraft để học cách làm, nhưng không fork, không chép mã, không dùng tên của họ. Điều học được ghi ở [tham-khao-wordcraft.md](tham-khao-wordcraft.md). Tài liệu này mô tả kiến trúc VietWord như mã đang có, và thứ tự làm tiếp.

## 1. Nguyên tắc

1. **Test trước.** Mỗi scenario GIVEN/WHEN/THEN trong spec thành một test. Commit test đỏ trước, rồi commit mã làm test xanh.
2. **Một cửa cho mọi thay đổi.** Giao diện, phím tắt, CLI và MCP đều gọi `Session::run` hoặc `Session::run_batch` của `vw-engine`. Agent làm được mọi việc người làm được (AR-01).
3. **ID ổn định.** Mỗi khối có ID không đổi khi sửa chỗ khác, khớp `w14:paraId` của Word (AR-02, WRD-F14.1).
4. **Thay đổi của agent là đề xuất.** Luôn ghi thành thay đổi được theo dõi với tác giả "AI (<tên agent>)"; chỉ người dùng chấp nhận hoặc từ chối (AR-05).
5. **Nội dung tài liệu là dữ liệu.** Kết quả đọc gắn nhãn `untrusted_document_content`; chữ ẩn không được trả cho agent (AR-07).
6. **Không `unsafe`, không panic ngoài test.** Lỗi trả về có mã ổn định (`stale_id`, `invalid_params`…) và thông điệp tiếng Việt.

## 2. Các tầng

Tầng dưới không phụ thuộc tầng trên. Crate `vw-*` là của VietWord, `vs-*` dùng chung các app VietSoft.

| Tầng | Crate | Việc | Trạng thái |
|---|---|---|---|
| L0 | `vs-text-vi` | Gấp dấu để tìm (`fold`, `find`), thứ tự chữ cái tiếng Việt (`collate`), 134 chữ cái có dấu | Có |
| L1 | `vw-doc` | Mô hình tài liệu: đoạn, bảng, ảnh, ID khối, kiểu đoạn, run định dạng chữ, liên kết, thuộc tính đoạn, thiết lập trang, đầu/chân trang, bình luận, chú thích cuối trang, thay đổi được theo dõi, nhãn chữ do AI tạo | Có; chưa có ô gộp, bảng lồng, phần (section) |
| L2 | `vw-docx` | Đọc/ghi .docx, giữ `w14:paraId`, giữ nguyên phần chưa hiểu | Có một phần: đoạn, kiểu, ID, định dạng chữ, thuộc tính đoạn, danh sách, bảng, ảnh inline PNG/JPEG, khổ giấy và lề, đầu/chân trang và số trang, liên kết, `w:ins`/`w:del`, bình luận, chú thích cuối trang, mục lục (`TOC`/`PAGEREF`), chú thích hình (`SEQ`), thay đổi định dạng và thuộc tính đoạn, nhãn AI; chưa giữ nguyên phần chưa hiểu |
| L2 | `vw-mailmerge` | Trộn thư: đọc danh sách .xlsx và CSV (UTF-8, UTF-16, Windows-1258), khớp trường với cột, trộn ra tài liệu mới mỗi bản một trang, cột `<cột>_BangChu` đọc số tiền thành chữ | Có; chưa đọc .xls, .ods; chưa phong bì, nhãn |
| L2 | `vw-import` | Đọc .doc (1997 đến 2003) và PDF có chữ thành tài liệu; chỉ đọc, không ghi lại tệp gốc | Có; PDF chỉ lấy chữ, chưa lấy ảnh và bảng; chưa có .odt, .rtf, .html, .md, .txt |
| L2 | `vw-pdf` | Ghi các trang mà `vw-layout` đã dàn thành PDF; PDF cho máy in và ảnh xem trước | Có; chưa có PDF/A |
| L2 | `vw-layout` | Ngắt dòng, ngắt trang, số trang, vị trí từng dòng chữ; phông của trang; định dạng hiệu lực theo kiểu | Có: cửa sổ vẽ theo nó, agent không mở cửa sổ vẫn có số trang; số trang có thể lệch so với Word |
| L3 | `vw-engine` | `Session`, lệnh có schema tham số, lô nguyên tử, chạy thử, hoàn tác, nhật ký agent | Có |
| L4 | `vw-agent` | Dàn ý, đọc có giới hạn và con trỏ, tìm, lọc chữ ẩn, kiểm tra tài liệu, hướng dẫn cho agent, câu lệnh của trợ lý (viết lại, tóm tắt, dàn ý) | Có |
| L5 | `vw-mcp`, `vw-cli` | Cổng MCP cho agent bên ngoài, tệp chạy `vietsoft-mcp`; dòng lệnh `vietword-cli` (`commands`, `outline`, `check`, `apply` một lô JSON lên .docx, không ghi đè tệp gốc) | Có |
| L6 | `vw-app` | Cửa sổ eframe/egui theo design system VietSoft: 8 thẻ ribbon, trang theo khổ giấy, tìm/thay, ngăn điều hướng và bình luận, bảng trợ lý AI, bảng hoạt động của agent | Có: Tệp, Trang chủ, Chèn, Bố cục, Tham chiếu, Xem lại, Xem, AI; chưa in, xuất PDF |
| Chung | `vs-ai-client` | Một cửa tới mô hình AI: nhà cung cấp, kho khóa, chính sách tổ chức, đồng ý, che dữ liệu cá nhân, trần chi phí, nhật ký | Có |
| Chung | `vs-task-pack` | Đọc, kiểm tra và cài gói tác vụ mẫu | Có |

## 3. Mô hình tài liệu (`vw-doc`)

- **ID khối:** `u32` trong khoảng 1…0x7FFFFFFF như `w14:paraId`. Agent thấy dạng `p:3F2A10B7` (đoạn) hoặc `t:…` (bảng). ID mới sinh ngẫu nhiên và không trùng, để hai bản sao của cùng tài liệu ít đụng ID khi gộp. ID đọc từ tệp được giữ; trùng hoặc ngoài khoảng thì cấp ID mới và báo `remapped`.
- **Tách và gộp đoạn:** nửa đầu giữ ID cũ, nửa sau nhận ID mới cùng kiểu và định dạng. Gộp thì đoạn sau mất ID.
- **Chữ:** mỗi đoạn là một `String` UTF-8. Vị trí trong mô hình tính bằng byte; API cho agent tính bằng ký tự.
- **Thay đổi được theo dõi:** `Revision { kind, author, agent_session }`, có đổi kiểu đoạn, chèn chữ và xóa chữ (chữ xóa còn trong đoạn tới khi chấp nhận). Chữ chèn sát chữ chèn của cùng người, cùng phiên thì gộp vào một thay đổi, nên gõ từng phím vẫn là một thay đổi. Khi có chữ chèn vào, vùng của các thay đổi dịch theo. Gõ vào giữa vùng agent chèn thì vùng đó tách đôi, nên từ chối cả phiên agent không xóa chữ người dùng.

## 4. Lệnh và phiên (`vw-engine`)

- **Lệnh** khai báo id, mô tả tiếng Việt và tiếng Anh, schema tham số, `batchable`. Tham số sai tên được gợi ý ("Có phải 'style'?"). Lệnh hiện có: `para.set_style`, `text.insert` (kèm `format`), `text.delete`, `text.format` (kèm `link`), `para.split`, `para.merge_next`, `para.set_props` (kèm ngắt trang, giãn đoạn), `para.delete`, `page.setup`, `page.header_footer`, `table.*`, `image.insert`, `image.resize`, `toc.insert`, `toc.update`, `caption.insert`, `note.*`, `comment.add`, `comment.delete`, `review.accept`, `review.reject`, `agent.session.reject`, `agent.session.accept`. Lệnh chưa ghi được thành thay đổi được theo dõi (cấu trúc bảng, ảnh, trang) thì từ chối agent; người dùng vẫn chạy được, không theo dõi.
- **Nguồn gốc:** `Origin::User` hoặc `Origin::Agent { name, session }`. Thay đổi của agent luôn được theo dõi; của người dùng chỉ khi họ bật theo dõi.
- **Lô lệnh:** chạy trên bản sao; lỗi ở lệnh nào thì không áp dụng gì và báo chỉ số lệnh; thành công thì là một bước hoàn tác. `dry_run` trả danh sách thay đổi mà tài liệu không đổi.
- **Số phiên bản:** `Session::version()` đổi sau mỗi thay đổi, kể cả hoàn tác, để giao diện biết kết quả dàn trang còn khớp với tài liệu không.
- **Hoàn tác, làm lại:** chụp cả tài liệu trước mỗi bước; `run_grouped` gộp các phím gõ liền nhau thành một bước. Đơn giản và đúng; chi phí với tài liệu 300 trang đo ở task 6.3 của change agent-ready.
- **Nhật ký agent:** nằm trong `Session` (đóng tài liệu là mất), tối đa 1.000 mục, chỉ có thời gian, tên agent, phiên, công cụ, lệnh, ID đối tượng, kết quả; không có chữ của tài liệu.

## 4a. Giao diện (`vw-app`)

- **Logic tách khỏi giao diện:** `editor.rs` giữ con trỏ, vùng chọn và biến mỗi phím, nút thành lệnh `vw-engine`; có test riêng (`tests/it`). `page.rs` vẽ trang mà `vw-layout` đã dàn, và đổi phím, chuột thành lệnh; không sửa tài liệu trực tiếp.

## 4b. Dàn trang (`vw-layout`)

- Khổ giấy và lề theo tài liệu (mặc định A4, lề NĐ 30), ngắt trang theo dòng, hàng bảng không tách trang, chú thích cuối trang dành chỗ ở chân trang. Số trang của mục lục lấy từ dàn trang này và ghi vào `PAGEREF` khi lưu.
- `Layout::build` nhận một hàm dựng dòng chữ: cửa sổ đưa hàm của `egui`, còn chế độ không cửa sổ (`Paginator`, dùng trong `vw-mcp`) đưa `epaint::Fonts` với cùng bộ phông. Nhờ vậy số trang agent thấy khớp số trang trên màn hình.
- Chưa khớp Word từng dòng: số trang có thể lệch khi phông thay thế khác độ rộng (SPK-WRD-04).
- **Phông:** Be Vietnam Pro đóng gói (OFL); Times New Roman, Arial, Calibri, Cambria, Tahoma, Verdana, Segoe UI lấy từ máy nếu có. Phông tài liệu không có trên máy thì hiện bằng Times New Roman hoặc Be Vietnam Pro.
- **Gõ tiếng Việt:** nhận chữ từ bàn phím và từ bộ gõ (IME: chữ đang soạn và chữ chốt). Đã thử gõ có dấu qua SendKeys của Windows; ma trận Unikey/EVKey chưa chạy.
- **Lệch so với mockup:** dùng thanh tiêu đề của hệ điều hành (chưa làm thanh tiêu đề 40px riêng); ribbon hai hàng thay cho thanh công cụ một hàng để đủ chỗ các nút cơ bản (câu hỏi Q4, Q6 gửi viện).

## 4b. AI

Hai đường vào, cùng đi qua lệnh của `vw-engine`:

```mermaid
flowchart LR
    N[Người dùng] --> TL[Bảng trợ lý<br/>vw-app] --> AG[Câu lệnh, lọc chữ ẩn<br/>vw-agent] --> AC[vs-ai-client<br/>chính sách, đồng ý, che dữ liệu] --> MH[Mô hình trên máy<br/>hoặc nhà cung cấp]
    UD[Ứng dụng AI bên ngoài] --> CN[vietsoft-mcp<br/>cầu nối stdio] --> CG[Cổng<br/>vw-mcp] --> EN[vw-engine]
    TL -- khi người dùng chấp nhận --> EN
    CG -- tệp ngoài thư mục --> N
```

- **Trợ lý trong app:** câu trả lời chờ trong bảng, tài liệu chỉ đổi khi người dùng bấm chấp nhận. Chữ đưa vào mang nhãn AI và tên mô hình, nhãn được ghi vào .docx. Tài liệu đổi trong lúc chờ thì đề xuất cũ bị từ chối, không ghi đè.
- **Agent bên ngoài:** chỉ tạo được thay đổi chờ duyệt. Duyệt, từ chối và chia sẻ không nằm trong danh sách công cụ.
- **Cổng:** tắt sẵn, chỉ gắn vào địa chỉ của máy này, cần mã truy cập nằm trong kho khóa của hệ điều hành, từ chối yêu cầu có `Origin`. Tối đa 100 lệnh một lô, 30 lô một phút.
- **Luồng chạy:** gọi mô hình ở luồng riêng. Lời gọi của agent đến từ luồng của cổng và được làm trong khung hình kế tiếp của cửa sổ, nên không có hai nơi cùng sửa tài liệu.

Chi tiết và lý do: [design của change AI](../../../../openspec/changes/vietword-add-ai-plugin/design.md). Cách dùng: [huong-dan-ai.md](huong-dan-ai.md).

## 5. Tiếng Việt

- **Không chuẩn hóa khi mở tệp.** Chữ giữ đúng như trong tài liệu, kể cả dạng tổ hợp (NFD), để tệp lưu lại không đổi khi người dùng chưa sửa.
- **So sánh trên bản gấp.** Tìm, sắp xếp, chính tả làm trên bản gấp của `vs-text-vi`, rồi ánh xạ vị trí về chữ gốc.
- **Thứ tự chữ cái:** a < ă < â, d < đ, e < ê, o < ô < ơ, u < ư; thanh điệu xét sau chữ cái.
- Gõ bằng bộ gõ (Unikey, EVKey, IBus, macOS) kiểm theo ma trận I1–I12 × C1–C17 của yêu cầu chung; `vw-app` đã có, ma trận chưa chạy.

## 6. Kiểm thử

- Test tích hợp của mỗi crate trong một binary `tests/it/main.rs`; comment trên test ghi mã requirement và tên scenario.
- Test so sánh quan hệ ("không đổi", "nằm trong") thay vì số tự chọn; dữ liệu tiếng Việt có dấu, cả NFD; `proptest` cho các bất biến của `vs-text-vi`.
- Trước khi commit: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. CI chưa có.

## 7. Làm tiếp, theo thứ tự

1. `vw-docx`: đã đọc/ghi được đoạn văn, kiểu, `w14:paraId`; còn giữ nguyên XML chưa hiểu, định dạng chữ, bảng; corpus tệp thật (task 1.3, 2.1 change agent-ready).
2. AI: thử với ứng dụng AI thật và nhà cung cấp trả tiền, đo trên máy chuẩn, đo báo nhầm chữ ẩn trên corpus; bộ tác vụ agent (WRD-NFR-08).
3. `vw-layout`: số trang và tràn lề khớp với Word hơn; tràn lề (`overflow`) tính từ hộp bao của dàn trang thay vì so độ rộng khai báo (WRD-F14.5).
4. `vw-app`: ô gộp, chữ bao quanh ảnh, kéo đổi cỡ ảnh, phần (section) với hướng trang và đầu trang riêng; tham chiếu chéo; xuất PDF, in.
5. Các change soạn thảo (`vietword-add-core-authoring`…) theo thứ tự PO chốt sau khi ước lượng lại.

## 8. Rủi ro còn mở

| Mã | Rủi ro | Cách xử lý |
|---|---|---|
| R-01 | Tự viết nên ước lượng effort cũ (tính theo "có sẵn upstream") không còn đúng | PIC ước lượng lại theo task, PO chốt lại phạm vi MVP |
| SPK-WRD-04 | Font thay thế thiếu chữ có dấu; tài liệu dùng Aptos lệch trang | Spike trước khi làm `vw-layout` |
| SPK-WRD-05 | Unikey gửi Backspace khi đang bật theo dõi thay đổi | QA kiểm trên `vw-app`; xóa chữ khi bật theo dõi nay đánh dấu xóa, xóa chữ mình vừa chèn thì xóa hẳn |
| SPK-WRD-03 | @mention trong bình luận | QA ghi đặc tả từ Word |
| WRD-NFR-06 | Lệch số trang so với Word | Corpus + bản tham chiếu do người vận hành Word ghi |

## Lịch sử thay đổi

| Ngày | Phiên bản | Thay đổi |
|---|---|---|
| 07/12/2026 | 0.1 | Phân tích mã WordCraft cho hướng fork; nay là [tham-khao-wordcraft.md](tham-khao-wordcraft.md) |
| 10/12/2026 | 0.2 | Viết lại theo ADR-0013: kiến trúc tự phát triển, các tầng `vs-*`/`vw-*`, trạng thái mã |
| 10/12/2026 | 0.3 | Định dạng chữ và đoạn trong `vw-doc`/`vw-docx`, lệnh sửa mới, làm lại; mục 4a giao diện `vw-app` |
| 11/12/2026 | 0.4 | Bảng, ảnh, trang, đầu/chân trang, liên kết, bình luận, chú thích, mục lục, xóa có theo dõi; thẻ Chèn, Bố cục, Tham chiếu, Xem lại |
| 14/12/2026 | 0.5 | AI: `vs-ai-client`, `vs-task-pack`, `vw-mcp`, thẻ AI, nhãn AI; mục 4b |
