# Design: vietword-add-ai-plugin

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Bản phác thảo của BA, dựa trên [ADR-0012](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md), [VS-AI-05](../../../docs/vietsoft/02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md) và [AI-native, agent-ready](../../../docs/vietsoft/00-dinh-huong/05-ai-native-va-agent-ready.md). **LamTHH** hoàn thiện các mục [PIC]; **KhoaHLD** xác nhận phần dùng `vs-ai-client`. Tech Lead duyệt trước Cổng 2.

## Context

- **Upstream đã có** (đọc `docs/mcp.md` của WordCraft commit `2f964f5`):
  - máy chủ MCP;
  - công cụ `list_commands`, `execute`, `batch`, `get_text`, `inspect_document`, `render_page`;
  - thay đổi của agent ghi theo tên tác giả riêng và hiện dạng track changes;
  - thư mục agent; kết nối loopback kèm token.
- **Nền tảng (ADR-0012):**
  - `vs-ai-client` có hai bộ chuyển đổi: Anthropic Messages API và OpenAI-compatible Chat Completions.
  - Khóa API nằm trong kho khóa hệ điều hành.
  - Yêu cầu đi thẳng từ máy người dùng tới nhà cung cấp.
  - AI tắt mặc định; PII Shield lớp regex chạy trên máy.
- **Ràng buộc:**
  - Mọi thay đổi đi qua `Session::run` (hoàn tác, track changes).
  - Nội dung tài liệu là dữ liệu, không phải lệnh (AR-07, PLT-SEC-07).
  - Không làm chậm gõ (PLT-NFR-02).

## Goals / Non-Goals

**Goals**

- Dùng được AI với cả ba cách: BYOK, mô hình trên máy, agent qua MCP.
- Mọi sửa đổi do AI tạo đều thấy được, duyệt được, hoàn tác được và có nhãn.
- Agent bên ngoài không làm được việc nhạy cảm nếu người dùng chưa xác nhận trong VietWord.

**Non-Goals**

- Plug-in chạy mã.
- Tự vận hành mô hình (AI Gateway).
- Dịch giữ định dạng, kiểm tra thể thức bằng AI.

## Decisions

### D1. VietWord không gọi nhà cung cấp trực tiếp

Mọi lời gọi qua `vs-ai-client`. VietWord chỉ khai báo tác vụ (tên, câu lệnh hệ thống, năng lực tối thiểu: độ dài ngữ cảnh, có cần gọi công cụ không) và nhận kết quả dạng stream. Đồng ý gửi dữ liệu (AI-F05), che PII (AI-F06) và chính sách tổ chức (AI-F12) nằm trong `vs-ai-client`, không viết lại trong VietWord.

### D2. Gom ngữ cảnh gọn

- **Viết lại:** chỉ gửi vùng chọn, cộng tên kiểu của đoạn.
- **Tóm tắt vùng chọn:** gửi vùng chọn.
- **Tóm tắt cả tài liệu:** gửi chữ theo thứ tự đề mục, bỏ ảnh. Vượt độ dài ngữ cảnh của mô hình thì dừng và đề xuất tóm tắt theo chương; không tự cắt.
- **Dàn ý từ nội dung có sẵn:** gửi danh sách đề mục và câu đầu mỗi mục.
- Đánh dấu nội dung đọc từ tài liệu bằng khối dữ liệu không tin cậy (AR-07) trước khi ghép vào câu lệnh.

### D3. Phát hiện chữ ẩn (WRD-SEC-05)

- Coi là chữ ẩn khi có một trong các dấu hiệu:
  - thuộc tính ẩn (`w:vanish`);
  - màu chữ trùng hoặc gần trùng màu nền (độ tương phản < 1,5:1);
  - cỡ chữ < 2 pt;
  - nằm ngoài vùng trang.
- Chữ ẩn bị loại khỏi phần gửi đi theo mặc định. Bảng trợ lý cảnh báo và có nút chuyển tới vị trí.
- [PIC] Đo số ca báo nhầm trên corpus: ví dụ chữ trắng trên ô bảng nền đậm là chữ hiển thị bình thường, không được coi là chữ ẩn.

### D4. Ghi thay đổi do AI

- Chèn kết quả qua lệnh có kiểu rõ ràng (thay đoạn, chèn đề mục với kiểu), không chèn XML thô (PLT-SEC-10).
- Tác giả revision: "AI (<tên mô hình>)" cho bảng trợ lý; tên agent do MCP khai báo cho cổng MCP (ví dụ "Claude (copyedit)"). Upstream đã cho đặt tên tác giả cho agent.
- Nhãn "do AI tạo": dấu hiệu trong giao diện, cộng thuộc tính tùy chỉnh trong `docProps/custom.xml` (PLT-LEG-20). Hình thức cụ thể chờ pháp chế.
- Một yêu cầu, hoặc một lô lệnh MCP, là một bước hoàn tác (PLT-NFR-52).

### D5. Cổng MCP

