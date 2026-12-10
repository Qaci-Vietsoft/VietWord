# Design: vietword-add-collab-versioning

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA, dựa trên [ghi chép tham khảo WordCraft §4.6](../../../docs/vietsoft/03-ung-dung/vietword/tham-khao-wordcraft.md) và [Desktop-first và chia sẻ](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md). **LamTHH hoàn thiện** các mục [PIC]; người làm backend hoàn thiện các mục [Backend]. Tech Lead duyệt trước Cổng 2.

## Context

- **Upstream đã có** [Đã kiểm]:
  - Theo dõi thay đổi (`engine/src/cmd/review/changes.rs`): chèn, xóa, đổi định dạng, di chuyển, chấp nhận/từ chối.
  - So sánh và Kết hợp (Compare & Combine) ở mức từ hoặc ký tự.
  - Mô hình bình luận (`crates/doc/src/review.rs`): `author`, `parent`, `resolved`, `durable_id`, `date_utc`.
  - Upstream tự chấm nhóm này 72%.
- **Chưa có:** đọc/ghi `people.xml` (T-WRD-17); cách lưu @nhắc tên chưa kiểm chứng (SPK-WRD-03); toàn bộ phần cloud.
- **Năm bậc chia sẻ** ([VS-ARC-04 §3](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md)):
  - S0 gửi file, S1 góp ý trong file: không cần máy chủ.
  - S3 link VietSoft, S4 cùng có mặt/cùng sửa: cần máy chủ.
- **Thang cộng tác** ([ADR-0004](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0004-crdt-loro-cho-cong-tac.md)): Word dùng L0–L1 ở MVP, L2 ở Beta, L3 ở GA.
- **Định danh:** tài khoản VietSoft qua OIDC ([ADR-0006](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0006-dinh-danh-f-eco-oidc.md), `platform-identity`).

## Goals / Non-Goals

**Goals**

- Khứ hồi với Word không mất bình luận, trả lời, trạng thái hay tác giả.
- Gộp bài nhóm không mất bản sửa nào, kể cả khi hai người sửa cùng câu.
- Link chia sẻ chạy được khi chỉ có app desktop.
- L2 cho nhóm 5 người sửa các đoạn khác nhau cùng lúc mà không mất dữ liệu.

**Non-Goals**

- L3 (gộp tự động khi nhiều người sửa cùng một đoạn).
- Bản web sửa được.
- Thư mục đồng bộ (S2).

## Decisions

### D1. Tách capability `vietword-collaboration`

Chuyển F6.1, F6.2, F11.1/F11.2 sang capability mới bằng cặp REMOVED (trong `vietword`) và ADDED (trong `vietword-collaboration`) của cùng một change. Tên requirement giữ nguyên để truy vết.

### D2. Theo dõi thay đổi khi gõ Unikey (ca C15, SPK-WRD-05)

- Unikey gửi phím xóa lùi rồi gửi chữ có dấu. Nếu xóa lùi trên chữ người dùng vừa chèn trong lúc theo dõi mà tạo dấu xóa, tài liệu sẽ đầy dấu xóa thừa.
- Quy tắc theo Word: xóa chữ nằm trong một thay đổi chèn **của cùng tác giả** thì xóa hẳn chữ khỏi thay đổi chèn đó, không tạo `w:del`.
- [PIC] Chạy SPK-WRD-05, ghi hành vi upstream; nếu khác Word, sửa trong `review/changes.rs` và gửi PR upstream.

### D3. Bình luận khứ hồi và danh tính tác giả

- `author` lấy tên hiển thị từ tài khoản VietSoft.
- Ghi `w15:person` trong `people.xml`:
  - `providerId` là định danh của VietSoft;
  - `userId` là định danh ổn định, **không chứa email**.
- Giữ `durable_id` (`w16cid:durableId`) qua các lần lưu để Word nhận ra cùng bình luận.
- [PIC] Kiểm tra `people.xml` hiện đang được chép nguyên nhờ cơ chế giữ phần không hiểu hay bị mất (T-WRD-17).

### D4. So sánh và gộp

