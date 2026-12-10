# ADR-0003: OOXML là định dạng lưu mặc định; giữ nguyên phần không hiểu khi lưu

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | VietWord, VietCell, VietSlide (và VietNotion ở phần xuất/nhập) |

## 1. Bối cảnh

Người dùng Việt Nam trao đổi file .docx/.xlsx/.pptx với người dùng Microsoft Office hằng ngày. Nguyên tắc sản phẩm số 2: "mở được file người khác gửi". ArtCraft: GridCraft dùng XLSX làm định dạng gốc; WordCraft đọc/ghi .docx; DeckCraft có định dạng riêng `.deckcraft` (zip + JSON) và đọc/ghi .pptx.

## 2. Phương án

| Phương án | Ưu | Nhược |
|---|---|---|
| **A. OOXML là định dạng lưu mặc định** | Không phải "Lưu thành" khi gửi cho người dùng Office; trục tự chủ T4 (định dạng là chuẩn ISO) | Một số tính năng riêng của VietSoft phải lưu bằng phần mở rộng (custom XML part) |
| B. Định dạng riêng, OOXML để xuất | Tự do thiết kế | Người dùng quên xuất; rủi ro khóa định dạng |
| C. ODF mặc định | Chuẩn mở | Hầu hết người nhận ở VN dùng Office; LibreOffice cho thấy rủi ro này |

## 3. Quyết định

- **A.** Lưu mặc định .docx/.xlsx/.pptx. VietSlide đặt .pptx làm mặc định thay cho `.deckcraft`.
- Dữ liệu riêng của VietSoft (nhãn "do AI tạo", metadata cộng tác) lưu trong custom XML part / custom properties theo đúng cơ chế mở rộng của OOXML, để Office bỏ qua mà không báo lỗi.
- **Pass-through:** khi lưu, giữ nguyên các phần app chưa hiểu (macro `vbaProject.bin`, SmartArt, đối tượng OLE, phần mở rộng `mc:AlternateContent`). Đây là yêu cầu PLT-NFR-14.
- ODF (.odt/.ods/.odp): nhập và xuất, không phải mặc định.
- Khi cộng tác trên cloud: trạng thái làm việc là snapshot CRDT/khóa đối tượng; bản OOXML được sinh ra khi tải về hoặc mở offline.

## 4. Hệ quả

- Corpus tương thích là tài sản quan trọng nhất của 3 app này; chạy hằng đêm (PLT-NFR-24).
- Cần test "lưu bằng VietSoft rồi mở bằng Microsoft Office không báo lỗi" (PLT-NFR-23); cần một máy có Office hợp lệ để kiểm tra.
- Một số tính năng của Office mà VietSoft chưa hỗ trợ sẽ hiển thị dạng giữ chỗ (placeholder) có giải thích, không xóa.
