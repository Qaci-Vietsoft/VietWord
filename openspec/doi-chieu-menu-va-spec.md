# Đối chiếu VS-FEAT-01 (menu Microsoft/Google) với spec OpenSpec

> BA lập ngày 09/12/2026. Nguồn: [01-doi-chieu-menu-microsoft-google.md](../docs/vietsoft/03-ung-dung/01-doi-chieu-menu-microsoft-google.md), so với spec sau khi archive cả 15 change đang mở (bản chạy thử).
> Chỉ xét các dòng có đợt **MVP** hoặc **Beta**. Dòng GA, "Không", "—" bỏ qua.
> Cách so: đọc tên requirement và tìm từ khóa trong nội dung requirement, scenario. Chưa đọc từng scenario một, nên có thể có vài mục ghi "thiếu" nhưng thật ra đã nằm trong một scenario. Người review nên kiểm lại trước khi viết change bổ sung.

## Tóm tắt

| App | Dòng MVP/Beta trong VS-FEAT-01 | Thiếu hoặc mới phủ một phần | Mức |
|---|---|---|---|
| VietWord | 62 | 0 (14 dòng đã viết vào change `vietword-add-menu-gaps`) | Đủ khi change được duyệt |
| VietCell | 45 | 12 | Có 1 mục lớn: khóa theo trang tính, vùng (L2) |
| VietSlide | 34 | 7 | Có 1 mục lớn: giao slide cho thành viên |
| VietPDF | 20 | 3 | Nhỏ |
| VietBrowser | 26 | 2 | Nhỏ |
| VietMail | 22 | 3 | Nhỏ |
| VietCalendar | 19 | 0 | Đủ |
| VietNotion | 22 | 2 | Nhỏ |
| Ý xuyên suốt (§0) | — | 2 | Dịch bằng AI và gõ giọng nói chưa có ở mọi app |

## 1. VietWord

> 09/12/2026: cả 14 dòng dưới đây đã có requirement trong change [vietword-add-menu-gaps](changes/vietword-add-menu-gaps/proposal.md). Bảng giữ lại để truy vết.

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Home › Font › **Change Case**, Clear formatting | MVP | Thiếu. VS-FEAT-01 yêu cầu viết hoa đúng chữ có dấu (ă → Ă, đ → Đ) và không lỗi với NFD. Nên thêm vào WRD-F1.1 |
| Home › Paragraph › hiện ký tự ¶ | MVP | Thiếu |
| File › Options › ngôn ngữ giao diện tiếng Việt | MVP | Thiếu (áp dụng cho cả 8 app, nên đưa vào `platform-desktop`) |
| Insert › Symbol, ký tự đặc biệt, đường kẻ ngang | MVP | Thiếu |
| Insert › Table › chuyển chữ ↔ bảng | MVP | Thiếu trong WRD-F3.1 |
| Layout › Hyphenation (gạch nối cho đoạn tiếng Anh) | MVP | Một phần: spec chỉ nói tiếng Việt không ngắt âm tiết |
| Layout › Line Numbers | MVP | Thiếu |
| View › Ruler, Gridlines, Split, Side by Side, New Window | MVP | Một phần: WRD-F2.5 có chế độ xem, Tập trung, hai trang cạnh nhau |
| References › kiểu trích dẫn **APA 7 – Việt Nam, IEEE – Việt Nam** (tài liệu tiếng Việt xếp trước, xếp theo tên) | MVP/Beta | Thiếu. WRD-F7.2 chỉ có APA 7 và IEEE chuẩn. PRD đã có mã WRD-F7.4 |
| Mailings › Rules (IF, SKIPIF), Address Block, Greeting Line | Beta | Thiếu trong WRD-F8.1 |
| Mailings › Envelopes, Labels | Beta | Thiếu |
| Insert › Drop Cap, Object | Beta | Thiếu |
| References › Researcher, Smart Lookup (qua AI) | Beta | Thiếu |
| Review › Translate (qua AI) | Beta | Thiếu. PRD có WRD-F12.3 |

