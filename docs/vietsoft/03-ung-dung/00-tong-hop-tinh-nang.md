# Tổng hợp tính năng 7 app (bản gọn, theo hướng desktop-first)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-FEAT-00 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Nguồn | PRD từng app (đã đọc lại 07/12/2026); quyết định desktop-first ở [ADR-0011](../02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md) |

Viết theo đúng hai cột "Tính năng, Mô tả" của sheet phân công, thêm hai cột phân tích:

- **Phân tích:** có sẵn gì, phải làm thêm gì, chỗ nào khó.
- **Desktop-first:** cột này cho biết tính năng chạy ở đâu.
  - **Trên máy:** chạy hoàn toàn trên máy, không cần mạng.
  - **Server ngoài:** dùng máy chủ có sẵn (Gmail, máy chủ của trường, nhà cung cấp AI).
  - **Server VS:** cần máy chủ VietSoft.
  - **Để sau:** dời khỏi MVP.

VietWord đã có bản chi tiết riêng: [technical-design.md](vietword/tham-khao-wordcraft.md).

Từ viết tắt: C = upstream có sẵn, V = Việt hóa hoặc mở rộng, M = làm mới, ⚠ = lỗi PIC phát hiện trong upstream.

---

## 1. VietCell (HuyNV99, nền GridCraft)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Nhập liệu, định dạng ô | Nhập, fill, gộp ô, viền, nhiều trang tính; số kiểu Việt `1.234.567,89`, ngày `dd/mm/yyyy`, ký hiệu `₫` | C cho phần nhập liệu. V cho định dạng vi-VN. Dấu phân cách đối số `;` dùng lại cơ chế đã có cho tiếng Tây Ban Nha | Trên máy |
| Công thức, hàm | 505+ hàm, mảng động, LAMBDA; gợi ý hàm bằng tiếng Việt; `VNWORDS` đọc số thành chữ | C phần lõi.<br>⚠ Công thức lồng khoảng 4.000 tầng làm tràn stack và sập app; phải đổi cách duyệt AST sang stack tường minh.<br>Khó nhất là chứng minh ≥ 98% kết quả khớp Excel, việc này cần bộ file thật | Trên máy |
| Sắp xếp, lọc | Nhiều cấp, theo màu; thứ tự chữ cái Việt; sắp danh sách theo **tên** người Việt; tách họ, đệm, tên | V. Dùng chung `vs-text-vi`.<br>⚠ Khóa sắp xếp ép số về i64 nên không phân biệt chênh lệch < 1e-6, phải sửa | Trên máy |
| Biểu đồ | 17 loại; trục thủ công, error bar cho bài thống kê | C. Phần V/M để Beta. Dán sang VietWord/VietSlide mà vẫn sửa được dữ liệu cũng để Beta | Trên máy |
| Định dạng có điều kiện, kiểm tra dữ liệu | Thang màu, icon, trùng lặp; danh sách chọn tìm không dấu | C, phần tìm không dấu đã có.<br>⚠ Xóa dòng đầu vùng làm quy tắc đọc sai ô mà không báo lỗi | Trên máy |
| Pivot | 4 vùng, nhóm ngày, % và lũy kế | C. Thêm giải thích "calculated field tính trên tổng nhóm" vì kết quả dễ gây bất ngờ | Trên máy |
| Mở/lưu tệp | xlsx mặc định, xls, ods; CSV chọn bảng mã (UTF-8, Windows-1258, TCVN3, VNI); xuất CSV an toàn | C phần xlsx.<br>Phần CSV là M: hiện CSV dạng Windows-1258/TCVN3 mở ra thành chữ rác.<br>Xuất CSV phải thoát ô bắt đầu bằng `= + - @` để chống chèn công thức | Trên máy |
| Mẫu Việt Nam | Bảng điểm, danh sách lớp, xếp loại; bảng lương, chấm công (Beta) | M. Mức thuế và bảo hiểm để trong bảng tham số, không viết cứng vào mã | Trên máy |
| Chia sẻ, cộng tác | Bình luận trên ô; chia sẻ link; về sau thêm khóa vùng (L2) và cùng sửa (L3) | Bình luận lưu trong file xlsx nên gửi file là đủ. Link cần lưu trữ và quyền ở máy chủ | File: Trên máy. Link: Server VS. L2/L3: Để sau |
| AI | Tạo công thức từ câu tiếng Việt; giải thích công thức | M. Model nhỏ chạy trên máy làm được vì đầu ra ngắn và kiểm tra được bằng cách chạy thử công thức | Mô hình người dùng chọn ([AI](../02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md)) |