- Giữ máy chủ MCP của upstream. Gom vào một mục "VietSoft" dùng chung với VietCell, VietSlide, VietPDF (AR-09). Việt hóa mô tả lệnh, có cả tiếng Anh (AR-08).
- Mặc định tắt. Khi bật:
  - chỉ loopback;
  - mã truy cập sinh ngẫu nhiên, đổi được;
  - từ chối yêu cầu có header `Origin` của trình duyệt, kiểm tra `Host`, để chống trang web gọi vào localhost (DNS rebinding);
  - ưu tiên kênh stdio khi agent hỗ trợ.
- **Lệnh nhạy cảm** cần xác nhận trong hộp thoại của VietWord:
  - tạo hoặc đổi link chia sẻ;
  - xóa tệp;
  - lưu ra ngoài thư mục cho phép;
  - mở tệp ngoài thư mục cho phép;
  - gửi tài liệu sang app khác.
  Danh sách nằm trong mã, agent không sửa được.
- Bảng "Agent đang kết nối": tên ứng dụng, thời điểm kết nối, nút ngắt kết nối.
- [PIC] Kiểm tra upstream đã có cơ chế xác nhận và kiểm tra `Origin`/`Host` chưa (AIP-Q3).

### D6. Gói tác vụ mẫu

- Gói là tệp nén chứa `pack.toml` (tên, mô tả, phiên bản, nhà phát hành) và các tệp `.md`, mỗi tệp một tác vụ.
- Từ chối gói nếu có bất kỳ tệp nào khác `.toml`, `.md`, hoặc gói lớn hơn 1 MB, hoặc đường dẫn trong gói có `..` hay đường dẫn tuyệt đối. Kiểm tra trước khi giải nén, giải nén vào thư mục tạm.
- Gói của tổ chức có thể ký số. [PIC] Đề xuất cách ký dùng chung với gói dữ liệu ngày lễ (PLT-LEG-40).
- Định dạng gói nên dùng chung cho 8 app. Đề xuất đưa vào spec nền tảng ở change sau (AIP-Q4).

### D7. Vị trí mã

| Phần | Nơi đặt | Upstream |
|---|---|---|
| Kết nối nhà cung cấp, kho khóa, đồng ý, PII Shield, chính sách | `vs-ai-client` (nền tảng) | Không |
| Bảng trợ lý | `vs-ui` (nền tảng), tác vụ riêng của VietWord trong crate `vs-*` của VietWord | Không |
| Gom ngữ cảnh, phát hiện chữ ẩn | Crate `vs-*` của VietWord, đọc mô hình tài liệu qua API của `engine` | Không |
| Tác giả revision cho AI | `engine` (đã có) | Không |
| Lệnh nhạy cảm, kiểm tra `Origin`/`Host` của MCP | `craft-mcp-server` | Có, nếu thiếu |
| Gói tác vụ | Crate `vs-*` dùng chung | Không |

### D8. Bản cài đặt khác bản phác thảo ở đâu

| Phần | Cách làm | Lý do |
|---|---|---|
| Bảng trợ lý | Nằm trong `vw-app` | `vs-ui` chưa có. Phần xử lý tách riêng ở `assistant.rs`, không dính giao diện, để chuyển sang dùng chung sau |
| Gom ngữ cảnh, chữ ẩn, tác vụ | `vw-agent` | Agent bên ngoài và trợ lý cùng cần lọc chữ ẩn |
| Cổng MCP | `vw-mcp`: cổng HTTP chỉ gắn vào địa chỉ của máy này, và `vietsoft-mcp` làm cầu nối stdio cho ứng dụng AI | Agent chỉ biết một lệnh để chạy; mã truy cập không nằm trong tệp cài đặt của ứng dụng AI |
| Giao thức | Trả lời cả bản MCP 2026-07-28 và các bản cũ mở phiên bằng `initialize` | Ứng dụng AI cập nhật không cùng lúc |
| Hỏi ý người dùng | Lời gọi của agent chờ tối đa 45 giây, rồi trả `needs_user_confirmation` để agent gọi lại | Phần lớn lần hỏi được trả lời ngay trong một lời gọi |
| Nhiều cửa sổ | Agent vào cửa sổ người dùng dùng sau cùng | Một máy chỉ công bố một cổng |
| Giá tiền | Người dùng nhập giá bằng đồng cho một triệu token | VietWord không biết giá hiện hành của nhà cung cấp |
| Gói tác vụ | Đọc trong bộ nhớ, giữ nguyên một tệp, không giải nén ra đĩa | Không có đường cho tệp trong gói thoát ra thư mục khác |

Điểm yếu đã biết:

- Tên agent do ứng dụng tự khai. Giao diện nói rõ điều này; giới hạn số lô tính chung cho mọi tên.
- VietWord bị tắt đột ngột thì số cổng cũ còn trong tệp `mcp-port`. Một chương trình khác trên cùng máy chiếm đúng cổng đó có thể nhận được mã truy cập từ cầu nối. Mở lại VietWord thì số cổng được ghi mới.
- Phát hiện chữ ẩn chưa xét màu nền của đoạn và của ô bảng.