- Dùng So sánh và Kết hợp của upstream.
- Trước khi so, chuẩn hóa NFC trên bản gấp (ghi chép tham khảo WordCraft §3.1), để chữ NFD và NFC trông giống nhau không bị báo khác.
- Tác giả của các thay đổi trong kết quả so sánh: mặc định là tác giả cuối của bản sau (đọc từ thuộc tính tài liệu), người dùng sửa được trước khi so. Khi gộp, giữ tác giả của từng bản.
- Hai bản sửa chạm cùng một chỗ: giữ cả hai thay đổi được theo dõi, mỗi thay đổi mang tên người sửa.
- [PIC] Đo thời gian so sánh 80 trang trên máy chuẩn; nếu > 10 giây, xem lại thuật toán so khớp.

### D5. Link VietSoft (S3) và giao thức `vietsoft://`

- Link dạng `https://<máy chủ VietSoft>/d/<id>`, trong đó `id` ngẫu nhiên ≥ 128 bit, không đoán được.
- Trang link kiểm tra đăng nhập và quyền, rồi:
  - máy đã cài app: mở `vietsoft://open?doc=<id>`;
  - máy chưa cài: hiện trang xem trước.
- Bản xem trước là ảnh từng trang, máy chủ dựng bằng chế độ không cửa sổ của WordCraft (`wordcraft-cli`) ([VS-ARC-04 §3](../../../docs/vietsoft/02-nen-tang-chung/04-desktop-first-va-chia-se.md)). Bình luận hiện ở chế độ chỉ đọc.
- Bộ xử lý giao thức trong app:
  - chỉ nhận tham số `doc` đúng định dạng ID;
  - chỉ kết nối tới máy chủ VietSoft đã cấu hình;
  - bỏ qua mọi tham số khác (COL-T3 trong threat model).
- Thu hồi link: máy chủ kiểm tra trạng thái link ở mỗi lần mở và mỗi lần app làm mới quyền. Cache quyền phía app tối đa 60 giây.

### D6. Lịch sử phiên bản [Backend]

- Mỗi phiên bản lưu một tệp .docx đầy đủ, nén. Đơn giản và chắc chắn khôi phục được đúng như cũ.
- Tạo phiên bản tự động tối đa một lần mỗi 10 phút đang sửa và khi đóng tài liệu.
- Phiên bản tự động giữ 30 ngày; phiên bản đặt tên giữ tới khi người dùng xóa. Hạn mức dung lượng theo tài khoản.
- Khôi phục: tạo phiên bản mới từ nội dung cũ, không xóa phiên bản nào.
- So sánh với bản hiện tại dùng D4.
- Chỉ người có quyền Sửa thấy lịch sử, vì phiên bản cũ có thể chứa nội dung đã xóa (WRD-SEC-06).

### D7. L2: cùng có mặt và khóa theo đoạn [PIC + Backend]

- Kênh WebSocket qua máy chủ chuyển tiếp. Máy chủ là nơi duy nhất quyết định ai giữ khóa.
- Khóa gắn với **ID đoạn ổn định** (nguyên tắc AR-02). [PIC] Kiểm tra `Paragraph` có ID ổn định qua chỉnh sửa không; nếu không, dùng `w14:paraId` hoặc thêm ID trong lớp VietSoft.
- Mỗi người giữ tối đa một khóa (đoạn có con trỏ). Nhả khóa khi rời đoạn, đóng tài liệu hoặc mất heartbeat quá 60 giây.
- Truyền nội dung: người giữ khóa gửi nội dung đã sửa của đoạn sau 500 ms ngừng gõ hoặc khi rời đoạn. Người nhận áp dụng như một lệnh "thay đoạn từ xa". Lệnh này không vào ngăn hoàn tác của người nhận.
- Đoạn mới chèn (Enter) thuộc khóa của người chèn cho tới khi người đó rời vùng.
- Thao tác toàn tài liệu (sửa kiểu, đổi phần, cập nhật mục lục) cần khóa tài liệu ngắn hạn.
- [PIC + Tech Lead] Spike SPK-WRD-08: 5 người cùng sửa 5 đoạn và cùng chèn đoạn mới, không mất dữ liệu; đo độ trễ p95.

### D8. Xung đột khi offline

