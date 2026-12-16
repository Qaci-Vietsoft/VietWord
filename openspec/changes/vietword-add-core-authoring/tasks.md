# Tasks: vietword-add-core-authoring

> **Theo [ADR-0013](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

> Mỗi task nhỏ hơn 1 ngày công. PIC: LamTHH. Đánh dấu `[x]` khi xong, kèm link pull request. Số trong ngoặc là số scenario của requirement.

## 1. Chuẩn bị

- [ ] 1.1 Đọc cách bản tham khảo (WordCraft) làm 17 requirement, ghi điều học được vào design (không chép mã); viết test scenario trước khi cài đặt
- [ ] 1.2 Nhờ QA (người vận hành Word) ghi kết quả tham chiếu cho các scenario khứ hồi với Word
- [ ] 1.3 Thêm 10 tệp vào corpus: bảng nhiều ô gộp, danh sách "CHƯƠNG I", phần ngang xen phần dọc, đầu trang theo phần, SmartArt

## 2. Soạn và định dạng văn bản (dòng 1)

- [ ] 2.1 Test "Định dạng chữ tiếng Việt có dấu", "Sao chép định dạng" (WRD-F1.1) — *một phần: test mức editor cho đậm/nghiêng và sao định dạng; chưa đối chiếu kết quả mở bằng Word*
- [ ] 2.2 Kiểm tra độ phủ chữ tiếng Việt của phông và cảnh báo (D7); test "Phông không đủ dấu tiếng Việt"
- [ ] 2.3 Kiểm tra căn đều không gạch nối với đoạn tiếng Việt; test các scenario của WRD-F1.2 (3)
- [ ] 2.4 Kiểm tra `isLgl` và khởi động lại cấp con; test các scenario của WRD-F1.3 (3)
- [x] 2.5 `vs-text-vi::fold` kèm ánh xạ offset và proptest (dùng kết quả T-WRD-01 nếu đã xong)
- [x] 2.6 Nối bộ so khớp Find vào bản gấp, thêm ô "Phân biệt dấu"; test "Tìm không dấu" — *nhánh `feat/app-shell`: `Editor::find_next`, hộp Tìm và thay thế*
- [ ] 2.7 Test "Thay thế tất cả rồi hoàn tác", "Chữ dựng sẵn và chữ tổ hợp" — *một phần: "Thay thế tất cả rồi hoàn tác" có test; NFC/NFD khi thay thế chưa*
- [ ] 2.8 Benchmark tìm trong 300 trang; test "Tài liệu dài"
- [ ] 2.9 Dòng "Số từ (ước lượng theo tách từ)" (sau T-WRD-07); test các scenario của WRD-F5.6 (3)

## 3. Kiểu, mục lục, danh mục (dòng 2)

- [ ] 3.1 Bộ kiểu tiếng Việt qua catalog giao diện, giữ tên chuẩn Word; test các scenario của WRD-F2.1 (3)
- [ ] 3.2 Nhãn chú thích tiếng Việt mặc định; test các scenario của WRD-F2.3 (3)
- [ ] 3.3 Kiểm tra vòng lặp cập nhật mục lục (D5, T-WRD-14); test "Mục lục làm tăng số trang", "Bấm vào dòng mục lục" — *một phần, nhánh `feat/ribbon-tabs`: lệnh `toc.insert`/`toc.update`, mục lục có số trang và dấu chấm dẫn, ghi trường `TOC`/`PAGEREF`; chưa kiểm tra vòng lặp khi mục lục làm tăng số trang, chưa bấm dòng mục lục để tới*
- [ ] 3.4 Chạy lại "Thêm chương mới", "Tài liệu chưa có tiêu đề" của WRD-F2.2
- [ ] 3.5 Chèn mục lục tại con trỏ: con trỏ ở đầu đoạn thì mục lục nằm trước đoạn đó (scenario "Con trỏ ở đầu đề mục" của WRD-F2.2, mới, cần BA duyệt)
- [ ] 3.5 Kiểm tra đánh số lại sau kéo thả trong ngăn điều hướng; test các scenario của WRD-F2.4 (2)

## 4. Bảng, hình ảnh, hình vẽ (dòng 3)

- [ ] 4.1 Bảng collation `vi` (D2, T-WRD-09)
- [x] 4.2 ~~Mở PR upstream cho collation `vi`~~ Bỏ (ADR-0013); collation `vi` nằm trong `vs-text-vi::collate`
- [ ] 4.3 Test các scenario của WRD-F3.1 (3); so sắp xếp 200 họ tên với đáp án BA lập tay
- [ ] 4.4 Không tự tải ảnh từ xa (D6); test "Ảnh liên kết từ Internet" (ghi lưu lượng mạng trong test)
- [ ] 4.5 Test "Ảnh bao chữ vuông", "Nén ảnh trước khi nộp" — *một phần, nhánh `feat/mvp-release`: "Ảnh bao chữ vuông" có test ở engine, docx và cửa sổ (bấm chọn ảnh, 8 tay nắm đổi cỡ, cắt, xoay 90°, lật, văn bản thay thế, 5 kiểu bao chữ, kéo để dời; đọc/ghi `wp:anchor`, `a:srcRect`, `a:xfrm`); bao chữ vuông đang tính theo cả đoạn, chưa theo từng dòng; chưa có "Nén ảnh trước khi nộp"*
- [ ] 4.6 Thông báo SmartArt chưa sửa được; test các scenario của WRD-F3.3 (3)

## 5. Bố cục trang (dòng 4)

- [ ] 5.1 Kiểm tra lỗi nhập lề; test các scenario của WRD-F4.1 (3) — *một phần, nhánh `feat/ribbon-tabs`: `page.setup` báo lỗi lề vượt bề rộng trang kèm lề lớn nhất được; chưa đủ 3 scenario*
- [ ] 5.2 Test các scenario của WRD-F4.2 (2)
- [ ] 5.3 Test các scenario của "Đầu trang và chân trang (WRD-F4.3)" (3); kiểm tra "Liên kết với phần trước" không tự bật lại sau khi lưu — *một phần, nhánh `feat/ribbon-tabs`: một đầu trang, chân trang và số trang cho cả tài liệu, bỏ số trang đầu theo NĐ 30; chưa có đầu trang theo phần và "Liên kết với phần trước"*

## 6. Chính tả tiếng Anh, tham chiếu chéo (dòng 5, 7)

- [ ] 6.1 Test các scenario của WRD-F5.2 (3), gồm chạy khi tắt mạng
- [ ] 6.2 Test các scenario của WRD-F7.3 (3)

## 7. IME, hiệu năng, tài liệu

- [ ] 7.1 Chạy ma trận IME (I1–I12 × C1–C17) cho hộp thoại Tìm và thay thế, ô bảng, hộp văn bản, đầu trang và chân trang
- [ ] 7.2 Đưa benchmark vào CI: tìm 300 trang, thay 1.000 chỗ, cập nhật mục lục 80 trang, sắp xếp 1.000 hàng
- [ ] 7.3 Đo độ trễ gõ trong lúc dựng bản gấp (PLT-NFR-02)
- [ ] 7.4 Cập nhật hướng dẫn người dùng tiếng Việt: tìm không dấu, đánh số chương, danh mục hình và bảng, đầu trang theo phần
- [ ] 7.5 Chạy `openspec validate vietword-add-core-authoring --strict`; nhờ BA archive sau Cổng 3

## 8. Agent-ready (theo `vietword-add-agent-ready-core`)

- [ ] 8.1 Test qua MCP: agent tìm "nguyen" không dấu và nhận ID đoạn (dùng chung `vs-text-vi::fold` với hộp thoại Tìm)
- [ ] 8.2 Test qua MCP: agent sắp xếp bảng theo cột "Họ tên" bằng ID bảng; thứ tự khớp test 4.3
- [ ] 8.3 Test qua MCP: agent cập nhật mục lục trong một lô; `word.document.check` không còn `toc_stale`
- [ ] 8.4 Ghi command id và tham số của các lệnh mới (cảnh báo phông, đếm từ ước lượng) vào `descriptions/vi.toml`