## 2. VietCell

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Góc phải › khóa theo trang tính, vùng (L2) | Beta | **Thiếu.** PRD có CEL-F9.3. VietWord và VietSlide đều đã có requirement L2 |
| Home › Format as Table, Cell Styles; Insert › Table | MVP | Thiếu |
| Home › Find & Select (tìm không dấu trong ô) | MVP | Thiếu. Spec chỉ có tìm không dấu trong danh sách chọn và hộp lọc |
| Insert › Pictures, Shapes, Text box, WordArt | MVP | Thiếu |
| Insert › Link | MVP | Thiếu |
| Insert › Header & Footer (khi in), Symbol, Equation | MVP | Thiếu |
| Formulas › Calculation Options (tự động/thủ công, tính lặp) | MVP | Thiếu |
| Page Layout › Themes, Background | MVP | Thiếu |
| Data (Google) › gợi ý làm sạch bằng AI | Beta | Thiếu. PRD có CEL-F10.3 |
| Data › Consolidate | Beta | Thiếu |
| Review › Spelling (chính tả tiếng Việt trong ô) | Beta | Thiếu |
| Review › Translate (qua AI) | Beta | Thiếu |

## 3. VietSlide

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Góc phải › **giao slide cho thành viên** | MVP | **Thiếu.** PRD có SLD-F7.4. Đây là một phần của cách làm nhóm khi chưa có máy chủ |
| Slide Show › Custom Show, Set Up Slide Show | MVP | Thiếu (Ẩn slide đã có) |
| View › Handout Master, Notes Master | MVP | Một phần: SLD-F1.2 chỉ có slide master |
| View › Ruler, Gridlines, Guides | MVP | Thiếu |
| Home › Designer, gợi ý bố cục bằng AI | Beta | Thiếu. Proposal VietSlide để ngoài phạm vi (SLD-F1.5), nhưng VS-FEAT-01 ghi Beta. Cần thống nhất |
| Home › Dictate | Beta | Thiếu |
| Review › Translate (qua AI) | Beta | Thiếu |

## 4. VietPDF

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Organize Pages › Replace (thay trang) | MVP | Cần kiểm lại trong "Tổ chức trang (PDF-F3.1)"; không thấy từ khóa |
| Edit PDF › link, header/footer, background | Beta | Một phần: PDF-F6.1 chỉ có sửa chữ, ảnh, watermark |
| Export PDF › sang ảnh | MVP | Thiếu |

## 5. VietBrowser

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Menu chính › Print | MVP | Thiếu |
| Tích hợp Store › mở app của Store trong cửa sổ riêng | Beta | Một phần: có SSO app con (BRW-F6.3), chưa có BRW-F6.2 |

## 6. VietMail

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Home › Print | MVP | Thiếu |
| Home › Translate (qua AI) | Beta | Thiếu |
| Soạn thư › Dictate | Beta | Thiếu |

## 7. VietCalendar

Đủ các dòng MVP và Beta.

## 8. VietNotion

| Tab › Tính năng | Đợt | Tình trạng trong spec |
|---|---|---|
| Home › Tags (To Do, Important), khối callout, toggle | MVP | Cần kiểm lại trong "Soạn thảo theo khối"; không thấy từ khóa callout, toggle |
| View › chế độ đọc | Beta | Thiếu |

## 9. Ý xuyên suốt (§0 của VS-FEAT-01)

| Ý | Tình trạng |
|---|---|
| Translate qua Plug-in AI cho mọi app | Có ở VietBrowser, VietNotion và VietWord (change `vietword-add-menu-gaps`) |
| Dictate bằng bộ nhận giọng nói của hệ điều hành (Beta) | Mới có ở VietWord |
| Read Aloud bằng giọng đọc hệ điều hành (Beta) | Có ở VietWord, VietPDF, VietBrowser. Đủ cho các app cần |
| Version history trên máy | Có ở VietWord, VietCell, VietSlide, VietNotion |
| Plug-in AI, cổng MCP, bậc chia sẻ S0–S3 | Có ở spec nền tảng |

## Đề xuất

- Hai mục lớn nên bổ sung trước Cổng 1: khóa theo trang tính, vùng của VietCell (CEL-F9.3) và giao slide cho thành viên (SLD-F7.4).
- Dịch và gõ giọng nói nên viết **một lần** ở spec nền tảng (`platform-ai-gateway` cho dịch, `platform-desktop` cho giọng nói và ngôn ngữ giao diện). Từng app chỉ thêm một scenario.
- Các mục nhỏ còn lại gom thành một change bổ sung cho mỗi app, hoặc thêm vào change đang mở trước khi qua Cổng 1.