## 2. VietSlide (LongTG, nền DeckCraft)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Slide, master, theme | Thêm, sắp xếp slide, section; theme có font đủ dấu | C (11 layout, 8 theme). V: kiểm tra font mặc định đủ 134 chữ có dấu, tránh vỡ dấu khi trình chiếu | Trên máy |
| Mẫu FPT | Bảo vệ đồ án, thuyết trình môn học, báo cáo tuần | M. Việc thiết kế nhiều hơn việc code | Trên máy |
| Đối tượng | Chữ, ảnh, hình, bảng, biểu đồ, SmartArt, alt text | C phần lớn. SmartArt và dán biểu đồ từ VietCell để Beta | Trên máy |
| Trình chiếu | Toàn màn hình, presenter view, bút, laser, diễn tập | C. Điều khiển bằng điện thoại (Beta): app desktop mở một trang nhỏ trong mạng Wi-Fi, điện thoại quét QR là điều khiển được, không cần cloud | Trên máy (LAN) |
| Hiệu ứng | Chuyển cảnh, kể cả Morph; hoạt ảnh vào/nhấn/ra | C | Trên máy |
| Video, âm thanh | Chèn, cắt, tự phát; video không đọc được thì hiện khung giữ chỗ, không sập | C qua `craft-video`. **Không thêm ffmpeg** để tránh ràng buộc LGPL/GPL. Bản quyền codec H.264/HEVC cần pháp chế xem ⚖️ | Trên máy |
| Tệp | pptx mặc định, ppt, odp; xuất PDF, ảnh; nhúng font | C. Nhúng font chỉ khi license của font cho phép | Trên máy |
| Làm việc nhóm | Bình luận; giao slide cho thành viên; khóa theo slide (L2) | Thay thế tạm cho L2 khi chưa có server: mỗi người làm một file, sau đó "chèn slide từ file khác" để gộp (C hay M: cần kiểm chứng trong DeckCraft). L2 cần máy chủ presence | Bình luận, gộp file: Trên máy. L2: Server VS, đề xuất Beta |
| AI | Tạo bài từ dàn ý tiếng Việt; tạo slide từ báo cáo VietWord; viết ghi chú thuyết trình | M. Cần mô hình trả kết quả có cấu trúc (danh sách slide, bố cục). Model nhỏ trên máy làm được dàn ý, bố cục đẹp cần model lớn hơn | Mô hình người dùng chọn |

