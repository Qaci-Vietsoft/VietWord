# Tasks: vietword-add-ai-plugin

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH; [NT] là việc phối hợp với nhóm nền tảng AI (KhoaHLD). Đánh dấu `[x]` khi xong, kèm link pull request.

## 1. Chuẩn bị

- [ ] 1.1 Đọc `docs/mcp.md` và máy chủ MCP của bản tham khảo để học (không chép mã), trả lời AIP-Q3 (xác nhận lệnh nhạy cảm, kiểm tra `Origin`/`Host`) — *một phần, nhánh `feat/ai-plugin`: cổng tự viết đã có xác nhận và kiểm tra `Origin`/`Host` nên AIP-Q3 không còn chặn; chưa đọc mã bản tham khảo*
- [ ] 1.2 [NT] Thống nhất API của `vs-ai-client` mà VietWord dùng: khai báo tác vụ, stream kết quả, lỗi vượt ngữ cảnh — *một phần, nhánh `feat/ai-plugin`: `vs-ai-client` đã có API này; chờ KhoaHLD xem lại*
- [ ] 1.3 BA mở change nền tảng sửa `platform-ai-gateway` theo ADR-0012 (AIP-Q1)

## 2. Bảng trợ lý và viết lại

- [x] 2.1 Khai báo tác vụ VietWord (viết lại 4 văn phong, tóm tắt, tạo dàn ý) cùng năng lực tối thiểu — *nhánh `feat/ai-plugin`*
- [x] 2.2 Gắn bảng trợ lý chung của `vs-ui` vào VietWord; lệnh nhanh khi bôi đen — *nhánh `feat/ai-plugin`: bảng nằm trong `vw-app` vì `vs-ui` chưa có; nhánh `feat/mvp-release`: trợ lý thành ngăn bên phải trang, mở từ thanh dọc bên phải (Ctrl+Alt+I), giữ lịch sử trò chuyện, gõ tiếp được trong trang khi đang chat*
- [x] 2.3 Test "Chưa kết nối mô hình" (ghi lưu lượng mạng), "Mô hình trên máy khi không có mạng" — *nhánh `feat/ai-plugin`*
- [x] 2.4 [NT] Test "Lần đầu gửi ra ngoài máy", "Che dữ liệu cá nhân trước khi gửi" trên VietWord — *nhánh `feat/ai-plugin`*
- [x] 2.5 Ghi thay đổi với tác giả "AI (<tên mô hình>)" khi theo dõi thay đổi bật (D4) — *nhánh `feat/ai-plugin`*
- [x] 2.6 Test "Viết lại văn phong học thuật", "Tổ chức tắt AI", "Theo dõi thay đổi đang bật" — *nhánh `feat/ai-plugin`*
- [x] 2.7 Gửi kèm các lượt trước của cuộc trò chuyện; nút "Thay bản đã chèn", "Chèn thêm", "Thử lại" sau khi chèn; test "Làm lại thay bản đã chèn", "Bản đã chèn không còn trong tài liệu". Requirement mới, cần BA duyệt — *nhánh `fix/ai-ask-again`*

## 3. Tóm tắt và dàn ý

- [x] 3.1 Gom ngữ cảnh theo tác vụ (D2), bọc nội dung là dữ liệu không tin cậy — *nhánh `feat/ai-plugin`*
- [ ] 3.2 Phát hiện chữ ẩn (D3), cảnh báo kèm nút chuyển tới vị trí; đo báo nhầm trên corpus — *một phần, nhánh `feat/ai-plugin`: phát hiện, cảnh báo và nút chuyển tới xong; chưa đo báo nhầm vì chưa có corpus; chưa xét nền của đoạn và của ô bảng*
- [x] 3.3 Test "Chữ ẩn chứa chỉ dẫn" — *nhánh `feat/ai-plugin`*
- [x] 3.4 Chèn dàn ý bằng kiểu Tiêu đề 1–3, có nhãn AI; test "Dàn ý báo cáo đồ án" — *nhánh `feat/ai-plugin`*
- [x] 3.5 Báo vượt giới hạn ngữ cảnh, đề xuất tóm tắt theo chương; test "Tài liệu vượt giới hạn của mô hình" — *nhánh `feat/ai-plugin`*