Không bao giờ ghi đè âm thầm. Giữ cả hai bản và mở kết quả so sánh (D4) để người dùng chọn hoặc gộp. Áp dụng cho cả lưu cloud (F11.1) và khóa đoạn hết hạn (F11.4).

### D9. Vị trí mã

| Phần | Nơi đặt | Upstream |
|---|---|---|
| Xóa chữ trong thay đổi chèn của cùng tác giả | `engine/src/cmd/review/changes.rs` | Có, nếu khác Word |
| `people.xml`, danh tính tác giả | `craft-docx`, `engine` | Có (phần đọc/ghi) |
| Chuẩn hóa trước khi so sánh | `vs-text-vi`, điểm nối trong lệnh so sánh | Có thể |
| Client cloud, link, phiên bản, presence | `vs-cloud` (tầng L5) | Không |
| Bộ xử lý `vietsoft://` | Bộ cài và `vs-cloud` | Không |
| Máy chủ: lưu trữ, quyền, phiên bản, xem trước, chuyển tiếp | Repo backend VietSoft | Không |

## License của phụ thuộc mới

| Phụ thuộc | License | Ghi chú |
|---|---|---|
| Thư viện WebSocket phía client (ví dụ `tungstenite`) | MIT hoặc Apache-2.0 [Cần kiểm chứng] | [PIC] chọn và kiểm tra với `standards/licences.md` |
| Phần mềm phía máy chủ | [Backend] | Ghi đủ license trước Cổng 2; ưu tiên license cho phép (MIT, Apache-2.0, BSD) |

## Hiệu năng trên máy chuẩn

| Chỉ tiêu | Mục tiêu | Cách đo |
|---|---|---|
| So sánh hai bản 80 trang | ≤ 10 giây (spec) | Benchmark corpus |
| Chữ người khác gõ hiện trên máy mình (L2) | ≤ 2 giây p95 (spec) | Đo trong LAN và qua Internet 20 Mbps |
| Gõ khi đang nhận cập nhật từ người khác | p95 ≤ 16 ms (PLT-NFR-02) | Công cụ đo độ trễ gõ |
| Bấm link đến khi tài liệu 50 trang mở xong trong app | ≤ 5 giây trên mạng 20 Mbps (đề xuất) | Đo thủ công và tự động |
| RAM thêm khi kết nối presence | ≤ 30 MB (đề xuất) | Đo khi mở tài liệu 100 trang, 5 người |

## Risks / Trade-offs

- Lưu .docx đầy đủ cho mỗi phiên bản tốn dung lượng hơn lưu phần khác biệt. Chấp nhận ở bản đầu vì đơn giản; đổi sang lưu phần khác biệt nếu dung lượng vượt hạn mức.
- L2 không cho hai người sửa cùng một đoạn. Đây là giới hạn chủ ý để tránh bài toán CRDT trên OOXML trước khi có ADR L3.
- Bản xem trước dạng ảnh không tìm và chọn chữ được. Chấp nhận, vì mục đích chỉ là xem nhanh trước khi cài app.

## Migration Plan

- Tài liệu trên máy không bị ảnh hưởng. Lưu lên cloud là thao tác người dùng chủ động.
- Spec: sau khi archive, liên kết tới "Theo dõi thay đổi", "Bình luận", "Lưu đám mây và chia sẻ link" trong PRD và technical-design đổi sang `openspec/specs/vietword-collaboration/spec.md`.

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| COL-Q1 | MVP có người làm backend không (DQ5)? Nếu không, F11.x dời sang Beta | PO, mentor | Cổng 1 |
| COL-Q2 | Word lưu @nhắc tên trong .docx thế nào (SPK-WRD-03)? | QA + LamTHH | S2 |
| COL-Q3 | `Paragraph` của WordCraft có ID ổn định qua chỉnh sửa không? | LamTHH | S1 |
| COL-Q4 | Quy tắc khóa cho thao tác cấu trúc trong L2 (SPK-WRD-08) | LamTHH + Tech Lead | Trước Beta |
| COL-Q5 | Các con số 60 giây, 10 phút, 30 ngày có phù hợp không? | PO | Cổng 1 |
