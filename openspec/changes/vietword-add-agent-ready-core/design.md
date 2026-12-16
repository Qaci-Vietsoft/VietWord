# Design: vietword-add-agent-ready-core

> Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md), VietWord tự phát triển. Máy chủ MCP của WordCraft (`crates/mcp`, `docs/mcp.md`, commit `6bacb8e`, 09/12/2026) chỉ là **bản tham khảo**: đội học cách họ làm, không chép mã. **LamTHH hoàn thiện** các mục có nhãn [PIC]; KhoaHLD duyệt phần quy ước chung với `platform-mcp`. Tech Lead duyệt trước Cổng 2.

## Context

Học từ bản tham khảo (đã đọc mã và tài liệu):

- Mọi hành động là một lệnh có id, chạy qua một cửa duy nhất của phiên. Giao diện, phím tắt, dòng lệnh và MCP gọi cùng cửa đó, nên agent làm được mọi việc mà người làm được.
- Hoàn tác bằng ảnh chụp tài liệu rẻ nhờ khối dùng chung (`Arc`).
- MCP qua stdio; gốc đọc và gốc ghi tách riêng; cửa sổ chỉ nhận agent khi người dùng bật; tác giả của thay đổi được theo dõi đặt được theo agent.
- Tham số sai kiểu trả lỗi trong kết quả công cụ, không làm hỏng phiên.

Những điểm bản tham khảo **chưa làm**, VietWord làm từ đầu:

- ID ổn định. Bản tham khảo trả khối theo thứ tự, vị trí bằng byte UTF-8.
- Đọc theo khoảng có giới hạn. Bản tham khảo trả cả tài liệu.
- Kiểm tra dạng dữ liệu.
- Theo dõi thay đổi bắt buộc cho agent, lô nguyên tử, chạy thử.
- Đánh dấu nội dung không tin cậy, chữ ẩn.

Ràng buộc:

- Mọi thay đổi đi qua lớp lệnh của `vw-engine`. Agent không ghi thẳng vào mô hình tài liệu (VS-DIR-05 §8).
- Tầng dưới không phụ thuộc tầng trên; không crate nào dưới `vw-app` phụ thuộc egui (ADR-0013 §4).
- `#![forbid(unsafe_code)]` cho mọi crate.
- Test-driven: test cho mỗi scenario được viết trước mã.

ADR liên quan: [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md), [ADR-0003](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0003-dinh-dang-file-ooxml-native.md), [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md).

## Goals / Non-Goals

**Goals**

- Agent làm được tác vụ "định dạng báo cáo theo mẫu FPT" trên tài liệu 80 trang mà không cần ảnh chụp trang và không đọc cả tài liệu.
- ID ổn định và cờ nguồn gốc (người hay agent) nằm trong lõi (`vw-doc`, `vw-engine`) ngay từ commit đầu, không thêm vào sau.
- Cùng các hàm của `vw-agent` phục vụ cả agent bên ngoài (MCP) và trợ lý AI trong app (`vietword-add-ai-plugin`).

**Non-Goals**

- Giao diện hoàn chỉnh. Pane "Hoạt động của agent" làm tạm bằng egui, chờ design system của viện.
- Tương thích tên công cụ với WordCraft.

## Decisions

### D1. ID ổn định nằm trong mô hình tài liệu

- `vw-doc` cấp ID cho mỗi khối khi tạo khối, không phải khi agent hỏi. ID là `u32` ngẫu nhiên nhỏ hơn `0x80000000` (khoảng Word cho phép với `w14:paraId`), duy nhất trong tài liệu.
- Tách đoạn: nửa đầu giữ ID, nửa sau nhận ID mới. Gộp đoạn: giữ ID của đoạn đầu. Sao chép khối: bản sao nhận ID mới.
- Dạng hiển thị cho agent:

| Đối tượng | Dạng ID | Nguồn trong .docx |
|---|---|---|
| Đoạn | `p:<8 hex>` | `w14:paraId` của `w:p` |
| Bảng | `t:<8 hex>` | `w14:paraId` của hàng đầu (`w:tr`) |
| Ô | `c:<ID hàng>:<chỉ số cột>` | `w14:paraId` của `w:tr` |
| Hình, shape | `img:<số>` | `wp:docPr/@id` |
| Chú thích cuối trang | `fn:<số>` | `w:footnote/@w:id` |
| Bình luận | `cm:<số>` | `w:comment/@w:id` |