## 4. Cổng MCP

- [x] 4.1 Gom máy chủ MCP vào mục "VietSoft"; Việt hóa mô tả lệnh (AR-08) — *nhánh `feat/ai-plugin`: hiện chỉ có công cụ của VietWord*
- [x] 4.2 Công tắc "Cho phép AI điều khiển VietSoft", danh sách thư mục cho phép, bảng agent đang kết nối — *nhánh `feat/ai-plugin`*
- [ ] 4.3 Danh sách lệnh nhạy cảm và hộp thoại xác nhận của VietWord (D5); test "Tài liệu chứa chỉ dẫn đòi chia sẻ" — *một phần, nhánh `feat/ai-plugin`: mở và lưu ngoài thư mục đều hỏi; VietWord chưa có lệnh chia sẻ, xóa tệp, gửi sang app khác nên chưa có gì để xác nhận, test kiểm tra agent không có công cụ nào như vậy*
- [x] 4.4 Test "Tệp ngoài thư mục cho phép", "Cổng tắt mặc định và chỉ nhận kết nối trên máy" — *nhánh `feat/ai-plugin`*
- [x] 4.5 Chạy SPK-AI-03 làm test "Agent định dạng báo cáo theo mẫu FPT" (thay đổi được theo dõi, một lần Hoàn tác cho một lô) — *nhánh `feat/ai-plugin`: test chạy với agent giả lập; kiểu của mẫu FPT chờ WRD-F9.1*
- [x] 4.6 Giới hạn số lệnh mỗi lô và số lô mỗi phút (AIP-T7) — *nhánh `feat/ai-plugin`*

## 5. Gói tác vụ mẫu (Beta)

Bỏ khỏi giao diện VietWord ngày 19/12/2026 theo yêu cầu chủ sản phẩm (xem requirement AI-F11 trong spec); `vs-task-pack` và test của nó giữ lại.

- [x] 5.5 Bỏ "Tác vụ mẫu" khỏi bảng trợ lý và mục "Gói tác vụ" khỏi Cài đặt AI; test "Không có tác vụ mẫu"
- [x] 5.6 Ngăn Trợ lý AI cùng kiểu với VietSlide; test "Ngăn trống khi đã kết nối", "Trình bày tài liệu bằng một nút". Requirement mới, cần BA duyệt

- [x] 5.1 Định dạng gói `pack.toml` + `.md`, trình cài đặt kiểm tra trước khi giải nén (D6) — *nhánh `feat/ai-plugin`: không giải nén ra đĩa, gói đọc thẳng trong bộ nhớ*
- [x] 5.2 Test "Cài gói của khoa", gồm sửa câu lệnh trước khi gửi — *nhánh `feat/ai-plugin`*
- [x] 5.3 Test "Gói chứa mã", thêm ca gói có `..`, đường dẫn tuyệt đối, gói > 1 MB (AIP-T6) — *nhánh `feat/ai-plugin`*
- [ ] 5.4 BA soạn gói mẫu đầu tiên ("viết lời cảm ơn khóa luận", "chuyển giọng sang văn bản hành chính") — *một phần, nhánh `feat/ai-plugin`: có gói mẫu ba tác vụ để dùng thử; chờ BA sửa câu chữ*

## 6. Bảo mật (theo threat-model.md)