## License của phụ thuộc mới

Đã đọc license bằng `cargo metadata` cho cả cây phụ thuộc: không có GPL, LGPL hay AGPL bắt buộc.

| Phụ thuộc | License | Dùng cho |
|---|---|---|
| `toml` 1.2 | MIT OR Apache-2.0 | Đọc `pack.toml` (`vs-task-pack`) |
| `zip` 9.9 | MIT | Đọc gói tác vụ; đã dùng ở `vw-docx` |
| `getrandom` 0.4 | MIT OR Apache-2.0 | Mã truy cập của cổng MCP (`vw-app`) |
| `egui_kittest` 0.38 (chỉ để test) | MIT OR Apache-2.0 | Bấm thử cả cửa sổ qua tên nút, không cần màn hình |
| Phụ thuộc của `vs-ai-client` | Xem [design của change nền tảng](../platform-update-ai-byok-mcp/design.md#license-của-phụ-thuộc-mới) | HTTP, kho khóa, đọc chính sách |
| Mô hình AI | Không đóng gói | Người dùng tự tải qua Ollama hoặc LM Studio; VietSoft không phân phối lại mô hình (VS-AI-05 §5) |

## Hiệu năng trên máy chuẩn

| Chỉ tiêu | Mục tiêu (đề xuất) | Cách đo |
|---|---|---|
| Mở bảng trợ lý | ≤ 300 ms | Đo giao diện |
| Gom ngữ cảnh dàn ý tài liệu 80 trang | ≤ 200 ms | Benchmark |
| Quét chữ ẩn tài liệu 80 trang | ≤ 500 ms, chạy luồng nền | Benchmark |
| Gõ trong lúc kết quả AI đang stream | p95 ≤ 16 ms (PLT-NFR-02) | Công cụ đo độ trễ gõ |
| RAM thêm khi bảng trợ lý mở | ≤ 50 MB, không tính mô hình trên máy (chạy trong tiến trình Ollama riêng) | Đo khi mở tài liệu 100 trang |

Đo ngày 14/12/2026 trên máy của dev (Core Ultra 7 155H, 32 GB, Windows 11), bản release, báo cáo 81 trang. Máy này nhanh hơn máy chuẩn nên vẫn phải đo lại ở máy chuẩn. Lệnh đo: `cargo run --release -p vw-app --example ai_speed`. Thời gian một khung hình không gồm card đồ họa và màn hình.

| Chỉ tiêu | Đo được |
|---|---|
| Mở bảng trợ lý | 9–14 ms |
| Gom ngữ cảnh dàn ý | p95 1,1–1,3 ms |
| Gom cả bài và quét chữ ẩn | p95 1,4–1,5 ms, nên không cần luồng nền |
| Gõ một chữ khi chưa dùng AI | p95 1,7–3,4 ms |
| Gõ một chữ khi AI đang trả lời | p95 1,9–2,3 ms |
| RAM thêm | Chưa đo |

## Risks / Trade-offs

- Loại chữ ẩn khỏi phần gửi đi có thể làm bản tóm tắt thiếu chữ người dùng cố ý làm nhỏ (ví dụ chú thích cỡ 1,5 pt). Chấp nhận, vì có cảnh báo và người dùng thấy vị trí.
- Bắt xác nhận cho lệnh nhạy cảm làm agent chạy chậm hơn trong tác vụ dài. Chấp nhận để giữ AR-06.
- Tên tác giả "AI (<tên mô hình>)" làm lộ người dùng đã dùng mô hình nào khi gửi tệp. Đây là chủ ý, để minh bạch về liêm chính học thuật (AI-R4).

## Migration Plan

Không có dữ liệu cũ. Khi archive, liên kết "AI viết lại có gắn nhãn" trong PRD đổi sang `openspec/specs/vietword-ai/spec.md`.

## Open Questions

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| AIP-Q1 | Ai mở change nền tảng sửa `platform-ai-gateway` theo ADR-0012, và khi nào? | BA + KhoaHLD | Trước Cổng 1 |
| AIP-Q2 | Pháp chế: chuyển dữ liệu ra nước ngoài khi người dùng tự đưa khóa (PLT-LEG-05, AI-T2) ⚖️ | BA + pháp chế | S1 |
| AIP-Q3 | ~~Máy chủ MCP upstream đã có xác nhận lệnh nhạy cảm và kiểm tra `Origin`/`Host` chưa?~~ Không còn cần: VietWord tự viết cổng và có cả hai | LamTHH | Xong |
| AIP-Q4 | Định dạng gói tác vụ có dùng chung cho 8 app không? Ai sở hữu? | BA, Tech Lead | Beta |
| AIP-Q5 | Mô hình trên máy nào đủ tốt cho tóm tắt tiếng Việt (SPK-AI-02)? | anhpt140 | S2 |