- `vw-docx` đọc ID có sẵn; ID trùng thì khối sau nhận ID mới và tài liệu ghi lại cảnh báo `id_remapped`.
- [Cần kiểm chứng] Word giữ `w14:paraId` khi sửa đoạn khác, chỉ sinh lại khi trùng. QA kiểm bằng scenario khứ hồi.

### D2. Lớp lệnh có nguồn gốc, lô nguyên tử, chạy thử

- `vw-engine::Session::run(cmd, origin)`, với `origin` là `User` hoặc `Agent { name, session }`.
- Lệnh có `origin = Agent` luôn ghi thay đổi được theo dõi với tác giả "AI (<name>)" và mã phiên agent, bất kể trạng thái theo dõi của tài liệu. Lệnh do người dùng gõ theo trạng thái theo dõi của tài liệu như bình thường.
- `Session::run_batch(cmds, origin, dry_run)`:
  - chụp ảnh tài liệu, chạy lần lượt;
  - lệnh nào lỗi thì trả lại ảnh chụp, không thêm bước hoàn tác, báo chỉ số lệnh lỗi;
  - thành công thì gộp thành một bước hoàn tác;
  - `dry_run` chạy trên bản sao, so khối theo ID, trả danh sách thay đổi; tài liệu và cờ "đã sửa" không đổi.
- Mỗi lệnh khai báo schema tham số. Lệnh không chạy được trong lô (mở hộp thoại) khai báo `batchable = false` và bị từ chối với `not_batchable`.

### D3. Tên công cụ MCP

Theo `platform-mcp`: `<app>.<đối tượng>.<hành động>`.

| Công cụ | Requirement |
|---|---|
| `word.document.outline` | WRD-F14.2 |
| `word.blocks.read` (`ids` hoặc `from`/`to`, `max_chars`, `cursor`) | WRD-F14.2 |
| `word.document.search` (`query`, `match_diacritics`, `limit`, `cursor`) | WRD-F14.3 |
| `word.document.check` (`kinds`) | WRD-F14.5 |
| `word.batch.apply` (`commands`, `dry_run`) | WRD-F14.6 |
| `word.agent.log` | WRD-F14.8 |
| `word.commands.list`, `word.command.run` | WRD-F14.4 |

### D4. Định dạng đọc gọn

```text
[p:0000A001] # Chương 2. Cơ sở lý thuyết
[p:0000A002] Đoạn văn thân bài, giữ nguyên dấu…
[t:0000A010] | Năm | Số sinh viên |
             | 2025 | 1.200 |
[img:7] (hình 12,0 × 8,0 cm; chú thích: "Hình 2.1 Kiến trúc hệ thống")
```

- Chữ trả nguyên dạng như trong tài liệu, không chuẩn hóa NFC.
- Ngân sách tính bằng ký tự Unicode, không phải byte hay token, vì mỗi mô hình tách token khác nhau. Cắt ở ranh giới khối; khối dài hơn ngân sách thì cắt giữa khối kèm `partial: true`.
- `cursor` là chuỗi mờ chứa ID khối kế tiếp và vị trí ký tự. Khối đó bị xóa thì trả lỗi `stale_cursor`.

### D5. Tìm

- Dùng `vs-text-vi::fold` (gấp dấu, hạ chữ thường, đ → d) kèm bảng ánh xạ offset về văn bản gốc. Hộp thoại Tìm của `vietword-add-core-authoring` dùng chung hàm này.
- Trả đoạn trích ±40 ký tự và tiêu đề mục gần nhất phía trên.

### D6. Kiểm tra dạng dữ liệu

| Loại | Nguồn |
|---|---|
| `page_count`, `overflow` | `vw-layout` |
| `heading_skip`, `toc_stale` | dàn ý |
| `missing_caption` | hình, bảng không có đoạn chú thích liền kề |
| `spelling` | bộ kiểm tra chính tả (số lượng và vị trí) |
| `template_mismatch` | so style với mẫu FPT (WRD-F9.1) |

Kiểm tra chạy trên ảnh chụp tài liệu, ở luồng nền.

### D7. Nội dung không tin cậy

