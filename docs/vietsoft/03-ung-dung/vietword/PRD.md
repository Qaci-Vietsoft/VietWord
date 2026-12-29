# PRD: VietWord (MVP → Beta)

> **Theo [ADR-0013](../../02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | WRD-PRD |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| PIC | LamTHH |
| BA | BA dự án |
| Người duyệt | Mentor/PO, Tech Lead |
| Trạng thái | Draft |
| Spec | [openspec/specs/vietword/spec.md](../../../../openspec/specs/vietword/spec.md) |
| Bản tham khảo | WordCraft 0.20.2 (MIT OR Apache-2.0), đọc để học cách làm tại commit `2f964f5`; VietWord không dùng mã của bản này (ADR-0013) |
| Phân tích kỹ thuật | [technical-design.md](tham-khao-wordcraft.md) |

## 1. Tóm tắt

- **Vấn đề:** Sinh viên mất nhiều thời gian định dạng báo cáo cho đúng mẫu, gộp file nhóm thủ công, và gặp lỗi khi chuyển giữa Google Docs và Word. Nhân viên văn phòng phải tự căn văn bản hành chính theo NĐ 30/2020 và xử lý file cũ font .VnTime.
- **Giải pháp:** Trình soạn thảo native, tương thích .docx, có chính tả tiếng Việt, mẫu báo cáo của trường và mẫu văn bản NĐ 30, trích dẫn tự động, lưu đám mây và chia sẻ để góp ý.
- **Persona chính:** P1 Sinh viên (MVP), P4 Văn phòng (Beta), P3 Giảng viên (chấm, góp ý).
- **Phạm vi MVP:** Soạn thảo, styles, mục lục, bảng/hình, đầu-chân trang, chú thích cuối trang, trích dẫn APA/IEEE, theo dõi thay đổi, bình luận, chính tả tiếng Việt, mẫu báo cáo FPT, xuất PDF, lưu đám mây + chia sẻ (cộng tác L0–L1).
- **Chỉ số chính:** % báo cáo môn học trong pilot được soạn bằng VietWord; điểm corpus docx ≥ 95%.

## 2. Persona và JTBD

| Persona | JTBD | Nỗi đau hiện tại | Đang dùng |
|---|---|---|---|
| P1 Sinh viên | Viết báo cáo đồ án 30–80 trang đúng mẫu trường, có mục lục, trích dẫn | Căn lề, đánh số chương, mục lục, danh mục hình làm thủ công; trích dẫn sai chuẩn | Word, Google Docs |
| P1 Sinh viên (nhóm) | 4–5 người cùng viết, trưởng nhóm gộp | Gộp file vỡ định dạng phút chót | Google Docs rồi chép sang Word |
| P3 Giảng viên | Góp ý trực tiếp lên bài, sinh viên sửa theo | Bình luận trong file gửi qua email, khó theo dõi phiên bản | Word track changes |
| P4 Văn phòng | Soạn công văn, quyết định, tờ trình đúng thể thức | Phải nhớ quy định căn lề, font, cỡ chữ; file cũ font TCVN3 | Word + Unikey Toolkit |
| P4 Văn phòng | Gửi giấy mời, thư cho 200 khách từ danh sách Excel | Trộn thư khó dùng; phải gõ số tiền bằng chữ tay | Word mail merge |

## 3. Đối thủ

| Tiêu chí | Microsoft Word | Google Docs | WPS Writer | WordCraft (bản tham khảo) | **VietWord (mục tiêu)** |
|---|---|---|---|---|---|
| Tương thích .docx | Chuẩn | Khá | Khá–tốt | Đang hoàn thiện (~60% sẵn sàng) | ≥ 95% corpus tiếng Việt |
| Cộng tác thời gian thực | Có (OneDrive) | **Tốt nhất** | Có | Không | L0–L1 MVP, L2 Beta, L3 GA |
| Offline | Tốt (desktop) | Hạn chế | Tốt | Tốt | Tốt |
| Chính tả tiếng Việt | Trung bình | Cơ bản | Cơ bản | Chưa có | Tốt, có ngữ cảnh |
| Trích dẫn | Có (APA, MLA…) | Hạn chế | Có | APA, MLA, Chicago, IEEE; crate Zotero | APA, MLA, Chicago, IEEE + kiểu trích dẫn trường VN |
| Mẫu văn bản VN | Không | Không | Ít | Không | NĐ 30 + kiểm tra thể thức; mẫu FPT |
| AI | Copilot (trả phí) | Gemini | WPS AI | Điều khiển qua MCP | Trợ lý tiếng Việt, mô hình trong nước |
| Hiệu năng trên máy yếu | Trung bình | Phụ thuộc trình duyệt | Tốt | **Tốt** (bố cục đoạn có cache) | Tốt |

**Học được:**
- Từ Google Docs: chia sẻ link là cơ chế lan truyền; "Đề xuất sửa" (suggesting mode) dễ hiểu hơn "Track changes" với sinh viên; lịch sử phiên bản đặt tên được.
- Từ Word: ribbon, phím tắt, Navigation pane, Styles; sinh viên đã quen nên giữ nguyên.
- Từ các trình viết học thuật (Overleaf, Typst): mẫu tài liệu là sản phẩm, không phải phụ kiện.

**Tránh:** Đưa quá nhiều tính năng ít dùng lên ribbon; AI tự sinh trích dẫn (dễ bịa nguồn).

## 4. Nền tảng kế thừa

- **Bản tham khảo WordCraft đã làm (VietWord học cách làm, vẫn tự viết):** ribbon, styles, danh sách đa cấp, bảng, hình, shape, text wrap, đầu-chân trang, section, mục lục, chú thích cuối trang, trích dẫn APA/MLA/Chicago/IEEE, chỉ mục, chú thích hình, track changes, bình luận, so sánh tài liệu, trộn thư, hạn chế chỉnh sửa, kiểm tra trợ năng, xuất PDF có chữ chọn được, đọc/ghi docx/odt/rtf/html/md/tex/txt, mở .doc, giao diện tiếng Việt, IME.
- **Cần Việt hóa:** chính tả/ngữ pháp tiếng Việt, chuyển mã TCVN3/VNI, font thay thế tương thích mét, trường đọc số thành chữ cho trộn thư, kiểu trích dẫn theo quy định trường VN, kiểm tra bộ gõ.
- **Xây mới:** đăng nhập, lưu đám mây, chia sẻ, thông báo, presence, trợ lý AI, mẫu NĐ 30 + kiểm tra thể thức, mẫu FPT.
- **Đã kiểm tra (07/12/2026):** trình soạn công thức toán có sẵn (OMML, bố cục OpenType MATH, nhập LaTeX). Chi tiết kỹ thuật từng tính năng ở [technical-design.md](tham-khao-wordcraft.md).

## 5. Feature breakdown

Nguồn: **C** = bản tham khảo đã làm, cách làm đã rõ; **V** = bản tham khảo đã làm nhưng VietWord phải Việt hóa/mở rộng; **M** = bản tham khảo chưa có. Theo ADR-0013 VietWord tự viết mọi tính năng, nên effort dưới đây (tính theo "có sẵn") chờ PIC ước lượng lại (R-01). Effort: S ≤ 3 ngày, M ≤ 2 tuần, L ≤ 1 tháng, XL > 1 tháng (người-ngày ước lượng, PIC hiệu chỉnh).

| ID | Epic | Tính năng | Mô tả | Persona | MoSCoW | Release | Nguồn | Effort |
|---|---|---|---|---|---|---|---|---|
| WRD-F1.1 | E1 Soạn thảo | Soạn và định dạng ký tự | Font, cỡ, đậm/nghiêng/gạch, màu, highlight, Format Painter | P1, P4 | Must | MVP | C | S |
| WRD-F1.2 | E1 | Định dạng đoạn | Căn lề, thụt đầu dòng, giãn dòng, tab, viền, keep with next | P1, P4 | Must | MVP | C | S |
| WRD-F1.3 | E1 | Danh sách | Gạch đầu dòng, đánh số, đa cấp, đánh số chương "Chương 1, 1.1, 1.1.1" | P1 | Must | MVP | V | M |
| WRD-F1.4 | E1 | Tìm và thay thế | Có regex, **tìm không dấu** | P1, P4 | Must | MVP | V | S |
| WRD-F2.1 | E2 Kiểu và mục lục | Styles | Bộ style mặc định tiếng Việt (Tiêu đề 1–4, Nội dung, Chú thích hình) | P1 | Must | MVP | V | S |
| WRD-F2.2 | E2 | Mục lục tự động | Từ Heading, cập nhật một cú bấm, dấu chấm dẫn | P1 | Must | MVP | C | S |
| WRD-F2.3 | E2 | Danh mục hình, danh mục bảng | Từ chú thích hình/bảng | P1 | Must | MVP | C | S |
| WRD-F2.4 | E2 | Navigation pane | Kéo thả để đổi thứ tự chương | P1 | Should | MVP | C | S |
| WRD-F3.1 | E3 Đối tượng | Bảng | Chèn, gộp/tách ô, lặp hàng tiêu đề, bảng qua trang | P1, P4 | Must | MVP | C | M |
| WRD-F3.2 | E3 | Hình ảnh | Chèn, cắt, xoay, bao chữ, nén ảnh | P1 | Must | MVP | C | S |
| WRD-F3.3 | E3 | Hình vẽ, hộp văn bản | Shape, text box, sơ đồ đơn giản | P1 | Should | MVP | C | S |
| WRD-F3.4 | E3 | Công thức toán | Soạn công thức (nhập kiểu LaTeX, lưu OMML) | P1 khối kỹ thuật | Should | Beta | C (bản tham khảo đã có) | S |
| WRD-F3.5 | E3 | Nhúng bảng/biểu đồ từ VietCell | Dán giữ liên kết, cập nhật | P1, P4 | Could | GA | M | L |
| WRD-F4.1 | E4 Bố cục trang | Khổ giấy, hướng, lề | Mặc định A4, lề theo mẫu | P1, P4 | Must | MVP | C | S |
| WRD-F4.2 | E4 | Ngắt trang, ngắt section | Section khác hướng/đầu trang | P1 | Must | MVP | C | S |
| WRD-F4.3 | E4 | Đầu trang, chân trang, số trang | Số La Mã cho phần mở đầu, số Ả Rập từ Chương 1; trang đầu khác | P1 | Must | MVP | C | M |
| WRD-F4.4 | E4 | Cột, watermark, viền trang | | P4 | Could | Beta | C | S |
| WRD-F5.1 | E5 Ngôn ngữ | **Chính tả tiếng Việt** | Gạch chân lỗi, gợi ý, bỏ qua, thêm vào từ điển; nhận lỗi s/x, tr/ch, d/gi/r, l/n, hỏi/ngã | P1, P4 | Must | MVP | M | XL |
| WRD-F5.2 | E5 | Chính tả tiếng Anh | Có sẵn | P1 | Must | MVP | C | S |
| WRD-F5.3 | E5 | Nhận diện ngôn ngữ theo đoạn | Tự đặt ngôn ngữ vi/en cho đoạn để kiểm tra đúng từ điển | P1 | Should | MVP | V | M |
| WRD-F5.4 | E5 | **Chuyển mã TCVN3/VNI → Unicode** | Phát hiện khi mở file, chuyển chữ và đổi font | P4 | Must | Beta | M | M |
| WRD-F5.5 | E5 | Kiểu bỏ dấu cũ/mới | "hoà" ↔ "hòa" cho toàn tài liệu | P4 | Could | Beta | M | S |
| WRD-F5.6 | E5 | Đếm từ | Từ, ký tự, âm tiết, trang | P1 | Must | MVP | V | S |
| WRD-F6.1 | E6 Xem lại | Theo dõi thay đổi | Bật/tắt, chấp nhận/từ chối từng thay đổi hoặc tất cả | P1, P3 | Must | MVP | C | S |
| WRD-F6.2 | E6 | Bình luận và trả lời | Bình luận, trả lời, đánh dấu đã xong, @nhắc tên (khi có cloud) | P1, P3 | Must | MVP | V | M |
| WRD-F6.3 | E6 | So sánh và gộp phiên bản | So sánh hai bản; gộp bản sửa của nhiều thành viên vào một tài liệu (dòng 13 của sheet) | P1, P3 | Should | Beta | C | S |
| WRD-F7.1 | E7 Học thuật | Chú thích cuối trang, cuối tài liệu | | P1 | Must | MVP | C | S |
| WRD-F7.2 | E7 | Trích dẫn và tài liệu tham khảo | APA 7, IEEE (MVP); quản lý nguồn; nhập từ Zotero/BibTeX | P1 | Must | MVP | V | M |
| WRD-F7.3 | E7 | Tham chiếu chéo | "xem Hình 2.3", "Bảng 3.1", cập nhật tự động | P1 | Must | MVP | C | S |
| WRD-F7.4 | E7 | Kiểu trích dẫn của trường VN | Cấu hình được bằng file CSL hoặc tương đương | P1 | Should | Beta | M | M |
| WRD-F8.1 | E8 Trộn thư | Trộn thư từ CSV/xlsx | Thư, giấy mời, phong bì, nhãn | P4 | Should | Beta | C | S |
| WRD-F8.2 | E8 | Trường đọc số thành chữ | Cột dẫn xuất `SoTien_BangChu` thêm vào nguồn dữ liệu lúc trộn, tài liệu dùng `MERGEFIELD` chuẩn để Word không báo lỗi switch lạ (xem ghi chép tham khảo WordCraft §4.8); dùng `vs-text-vi` | P4 | Should | Beta | M | S |
| WRD-F8.3 | E8 | Nguồn dữ liệu từ VietCell trên cloud | | P4 | Could | GA | M | M |
| WRD-F9.1 | E9 Mẫu VN | **Mẫu báo cáo, đồ án của FPT** | Bìa, trang phụ bìa, lời cam đoan, mục lục, chương, tài liệu tham khảo, phụ lục | P1 | Must | MVP | M | M |
| WRD-F9.2 | E9 | **Mẫu văn bản hành chính NĐ 30/2020 + kiểm tra thể thức** | Công văn, quyết định, tờ trình, thông báo, biên bản; kiểm tra lề, font, cỡ chữ, quốc hiệu, tiêu ngữ | P4 | Should | Beta | M | L |
| WRD-F9.3 | E9 | Mẫu CV, đơn từ, thư xin việc tiếng Việt | | P1 | Could | Beta | M | S |
| WRD-F10.1 | E10 Tệp | Mở/lưu .docx (mặc định) | Pass-through phần không hiểu | Tất cả | Must | MVP | C | M (corpus) |
| WRD-F10.2 | E10 | Thay thế font tương thích mét | Times New Roman, Arial, Calibri… | Tất cả | Must | MVP | V | M |
| WRD-F10.3 | E10 | Xuất PDF | Chữ chọn được, bookmark từ heading, liên kết | P1 | Must | MVP | C | S |
| WRD-F10.4 | E10 | Xuất PDF/A | Cho lưu trữ, nộp hồ sơ | P4 | Should | Beta | M | M |
| WRD-F10.5 | E10 | Mở .doc, .odt, .rtf, .md, PDF có chữ | | P4 | Should | MVP | C | S |
| WRD-F10.7 | E10 | In và thiết lập in | Xem trước, khoảng trang, khổ giấy, hai mặt, nhiều trang một tờ | P1, P4 | Must | MVP | C | M |
| WRD-F10.8 | E10 | Tệp gần đây | 10 tệp mở hoặc lưu gần nhất, lưu trên máy | P1, P4 | Should | MVP | M | S |
| WRD-F11.1 | E11 Cloud | Lưu đám mây, mở gần đây, tự đồng bộ | | P1 | Must | MVP | M | L |
| WRD-F11.2 | E11 | Chia sẻ link xem/bình luận/sửa | Phạm vi: người được mời, trong tổ chức, ai có link | P1 | Must | MVP | M | M |
| WRD-F11.3 | E11 | Lịch sử phiên bản | Xem, đặt tên, khôi phục | P1 | Must | MVP | M | M |
| WRD-F11.4 | E11 | Cùng có mặt + khóa theo đoạn (L2) | Thấy ai đang sửa đoạn nào | P1 | Should | Beta | M | L |
| WRD-F11.5 | E11 | Cùng sửa thời gian thực (L3) | | P1 | Should | GA | M | XL |
| WRD-F12.1 | E12 AI | Viết lại theo văn phong | Học thuật, hành chính, ngắn gọn, thân mật | P1, P4 | Should | MVP | M | M |
| WRD-F12.2 | E12 | Tóm tắt, tạo dàn ý | | P1 | Should | MVP | M | S |
| WRD-F12.3 | E12 | Dịch Việt ↔ Anh giữ định dạng | | P1 | Should | Beta | M | M |
| WRD-F12.4 | E12 | Kiểm tra thể thức bằng AI | Giải thích lỗi theo NĐ 30 | P4 | Could | GA | M | M |
| WRD-F12.5 | E12 | Chuyển báo cáo thành slide (gửi sang VietSlide) | | P1 | Could | GA | M | L |
| WRD-F13.1 | E13 Nền tảng | Bản web (WASM) | Mở link chia sẻ trên trình duyệt, sửa được | P1 | Must | MVP | V | L |
| WRD-F14.1 | E14 Agent-ready | ID ổn định cho đoạn, bảng, hình, ghi chú, bình luận | Ghi vào `w14:paraId`, giữ qua Word (AR-02) | P1, P4 | Should | MVP | M | M |
| WRD-F14.2 | E14 | Dàn ý và đọc theo khoảng cho agent | Có giới hạn ký tự và con trỏ đọc tiếp (AR-03) | P1 | Should | MVP | M | S |
| WRD-F14.3 | E14 | Tìm cho agent, không phân biệt dấu | Trả ID khối và đoạn trích (AR-03) | P1 | Should | MVP | V | S |
| WRD-F14.4 | E14 | Công cụ tự mô tả tiếng Việt và tiếng Anh | Schema tham số, hướng dẫn agent dạng tài nguyên MCP (AR-01, AR-08) | P1 | Should | MVP | V | S |
| WRD-F14.5 | E14 | Kiểm tra tài liệu trả về dạng dữ liệu | Tràn lề, tiêu đề nhảy cấp, thiếu chú thích, mục lục cũ, sai mẫu FPT (AR-04) | P1 | Should | Beta | M | M |
| WRD-F14.6 | E14 | Thay đổi của agent là đề xuất, lô nguyên tử, chạy thử | Theo dõi thay đổi bắt buộc cho agent (AR-05) | P1, P4 | Should | MVP | M | M |
| WRD-F14.7 | E14 | Nội dung tài liệu là dữ liệu không tin cậy | Loại chữ ẩn, tách bình luận (AR-07, WRD-SEC-12) | P1 | Should | MVP | M | S |
| WRD-F14.8 | E14 | Nhật ký hoạt động agent, hoàn tác cả phiên | Pane tạm bằng egui (AR-06) | P1 | Should | Beta | M | S |

**Tổng hợp MVP:** 36 tính năng, trong đó 19 có sẵn (C), 8 cần Việt hóa (V), 9 xây mới (M). Phần XL duy nhất của MVP là chính tả tiếng Việt, cần bắt đầu ngay Sprint 0.

## 6. User story trọng điểm

| ID | Story | Requirement trong spec |
|---|---|---|
| US-WRD-01 | Là sinh viên, tôi muốn tạo báo cáo từ mẫu của FPT, để bìa, mục lục, đánh số chương và trang đúng quy định mà không cần căn chỉnh | Mẫu báo cáo FPT (WRD-F9.1) |
| US-WRD-02 | Là sinh viên, tôi muốn được gạch chân lỗi chính tả tiếng Việt khi gõ, để không bị trừ điểm vì lỗi "sử lý", "chuẩn đoán" | Chính tả tiếng Việt (WRD-F5.1) |
| US-WRD-03 | Là sinh viên, tôi muốn chèn trích dẫn APA và tự sinh danh mục tài liệu tham khảo, để không phải định dạng tay | Trích dẫn và tài liệu tham khảo (WRD-F7.2) |
| US-WRD-04 | Là trưởng nhóm, tôi muốn chia sẻ link để cả nhóm bình luận và đề xuất sửa trên cùng bản, để không phải gộp file | Chia sẻ link (WRD-F11.2), Bình luận (WRD-F6.2) |
| US-WRD-05 | Là giảng viên, tôi muốn mở bài sinh viên gửi bằng Word và bình luận, để trả lại bản có góp ý mà Word đọc được | Mở và lưu docx (WRD-F10.1) |
| US-WRD-06 | Là nhân viên hành chính, tôi muốn mở file cũ font .VnTime và chuyển sang Unicode một lần, để sửa tiếp được | Chuyển mã (WRD-F5.4) |
| US-WRD-07 | Là nhân viên hành chính, tôi muốn tạo công văn từ mẫu NĐ 30 và được cảnh báo khi sai thể thức | Mẫu NĐ 30 (WRD-F9.2) |
| US-WRD-08 | Là kế toán, tôi muốn trộn thư có số tiền bằng chữ, để in 200 giấy báo trong 1 phút | Trường đọc số thành chữ (WRD-F8.2) |

## 7. Yêu cầu phi chức năng riêng

Tham chiếu PLT-NFR (máy chuẩn, tiếng Việt, độ tin cậy, bảo mật). Bổ sung:

| Mã | Yêu cầu | Giá trị |
|---|---|---|
| WRD-NFR-01 | Mở docx 50 trang, 20 hình | ≤ 2 giây |
| WRD-NFR-02 | Mở docx 300 trang | ≤ 6 giây |
| WRD-NFR-03 | Độ trễ gõ trong tài liệu 200 trang | p95 ≤ 16 ms |
| WRD-NFR-04 | Kiểm tra chính tả nền cho 100 trang | ≤ 10 giây, không làm chậm gõ |
| WRD-NFR-05 | Xuất PDF 50 trang | ≤ 5 giây |
| WRD-NFR-06 | Số trang của tài liệu trong corpus so với Word | Chênh ≤ 1 trang ở ≥ 90% tài liệu (giáo viên hay kiểm tra số trang) |
| WRD-NFR-07 | Kích thước kết quả một lần gọi công cụ đọc của agent | Mặc định ≤ 8.000 ký tự, trần cứng 32.000 ký tự; dàn ý 300 trang ≤ 500 ms (cần chốt ở Cổng 1) |
| WRD-NFR-08 | Bộ tác vụ agent (20 tác vụ, AR-10) | Chạy bản replay trong mọi CI; bản mô hình thật hằng tuần; tỷ lệ thành công ≥ 85% với mô hình tham chiếu (cần chốt ở Cổng 1) |

## 8. Threat model ngắn

| ID | STRIDE | Kịch bản | Mức | Biện pháp |
|---|---|---|---|---|
| WRD-SEC-01 | I, S | **Remote template injection:** docx khai báo template từ URL ngoài (`attachedTemplate`), khi mở sẽ gửi yêu cầu ra ngoài (lộ IP, rò thông tin xác thực trên Windows) hoặc tải nội dung độc | Cao | Không tự tải template/tài nguyên từ xa; hỏi người dùng; chặn đường dẫn UNC `\\` |
| WRD-SEC-02 | I | Field `INCLUDEPICTURE`/`INCLUDETEXT` trỏ ra Internet để theo dõi người mở (tracking pixel) | Trung bình | Không cập nhật field lấy dữ liệu từ xa khi mở; hiển thị thông báo |
| WRD-SEC-03 | E | Macro VBA, đối tượng OLE, DDE | Trung bình | Không thực thi; giữ nguyên khi lưu (pass-through); cảnh báo có macro |
| WRD-SEC-04 | T | Parser docx: zip bomb, XML sâu, ảnh dị dạng | Cao | Theo PLT-SEC-01; fuzz `vw-docx` |
| WRD-SEC-05 | I | Prompt injection qua **chữ ẩn** (thuộc tính vanish, chữ trắng nền trắng, cỡ 1pt) khi dùng AI tóm tắt/viết lại | Cao | Lớp AI đánh dấu nội dung ẩn; không cho nội dung tài liệu ra lệnh cho AI; xem PLT-SEC-07 |
| WRD-SEC-06 | I | Metadata (tác giả, đường dẫn, bình luận đã xóa, track changes) lộ khi gửi file | Trung bình | "Kiểm tra tài liệu" (Document Inspector) gợi ý trước khi chia sẻ ra ngoài |
| WRD-SEC-07 | I | Link chia sẻ "ai có link" bị lan ra ngoài | Trung bình | Theo PLT-SEC-05 |
| WRD-SEC-08 | I, T | Nguồn dữ liệu trộn thư (`w:connectString`, quan hệ `mailMergeSource`) trỏ tới đường dẫn UNC hoặc file ngoài, tự kết nối khi mở | Trung bình | Không tự kết nối; hỏi người dùng kèm đường dẫn đầy đủ |
| WRD-SEC-09 | I | Từ điển cá nhân đồng bộ lên cloud chứa tên riêng, thông tin nhạy cảm | Thấp | Mã hóa khi truyền và khi lưu; người dùng xem, xóa được; không dùng để huấn luyện |
| WRD-SEC-10 | D | File .VnTime/VNI dị dạng làm treo bộ chuyển mã | Thấp | Giới hạn độ dài run, fuzz, chạy trong `Session::run` để bắt panic |
| WRD-SEC-11 | T, R | Agent sửa tài liệu mà người dùng không nhận ra, hoặc không phân biệt được chữ của người với chữ của agent | Cao | Theo dõi thay đổi bắt buộc cho agent, nhật ký, hoàn tác cả phiên (WRD-F14.6, F14.8) |
| WRD-SEC-12 | I, E | Prompt injection qua chữ ẩn, bình luận, văn bản thay thế của hình khi agent đọc gọn | Cao | Loại chữ ẩn mặc định, gắn nhãn nội dung không tin cậy, tách bình luận (WRD-F14.7) |

## 9. Quyết định kỹ thuật riêng

| Mã | Quyết định đề xuất | Lý do |
|---|---|---|
| WRD-ADR-01 | Chính tả chạy hoàn toàn trên máy (offline) cho tầng âm tiết + từ điển; tầng ngữ cảnh có bản nhỏ chạy trên máy, bản lớn trên cloud là tùy chọn | Trục T3 (offline); riêng tư; WordCraft đã chủ trương "Private: spelling… work offline" |
| WRD-ADR-02 | Công thức toán lưu OMML (chuẩn của docx), cho phép nhập kiểu LaTeX | Tương thích Word; sinh viên kỹ thuật quen LaTeX |
| WRD-ADR-03 | MVP: bảng kiểu trích dẫn dựng sẵn của VietWord (APA 7, IEEE bản Việt Nam, xếp tác giả Việt theo tên). Beta: kiểu CSL qua `hayagriva` (MIT/Apache-2.0) | Dùng field Word chuẩn; CSL cho phép trường tự định nghĩa kiểu. Quy tắc "xếp theo tên" cần khóa sắp xếp mở rộng (ghi chép tham khảo WordCraft §4.7) |

Các quyết định này cần spike và Tech Lead duyệt trước khi chốt.

## 10. Chỉ số

| Chỉ số | Định nghĩa | Mục tiêu pilot |
|---|---|---|
| Tài liệu tạo từ mẫu FPT | % tài liệu mới dùng mẫu FPT | ≥ 40% |
| Tỷ lệ chấp nhận gợi ý chính tả | Số gợi ý được chọn / số lỗi được gạch chân | ≥ 50% (thấp hơn nghĩa là báo lỗi sai nhiều) |
| Báo lỗi sai | Từ đúng bị gạch chân / 1.000 từ | ≤ 3 |
| Điểm corpus docx | Theo PLT-NFR-20 | ≥ 95% |
| Tài liệu có chia sẻ | % tài liệu có ít nhất 1 người được chia sẻ | ≥ 30% |

## 11. Rủi ro

| ID | Rủi ro | K | A | Giảm thiểu | Chủ |
|---|---|---|---|---|---|
| WRD-R1 | Ngắt dòng, ngắt trang khác Word làm lệch số trang, mục lục sai số trang | Cao | Cao | Corpus + WRD-NFR-06; ưu tiên font tương thích mét | LamTHH |
| WRD-R2 | Chính tả tiếng Việt báo lỗi sai nhiều, người dùng tắt luôn | Trung bình | Cao | Bắt đầu với độ chính xác cao (báo ít nhưng đúng), đo tỷ lệ báo sai | LamTHH + BA |
| WRD-R3 | Trình soạn công thức VietWord tự viết không đủ cho sinh viên khối kỹ thuật | Thấp | Trung bình | Bản tham khảo đã có (07/12/2026), học cách làm; kiểm thử 20 công thức điển hình và vòng khứ hồi với Word | LamTHH |
| WRD-R4 | Không có dữ liệu từ điển tiếng Việt license mở đủ tốt | Trung bình | Cao | Khảo sát nguồn (VI-4); cân nhắc tự xây từ văn bản pháp luật công khai | BA |
| WRD-R5 | Mẫu FPT không thống nhất giữa các cơ sở, khoa | Cao | Thấp | Phỏng vấn giảng viên (M2); mẫu có tham số | BA |

## 12. Câu hỏi mở

| # | Câu hỏi | Người trả lời | Hạn |
|---|---|---|---|
| WQ1 | FPT University có quy định chính thức về định dạng báo cáo/đồ án không? Theo khoa hay toàn trường? | Mentor → Phòng đào tạo | Tuần 2 |
| WQ2 | Kiểu trích dẫn bắt buộc (APA 7, IEEE)? | Giảng viên (M2) | Tuần 3 |
| WQ3 | Tỷ lệ báo cáo có công thức toán? | Khảo sát (M1) | Tuần 2 |
| WQ4 | WordCraft có trình soạn công thức chưa? | **Đã trả lời:** có (OMML, OpenType MATH, nhập LaTeX), xem ghi chép tham khảo WordCraft §5.5 | Xong |

## 13. Phân công cho PIC (LamTHH)

| Sprint | Việc | Đầu ra | DoD |
|---|---|---|---|
| S0 (tuần 1–2) | Dựng workspace `vw-*`, viết test trước cho lõi agent-ready (ADR-0013) | Lõi `vs-text-vi`, `vw-doc`, `vw-engine`, `vw-agent` có test | Có danh sách 10 khoảng trống, kết quả corpus 30 file, ma trận bộ gõ |
| S0 | Đọc và góp ý change mẫu `vietword-add-vietnamese-spellcheck` | Bình luận trên PR | ≥ 5 góp ý cụ thể |
| S0 | Khảo sát nguồn dữ liệu chính tả (VI-4) | Bảng nguồn + license | ≥ 3 nguồn, có đánh giá |
| S1 (tuần 3–4) | Spike chính tả tầng âm tiết (SPK-WRD-01) | Prototype `vs-proof-vi` | Nhận đúng ≥ 99% âm tiết hợp lệ trên 10.000 âm tiết mẫu |
| S1 | Viết change `vietword-add-fpt-report-template` | proposal + specs | Qua Cổng 1 |
| S2 (tuần 5–6) | Triển khai mẫu FPT; tích hợp chính tả bản đầu | Bản build nội bộ | Scenario Must đạt |