## 3. VietPDF (trinm94, nền PdfCraft)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Xem, tìm | Mở nhanh PDF 1.000 trang; tìm không dấu; chế độ đọc, chế độ tối | C. V cho tìm không dấu, dùng chung `vs-text-vi` | Trên máy |
| Chú thích | Tô sáng, ghi chú, vẽ, hộp chữ có dấu; hiển thị đúng ở Acrobat, Foxit | C. Lưu theo chuẩn PDF, nên gửi file qua lại là góp ý được, không cần server | Trên máy |
| Tổ chức trang | Gộp, tách, xoay, xóa; nén theo mục tiêu ("dưới 10 MB" để nộp LMS); ảnh/Word → PDF | C phần thao tác trang. V phần nén theo mục tiêu | Trên máy |
| Form | Điền AcroForm, Fill & Sign bằng ảnh chữ ký | C. JavaScript trong PDF từ nguồn ngoài tắt mặc định | Trên máy |
| Ký số | Ký bằng USB token (PKCS#11) của CA Việt Nam; ký từ xa; xác thực chữ ký; PAdES B-LT | Beta. **Desktop-first là lợi thế** vì USB token gần như chỉ dùng được trên app desktop.<br>Rủi ro: driver token của một số CA chỉ có cho Windows, macOS cần kiểm chứng | Trên máy (token); ký từ xa: Server ngoài (CA) |
| OCR | OCR tiếng Việt offline, tạo lớp chữ ẩn tìm được | Beta, M. Phải kiểm tra license của mô hình OCR | Trên máy |
| Bảo mật | Mật khẩu, quyền in; che thông tin thật (xóa cả nội dung bên dưới); gợi ý che CCCD, SĐT | C phần mật khẩu. V phần che thông tin: dùng lớp regex của PII Shield chạy ngay trên máy | Trên máy |
| AI | Tóm tắt; hỏi đáp có dẫn số trang; so sánh hai bản hợp đồng (GA) | M. PDF dài thì nhiều token: chỉ gửi những trang liên quan (tìm trước trên máy rồi mới hỏi) | Mô hình người dùng chọn |
| Chia sẻ | Lưu cloud, bình luận chung, quy trình ký nhiều người | Gửi file đã đủ cho góp ý. Quy trình ký nhiều người cần server, để GA | File: Trên máy. Quy trình ký: Để sau |

## 4. VietBrowser (phucttm2, KhoaHLD, nền Chromium)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Duyệt web, tab | Trang hiện đại, nhóm tab, tab dọc, ngủ tab | C | Trên máy |
| Gõ tiếng Việt thanh địa chỉ | Gõ Telex/VNI không bị gợi ý tự hoàn thành "ăn" mất dấu | V. Lỗi kinh điển của trình duyệt với bộ gõ; phải test đủ ma trận bộ gõ trên Windows và macOS | Trên máy |
| Dữ liệu duyệt web | Dấu trang, lịch sử (tìm không dấu), mật khẩu, passkey; nhập từ Chrome, Edge, Cốc Cốc | C/P | Trên máy |
| Đồng bộ giữa các máy | Dấu trang, tab, mật khẩu, mã hóa đầu cuối | M, XL. Google đã chặn trình duyệt bên thứ ba dùng Chrome Sync nên phải tự làm máy chủ. Desktop-first không làm việc này dễ đi | Server VS |
| Chặn quảng cáo, chống lừa đảo | adblock-rust, bộ lọc Việt Nam; cảnh báo trang lừa đảo | P/M. Google Safe Browsing chỉ miễn phí cho mục đích phi thương mại; dùng thương mại phải trả phí Web Risk hoặc tự làm danh sách | Danh sách tải về máy |
| Cập nhật bản vá | Vá lỗi Critical ≤ 72 giờ sau Chrome | Việc vận hành nặng nhất. Hỗ trợ cả macOS nghĩa là **hai dây chuyền build**, mỗi dây chuyền phải ký mã (và notarize với macOS) | Server cập nhật (Store của viện?) |
| Tiện ích, DevTools, PWA | Cài từ Chrome Web Store; DevTools; cài trang thành app | C. Điều khoản Chrome Web Store cần pháp chế đọc ⚖️ | Trên máy |
| Trợ lý AI | Tóm tắt trang, hỏi đáp; agent tự thao tác (thử nghiệm) | M. Đây là app có **rủi ro prompt injection cao nhất**: trang web có thể giấu lệnh cho AI. Agent phải hỏi lại trước mọi hành động nhạy cảm. Có thể đón đầu chuẩn WebMCP ([AI-native §2](../00-dinh-huong/05-ai-native-va-agent-ready.md#2-xu-hướng-agent-ready-trên-web)) | Mô hình người dùng chọn |
| Tích hợp Store | Đăng nhập VietSoft, mở app con, SSO | Phụ thuộc Store của viện là trang web hay app cài đặt (câu hỏi Q1). Nếu Store là app riêng thì mục này thu hẹp đáng kể | Chờ Q1 |

## 5. VietMail (TinPT19, xây mới)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Đọc, soạn thư | Hộp thư đến, hội thoại, trả lời, chuyển tiếp; tệp lớn thành link | M.<br>**Chỗ khó ẩn:** egui không có bộ hiển thị HTML, mà thư HTML là phần lớn thư nhận được. Cần spike chọn cách hiển thị an toàn (làm sạch, không chạy script, chặn ảnh từ xa) | Trên máy + Server ngoài |
| Nhiều tài khoản | Gmail, Outlook (OAuth2 + IMAP/SMTP), mail trường, tài khoản VietSoft | M, L.<br>Gmail: xác minh OAuth của Google cho quyền đọc thư mất nhiều tuần, có thể phải đánh giá bảo mật bên ngoài.<br>Outlook cần đăng ký ứng dụng với Microsoft | Server ngoài |
| Tìm kiếm | Tìm không dấu, `from:`, `has:attachment` | M. Chỉ mục đặt trên máy (Tantivy), nên tìm được cả khi mất mạng | Trên máy |
| Nhãn, bộ lọc | Nhãn, thư mục, lọc tự động | Tài khoản VietSoft: lọc ở máy chủ (Sieve). Gmail: ánh xạ nhãn qua IMAP | Server ngoài |
| Hẹn giờ gửi, hoàn tác gửi | Hẹn 8 giờ sáng thứ Hai; hoàn tác trong 5–30 giây | Lưu ý desktop-first: với Gmail/mail trường qua IMAP, **chỉ gửi được khi máy đang mở app**. Muốn gửi lúc máy tắt thì phải có máy chủ VietSoft giữ thư | Trên máy (khi app mở) / Server VS |
| Mẫu thư sinh viên | Xin nghỉ, hỏi điểm, xin xác nhận, xưng hô đúng | M, việc nội dung là chính | Trên máy |
| An toàn | Cảnh báo giả mạo, tên miền na ná, SPF/DKIM/DMARC; tệp nguy hiểm; báo cáo một nút | M, L. Phần lớn đọc từ tiêu đề thư nên làm được trên máy; danh sách lừa đảo tải về | Trên máy |
| Mã hóa | S/MIME (gồm chứng thư CA Việt Nam), OpenPGP | Beta | Trên máy |
| Tích hợp | Lời mời họp hiện lên VietCalendar; mở tệp bằng VietWord/VietPDF | Desktop làm việc này tự nhiên: liên kết loại tệp và deep link giữa các app | Trên máy |
| AI | Tóm tắt chuỗi thư; viết lại theo giọng, theo người nhận | Beta. Thư đến có thể chứa lệnh giấu cho AI, nên AI **không được tự gửi thư** khi người dùng chưa xác nhận | Mô hình người dùng chọn |

## 6. VietCalendar (HuyVD31, xây mới)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Lịch cơ bản | Ngày, tuần, tháng; sự kiện lặp; nhắc; múi giờ | M. Lưu được lịch trên máy, đồng bộ qua CalDAV khi có tài khoản | Trên máy + Server ngoài |
| Âm lịch | Hiện ngày âm, can chi; lặp theo ngày âm (giỗ, rằm) có quy tắc tháng thiếu, tháng nhuận | M. RRULE không biểu diễn được lịch âm Việt Nam (lệch với lịch Trung Quốc ở một số năm), nên phải có định dạng riêng và khai triển thành ngày dương khi xuất | Trên máy |
| Ngày lễ, nghỉ bù | Lấy từ nguồn dữ liệu có chữ ký số | Nghỉ bù do Chính phủ quyết định từng năm, không tính ra bằng thuật toán được; chỉ cần tải về một tệp nhỏ | Tải về máy |
| Lời mời họp | Mời, trả lời tham dự (iTIP/iMIP, `.ics`) | Gửi lời mời qua email là chạy được với **bất kỳ** máy chủ thư nào. Link phản hồi riêng cho từng người mới cần server | Server ngoài; link riêng: Server VS |
| Rảnh bận, đặt phòng | Tìm giờ chung, đặt phòng họp, chặn trùng | Beta. Bắt buộc có máy chủ quyết định duy nhất, kể cả khi đặt đồng thời và đặt lặp lại | Server VS, Beta |
| Trang đặt lịch hẹn | Trang công khai cho khách chọn giờ; giờ tiếp sinh viên theo nhóm | Beta. Đây là trang web chứ không phải app desktop | Server VS, Beta |
| Danh bạ | Danh bạ cá nhân; danh bạ tổ chức; sắp theo tên Việt | Cá nhân: M, lưu trên máy. Danh bạ tổ chức lấy từ F-Eco/CardDAV | Trên máy + Server |
| Nhập lịch | `.ics` từ Google/Outlook; feed URL; lịch học, lịch thi (chờ phòng đào tạo) | M. Google Calendar có CalDAV; Outlook cần Microsoft Graph | Server ngoài |
| AI | Tạo sự kiện bằng câu tiếng Việt; tìm giờ cho nhóm | Tạo sự kiện chỉ là trích xuất có cấu trúc: model nhỏ trên máy làm được, nên ưu tiên chạy local | Trên máy (local model) |

## 7. VietNotion (anhpt140, xây mới)

| Tính năng | Mô tả | Phân tích | Desktop-first |
|---|---|---|---|
| Trang, khối | Trang lồng nhau; khối văn bản, tiêu đề, việc cần làm, mã, công thức; lệnh `/`, kéo thả | M.<br>**Chỗ khó ẩn:** egui không có sẵn trình soạn thảo khối, phải tự viết (con trỏ, chọn vùng, IME tiếng Việt, undo). Có thể lớn hơn mức L đã ước | Trên máy |
| Cơ sở dữ liệu | Bảng có kiểu cột; xem dạng bảng, Kanban; lọc, sắp xếp tiếng Việt | M, L. Quan hệ, rollup, tự động hóa để Beta | Trên máy |
| Cộng tác thời gian thực | Nhiều người cùng sửa, thấy con trỏ (L3, Loro) | Dữ liệu nằm trên máy (local-first) và đồng bộ khi có mạng. Vẫn cần **máy chủ chuyển tiếp** để hai máy gặp nhau. Desktop hay web thì phần này như nhau | Server VS |
| Phân quyền | Không gian nhóm; quyền xem, bình luận, sửa theo trang, kế thừa | Máy chủ chỉ gửi cho từng máy những trang người đó có quyền. Cần thiết kế cùng Loro, không làm sau được | Server VS |
| Tìm kiếm | Toàn văn không dấu (BM25 + bigram âm tiết); vector, đồ thị (Beta) | M. BM25 chạy trên máy; vector có thể chạy ở máy chủ hoặc dùng model nhúng nhỏ | Trên máy (BM25) |
| Nhập, xuất | Nhập Notion, Word, Markdown, CSV; xuất PDF, Markdown, HTML | M | Trên máy |
| Xuất bản web | Đưa một trang ra web công khai, kiểm tra PII trước | Beta. Cần nơi lưu trữ trang tĩnh | Server VS, Beta |
| AI | Viết, tóm tắt, dịch; hỏi đáp trên toàn không gian, có dẫn nguồn | Hỏi đáp: tìm trên máy trước rồi chỉ gửi đoạn liên quan cho model, nên vừa tiết kiệm token vừa ít lộ dữ liệu | Mô hình người dùng chọn |
| API | API, webhook | Beta. Nếu làm cổng MCP ([AI-native](../00-dinh-huong/05-ai-native-va-agent-ready.md)) thì đã có một nửa API | Trên máy (MCP) / Server VS (webhook) |

---

## 8. Nhìn chung cả bộ

| Nhận xét | Hệ quả |
|---|---|
| Bản ArtCraft tương ứng với 4 app văn phòng đã có phần lớn tính năng soạn thảo (Cell, Slide, PDF fork; Word chỉ tham khảo và tự viết lại theo ADR-0013): WordCraft tự đo phủ 97,7% danh mục tính năng; số liệu của 3 app còn lại có trong báo cáo đánh giá A1–A5 ở Sprint 0. Việc chính là Việt hóa, kiểm thử tương thích và sửa các lỗi ⚠ | Desktop-first rất hợp: các app này vốn là app desktop, chạy trọn vẹn không cần server |
| 3 app xây mới (Mail, Calendar, Notion) có chỗ khó ẩn trong egui: hiển thị HTML (Mail) và trình soạn thảo khối (Notion) | Cần spike sớm ở Sprint 1; khả năng phải ước lượng lại |
| Mail và Calendar luôn cần máy chủ, nhưng phần lớn có thể là **máy chủ có sẵn** (Gmail, mail trường, CalDAV) | MVP không bắt buộc phải có Stalwart nếu chấp nhận vài giới hạn như hẹn giờ gửi chỉ chạy khi app đang mở |
| Các mục "Bản web (WASM)" trong PRD (CEL-F11.1, SLD-F9.1, PDF-F11.1, bản web của NTN-F6.2) | Dời sang GA theo [ADR-0011](../02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md) |
| Chia sẻ và cộng tác | Xem [Desktop-first và chia sẻ](../02-nen-tang-chung/04-desktop-first-va-chia-se.md) |
| AI ở mọi app | Xem [Kết nối mô hình AI](../02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md) và [AI-native, agent-ready](../00-dinh-huong/05-ai-native-va-agent-ready.md) |