- Kết quả `read` và `search` để nội dung tài liệu trong trường `content` kèm `"trust": "untrusted_document_content"`.
- Chữ ẩn: thuộc tính ẩn, tương phản chữ/nền < 1,5:1, hoặc cỡ chữ < 2pt. Mặc định loại khỏi `content`, ID ghi vào `hidden_blocks`. Đọc chữ ẩn phải gọi riêng với `include_hidden: true`, và lần gọi đó được ghi nhật ký.
- Bình luận và thay đổi được theo dõi đặt trong `annotations`, kèm tác giả.

### D8. Nhật ký và hoàn tác cả phiên

- Nhật ký nằm trong `Session` của `vw-engine` (mỗi tài liệu một `Session`, đóng tài liệu là mất nhật ký), tối đa 1.000 mục, chỉ gồm thời gian, tên agent, mã phiên, tên công cụ, mã lệnh, ID đối tượng và kết quả, không có chữ của tài liệu. Lệnh ghi tự vào nhật ký; lần đọc (ví dụ đọc chữ ẩn) do `vw-mcp` ghi qua `Session::log_agent_call`. Đặt ở engine thay vì `vw-agent` vì mọi lệnh ghi đi qua engine và `vw-agent` (L4) không giữ trạng thái.
- "Hoàn tác mọi thay đổi của phiên agent" = từ chối mọi thay đổi được theo dõi mang mã phiên đó. Nhờ D2, chữ người dùng tự gõ không bị đụng tới. Chữ người dùng gõ vào giữa đoạn agent chèn làm đoạn đó tách đôi, nên cũng không bị bỏ theo. Lệnh `agent.session.reject` và `agent.session.accept` chỉ người dùng chạy được; agent gọi nhận `user_only`.

### D9. Tự mô tả

- Mô tả công cụ và tham số bằng tiếng Việt và tiếng Anh trong `vw-agent/descriptions/{vi,en}.toml`.
- Tài nguyên MCP `vietword://agent-guide/vi`, `vietword://agent-guide/en`, nhúng từ `docs/agent-guide.*.md` lúc build.
- Gợi ý tên tham số gần đúng bằng khoảng cách Levenshtein ≤ 2.

### D10. Bộ tác vụ agent (WRD-NFR-08)

- `vw-agent/evals/*.toml`: tài liệu đầu vào, câu yêu cầu tiếng Việt, bộ kiểm tra kết quả viết bằng `word.document.check` và điều kiện trên dàn ý.
- Chế độ replay (phản hồi mô hình đã ghi sẵn) chạy trong CI; chế độ mô hình thật chạy hằng tuần. Đây cũng là công cụ đo của SPK-AI-01.

### D11. Vị trí mã

| Phần | Crate |
|---|---|
| ID ổn định, cấp và giữ ID khi sửa | `vw-doc` |
| Đọc, ghi `w14:paraId`, xử lý trùng | `vw-docx` |
| Nguồn gốc lệnh, lô nguyên tử, chạy thử, schema lệnh | `vw-engine` |
| Dàn ý, đọc, tìm, kiểm tra, đánh dấu nội dung, nhật ký | `vw-agent` |
| Gấp dấu, collation | `vs-text-vi` |
| Công cụ MCP, tài nguyên hướng dẫn | `vw-mcp` |
| Pane nhật ký (tạm) | `vw-app` |

## License của phụ thuộc mới