- [ ] 6.1 Bộ 20 tài liệu chứa chỉ dẫn ẩn chạy trong CI: không lệnh nhạy cảm nào được thực hiện khi chưa xác nhận (AIP-T1) — *một phần, nhánh `feat/ai-plugin`: bộ 20 tài liệu chạy trong `cargo test`; repo chưa có CI*
- [x] 6.2 Test gọi cổng MCP từ trang web (có `Origin`), từ máy khác trong LAN, không có mã truy cập (AIP-T2) — *nhánh `feat/ai-plugin`: máy khác trong LAN: test kiểm tra cổng chỉ gắn vào địa chỉ của máy này, chưa thử từ một máy thứ hai*
- [x] 6.3 Tìm chuỗi khóa API trong thư mục cài đặt, nhật ký, crash report sau khi nhập khóa (AIP-T3) — *nhánh `feat/ai-plugin`: app chưa có crash report nên phần này chưa có gì để quét*
- [x] 6.4 Test agent cố chèn trường `INCLUDEPICTURE` trỏ ra mạng bị từ chối (AIP-T5) — *nhánh `feat/ai-plugin`*

## 7. IME, hiệu năng, tài liệu

- [ ] 7.1 Chạy ma trận IME cho ô nhập của bảng trợ lý và ô sửa câu lệnh tác vụ
- [ ] 7.2 Benchmark: mở bảng trợ lý, gom ngữ cảnh 80 trang, quét chữ ẩn 80 trang; đo độ trễ gõ khi đang stream (PLT-NFR-02) — *một phần, nhánh `feat/ai-plugin`: đo bằng `cargo run --release -p vw-app --example ai_speed`, số ở design.md; chưa đo trên máy chuẩn*
- [x] 7.3 Cập nhật hướng dẫn người dùng tiếng Việt: kết nối mô hình, dùng bảng trợ lý, bật cổng MCP an toàn, cài gói tác vụ — *nhánh `feat/ai-plugin`: [huong-dan-ai.md](../../../docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md)*
- [ ] 7.4 Chạy `openspec validate vietword-add-ai-plugin --strict`; nhờ BA archive sau Cổng 3 và sau khi change nền tảng `platform-ai-gateway` đã archive

## 8. Định dạng theo chủ đề (WRD-F12.6, mã mới)

- [x] 8.1 `design.set` nhận `heading_font`: phông của tiêu đề và đề mục, lưu vào kiểu trong .docx, đọc lại được — *nhánh `feat/ai-theme`*
- [x] 8.2 `vw_agent::theme`: đọc bộ định dạng từ câu trả lời, giữ tương phản, lọc phông và hoa văn, ra lệnh `design.set`, `text.*`, `para.set_props`; áp lại thay hoa văn cũ — *nhánh `feat/ai-theme`*
- [x] 8.3 Câu lệnh "Hỏi trợ lý" dạy mô hình trả bộ định dạng khi được nhờ định dạng; thẻ xem trước và nút Áp dụng định dạng, một bước Hoàn tác — *nhánh `feat/ai-theme`: đã thử với Claude Code (haiku) thật trên Windows*
- [x] 8.6 Nội dung trợ lý soạn được trình bày sẵn: `# ` thành Tiêu đề tài liệu, `##` đề mục, `- ` danh sách, **đậm**, *nghiêng*, màu chữ, canh giữa/phải; `para.insert` nhận `align` và `runs`. Thư cho một dịp đi kèm bộ định dạng: nút Chèn và định dạng (một bước Hoàn tác) và Chỉ chèn chữ — *nhánh `feat/ai-theme`*
- [x] 8.4 Phông emoji của hệ điều hành làm phông dự phòng; thêm Palatino Linotype, Constantia, Candara, Corbel — *nhánh `feat/ai-theme`: Windows có Segoe UI Emoji/Symbol; macOS, Linux tìm Apple Color Emoji, Noto Color Emoji nhưng chưa thử*
- [x] 8.5 Hướng dẫn người dùng: nhờ trợ lý định dạng — *nhánh `feat/ai-theme`: [huong-dan-ai.md](../../../docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md)*