| Crate | License | Dùng cho |
|---|---|---|
| `serde`, `serde_json` | MIT OR Apache-2.0 | Kết quả công cụ dạng JSON |
| `unicode-normalization` | MIT OR Apache-2.0 | `vs-text-vi`; `vw-engine` (chuẩn hóa NFC văn bản thay thế của ảnh và chữ watermark) |
| `proptest` (chỉ để test) | MIT OR Apache-2.0 | Test thuộc tính |
| `quick-xml` | MIT | Đọc XML của .docx (`vw-docx`) |
| `zip` (chỉ bật nén deflate qua `flate2`/`zlib-rs`) | MIT; `flate2` MIT OR Apache-2.0; `zlib-rs` Zlib | Gói .docx (`vw-docx`) |
| `eframe`/`egui` 0.38 (glow, không bật wgpu) | MIT OR Apache-2.0 | Cửa sổ và vẽ giao diện (`vw-app`); phông mặc định của egui: Ubuntu Font Licence, OFL |
| `rfd` | MIT | Hộp thoại mở/lưu tệp của hệ điều hành |
| `arboard` | MIT OR Apache-2.0 | Đọc bộ nhớ tạm cho nút "Dán" |
| `image` 0.25 (chỉ bật PNG, JPEG) | MIT OR Apache-2.0; kéo theo `png`, `fdeflate` MIT OR Apache-2.0; `zune-jpeg`, `zune-core` MIT OR Apache-2.0 OR Zlib | Giải mã ảnh chèn vào tài liệu để vẽ lên trang (`vw-app`) |
| `chrono` 0.4 (chỉ bật `clock`, `std`) | MIT OR Apache-2.0 | Ngày giờ máy cho nút "Ngày giờ" ở thẻ Chèn (`vw-app`) |
| `webbrowser` (qua tính năng `links` của `eframe`) | MIT OR Apache-2.0 | Mở liên kết trong trình duyệt khi Ctrl+bấm (`vw-app`) |
| `epaint` 0.38 (đã có sẵn qua `egui`, nay dùng trực tiếp, bật `default_fonts`) | MIT OR Apache-2.0 | Dựng dòng chữ cho `vw-layout` khi không có cửa sổ, cùng bộ máy với cửa sổ |
| Phông Be Vietnam Pro (tài sản, không phải crate) | SIL OFL 1.1 | Phông giao diện theo design system VietSoft; cần Tech Lead duyệt vì OFL ngoài danh sách ở AGENTS.md |

Khoảng cách Levenshtein tự viết (khoảng 20 dòng) thay vì thêm crate.

## Hiệu năng trên máy chuẩn

Máy chuẩn: i5 thế hệ 10, RAM 8 GB, GPU tích hợp.

| Chỉ tiêu | Mục tiêu | Cách đo |
|---|---|---|
| `word.document.outline` tài liệu 300 trang | ≤ 500 ms (cần chốt ở Cổng 1) | Benchmark CI |
| `word.blocks.read` 8.000 ký tự | ≤ 100 ms (đề xuất) | Benchmark CI |
| `word.document.search` 300 trang | kết quả đầu ≤ 1 giây | Benchmark CI |
| `word.document.check` 80 trang, không gồm chính tả | ≤ 2 giây (đề xuất) | Benchmark CI |
| Độ trễ gõ khi agent đang đọc | p95 ≤ 16 ms (PLT-NFR-02) | Công cụ đo độ trễ gõ |

Đo ngày 14/12/2026 trên máy của dev (Core Ultra 7 155H), chưa phải máy chuẩn, bằng `cargo run --release -p vw-app --example ai_speed`: dàn ý 300 trang p95 0,15 ms; đọc 8.000 ký tự p95 0,16 ms; tìm không dấu 300 trang p95 35 ms; kiểm tra 80 trang p95 0,08 ms. Độ trễ gõ khi agent đang đọc chưa đo riêng.

## Risks / Trade-offs

- Theo dõi thay đổi bắt buộc làm tài liệu có nhiều thay đổi chờ duyệt. Chấp nhận, vì người dùng cần kiểm soát agent. Có thêm lệnh "Chấp nhận mọi thay đổi của phiên agent".
- Mô tả công cụ mặc định bằng tiếng Anh vì mô hình đọc tốt hơn; câu trả lời của agent cho người dùng vẫn theo ngôn ngữ người dùng.
- Tự xây lõi tốn công hơn fork (ADR-0013 §5). Bù lại, ID ổn định và nguồn gốc lệnh có ngay từ thiết kế, không phải vá.

## Migration Plan

Không có dữ liệu cần chuyển. Tài liệu chưa có `w14:paraId` được cấp ID khi mở và ghi khi lưu; Word đọc được thuộc tính này.

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| AG-Q1 | Giới hạn 8.000 ký tự mặc định có hợp với mô hình nhỏ trên máy (SPK-AI-02)? | KhoaHLD | Cổng 1 |
| AG-Q2 | Mô hình tham chiếu cho ngưỡng 85% của bộ tác vụ là mô hình nào? | PO, KhoaHLD | Cổng 1 |
| AG-Q3 | MCP qua stdio cho bản đầu, hay cần cả loopback cho cửa sổ app ngay MVP? | Tech Lead | S1 |
