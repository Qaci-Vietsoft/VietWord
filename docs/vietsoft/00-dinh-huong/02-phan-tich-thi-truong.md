# 02. Phân tích thị trường và đối thủ
<!-- 
| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-MKT-02 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Phạm vi | Toàn bộ bộ ứng dụng. Phân tích chi tiết từng app nằm trong mục "Đối thủ" của PRD từng app |

> **Cách đọc:** Số liệu có ghi nguồn và ngày. Số liệu không ghi nguồn là nhận định của BA, cần kiểm chứng thêm trước khi đưa vào tài liệu gửi khách hàng. -->

<!-- --- -->

## 1. Bức tranh tổng quát

### 1.1. Các bộ văn phòng (suite) trên thế giới

| Bộ | Mô hình | Điểm mạnh | Điểm yếu | Với sinh viên Việt Nam | Bài học cho VietSoft |
|---|---|---|---|---|---|
| **Microsoft 365** (Word, Excel, PowerPoint, Outlook, OneNote, Loop, Copilot) | Thuê bao; gói giáo dục miễn phí bản web cho trường | Chuẩn de facto về định dạng; tính năng sâu nhất; Copilot tích hợp khắp bộ | Đắt cho SME; nặng; dữ liệu trên cloud nước ngoài; bản desktop cần license | Dùng nhiều nhất cho báo cáo nộp; nhiều máy dùng bản không bản quyền | Tương thích OOXML là điều kiện sống còn. Thói quen ribbon và phím tắt phải giữ |
| **Google Workspace** (Docs, Sheets, Slides, Gmail, Calendar, Gemini) | Freemium; gói Education miễn phí | Cộng tác thời gian thực tốt nhất; chỉ cần trình duyệt; chia sẻ link đơn giản | Tương thích Office ở mức khá; offline hạn chế; phụ thuộc Google | Lựa chọn số 1 cho bài nhóm vì mở link là sửa được | **Cộng tác qua link là lý do sinh viên chọn công cụ**, không phải tính năng định dạng |
| **WPS Office** (Kingsoft) | Miễn phí kèm quảng cáo, bản Pro trả phí | Nhẹ, giao diện giống Office, tương thích khá, có mobile | Quảng cáo; lo ngại về dữ liệu; tính năng cloud phụ thuộc nhà cung cấp nước ngoài | Phổ biến trên máy cấu hình thấp và điện thoại | Có thị trường cho bộ văn phòng nhẹ, giống Office, miễn phí |
| **Zoho Workplace** | Freemium, giá thấp | Bộ đầy đủ (Writer, Sheet, Show, Mail), giá rẻ, quyền riêng tư tốt | Ít người biết ở VN | Ít dùng | Mô hình giá cho SME |
| **Lark Suite** (ByteDance) | Freemium | Chat + Docs + Base + lịch trong một app | Lo ngại dữ liệu; hệ sinh thái riêng | Một số startup dùng | Tích hợp chặt giữa tài liệu, lịch, chat |
| **ONLYOFFICE** | AGPL-3.0 + bản thương mại | OOXML là định dạng gốc, tương thích cao; tự host được | Giao diện web nặng; AGPL hạn chế khi nhúng | Ít dùng trực tiếp | Cách làm "OOXML-native" giảm lỗi chuyển đổi. Không sao chép mã vì AGPL |
| **LibreOffice / Collabora** | MPL-2.0, miễn phí | Mã nguồn mở lâu đời, nhiều tính năng, ODF | Tương thích OOXML còn lỗi; giao diện cũ | Có ở phòng máy một số trường | Bài học: mạnh tính năng mà kém tương thích thì người dùng vẫn bỏ |
| **Proton** (Mail, Drive, Docs, Calendar) | Freemium | Mã hóa đầu cuối, định vị quyền riêng tư | Tính năng soạn thảo đơn giản | Ít dùng | Định vị "riêng tư" bán được cho một phân khúc |
| **Nextcloud Hub** | AGPL, tự host | Tự chủ hạ tầng, đủ app (Files, Talk, Mail, Calendar) | Trải nghiệm không đồng đều | Một số tổ chức dùng | Mô hình on-premise cho tổ chức |

### 1.2. Các nhân tố Việt Nam

| Nhân tố | Sản phẩm liên quan | Ghi chú |
|---|---|---|
| **Cốc Cốc** | Trình duyệt, công cụ tìm kiếm | Trình duyệt nội địa lớn nhất. Theo Statcounter tháng 10/2026: 4,62% mọi nền tảng, 6,08% desktop tại VN; Chrome 68,53% mọi nền tảng, 82,04% desktop. Có gõ tiếng Việt, tải video, từ điển tích hợp |
| **Các nhà cung cấp CA** (VNPT-CA, Viettel-CA, FPT-CA, BKAV-CA…) | Chữ ký số USB token, ký số từ xa | Hệ sinh thái VietPDF bắt buộc phải tích hợp |
| **Phần mềm quản lý văn bản, ERP** (VNPT iOffice, MISA AMIS, Base.vn, 1Office…) | Quy trình văn bản, công việc | Đối tác tích hợp hơn là đối thủ trực tiếp |
| **Zalo** | Chat, chia sẻ file | Kênh trao đổi file chính của người Việt; VietSoft cần chia sẻ link sang Zalo thuận tiện |
| **Các ứng dụng Lịch Vạn Niên** | Âm lịch, ngày lễ | Nhu cầu âm lịch rất lớn nhưng hiện nằm ở app riêng, tách khỏi lịch công việc |
| **Add-in tiếng Việt cho Office** (đọc số, chuyển mã, lịch âm) | Excel, Word | Cho thấy nhu cầu thật mà Microsoft không đáp ứng |

### 1.3. Xu hướng 2025–2026 ảnh hưởng tới VietSoft

| Xu hướng | Biểu hiện | Hàm ý |
|---|---|---|
| **AI tích hợp vào mọi app** | Microsoft Copilot, Google Gemini trong Workspace, Notion AI, Adobe AI Assistant | AI không còn là điểm khác biệt mà là kỳ vọng tối thiểu. Khác biệt nằm ở AI hiểu tiếng Việt và văn phong Việt, chạy trong nước |
| **Trình duyệt AI (agentic browser)** | Perplexity Comet, Dia (The Browser Company), Chrome với Gemini Agent. Theo một số nguồn tin năm 2026, OpenAI đã ngừng bản độc lập của ChatGPT Atlas (cần kiểm chứng) | Thị trường còn biến động, rủi ro bảo mật cao (prompt injection, lấy dữ liệu chéo trang). VietBrowser nên đi chậm và chắc ở phần agent |
| **Ứng dụng điều khiển được bởi agent (agent-native)** | Bộ ArtCraft cho phép điều khiển mọi lệnh qua CLI, kênh JSON và MCP server | VietSoft nên giữ năng lực này: mọi thao tác là một lệnh có ID, để AI và kiểm thử tự động dùng chung |
| **Local-first và chủ quyền dữ liệu** | Obsidian, Anytype, ArtCraft ("Your files, your machine"); luật dữ liệu ở nhiều nước | Phù hợp định vị tự chủ của VietSoft |
| **Khung pháp lý mới tại VN** | Luật BVDLCN 91/2025 (hiệu lực 01/01/2026), Luật AI 134/2025 (hiệu lực 01/3/2026), Luật Công nghiệp công nghệ số 71/2025 (01/01/2026) | Là lợi thế cạnh tranh nếu VietSoft tuân thủ sớm hơn đối thủ nước ngoài. Xem [04-phap-ly-va-tu-chu.md](04-phap-ly-va-tu-chu.md) |
| **Spec-driven development với AI** | OpenSpec 2.0, GitHub Spec Kit, AWS Kiro | Tài liệu BA phải viết ở dạng máy đọc được để AI coding agent dùng làm đầu vào. Xem [../01-quy-trinh/02-huong-dan-openspec.md](../01-quy-trinh/02-huong-dan-openspec.md) |

## 2. Thị trường sinh viên: đối thủ thật sự là gì?

Nhận định quan trọng nhất của tài liệu này: **với sinh viên, đối thủ của VietSoft không phải là giá.** Sinh viên đã có Google Workspace và Microsoft 365 bản web miễn phí qua trường, hoặc dùng bản không bản quyền. Họ sẽ đổi công cụ chỉ khi:

1. **Bạn cùng nhóm dùng được ngay.** Chia sẻ link, mở trên trình duyệt, không cần cài, không cần tạo tài khoản mới (hoặc đăng nhập bằng tài khoản trường).
2. **File của giảng viên mở không vỡ.** Giảng viên vẫn gửi .docx, .pptx.
3. **Có thứ công cụ cũ không có.** Mẫu báo cáo đúng quy định của trường, chính tả tiếng Việt tốt, AI giúp viết và làm slide bằng tiếng Việt, trích dẫn tự động.
4. **Giảng viên hoặc nhà trường yêu cầu.** FPT có lợi thế phân phối mà không đối thủ nào có: đưa VietSoft vào môn học, vào quy trình nộp bài.

**Hệ quả cho ưu tiên MVP:**

| Ưu tiên | Lý do |
|---|---|
| Cộng tác qua link (ít nhất ở mức chia sẻ + bình luận + cùng xem) phải có từ MVP | Không có thì không vào được bài nhóm |
| Bản web (WASM) phải chạy được trên phòng máy và điện thoại | Bạn cùng nhóm không cần cài |
| Bộ corpus tương thích docx/pptx từ tài liệu thật của FPT | |
| Mẫu báo cáo, đồ án, slide của FPT University | Lý do để chọn VietSoft thay vì Google Docs |

## 3. Ma trận khoảng trống Việt Nam

| Nhu cầu | Microsoft 365 | Google Workspace | WPS | VietSoft (mục tiêu) | App |
|---|---|---|---|---|---|
| Chính tả tiếng Việt (lỗi s/x, tr/ch, d/gi/r, l/n, dấu hỏi/ngã) | Có, chất lượng trung bình | Có, cơ bản | Cơ bản | Tốt, có kiểm tra theo ngữ cảnh | Word, Slide, Mail, Notion |
| Mẫu văn bản hành chính theo NĐ 30/2020 | Không có sẵn | Không | Không | Có sẵn, kiểm tra thể thức tự động | Word |
| Đọc số tiền thành chữ tiếng Việt | Cần add-in | Cần script | Không | Hàm có sẵn | Cell, Word (trộn thư) |
| Sắp xếp danh sách theo tên người Việt (tên → họ đệm) | Phải tách cột thủ công | Như Excel | Như Excel | Một lệnh | Cell |
| Thứ tự chữ cái tiếng Việt (a ă â… d đ…) khi sắp xếp | Phụ thuộc cài đặt vùng | Phụ thuộc locale | Không chắc | Mặc định đúng | Cell, Notion, Mail |
| Chuyển mã TCVN3 (.VnTime), VNI sang Unicode | Không (cần Unikey Toolkit) | Không | Không | Có sẵn khi mở file | Word, Cell, PDF |
| Âm lịch, ngày lễ VN, lịch nghỉ chính thức hằng năm | Chỉ hiển thị âm lịch Trung Quốc | Có lịch ngày lễ, âm lịch hạn chế | — | Âm lịch Việt Nam chuẩn (múi giờ +7), sự kiện lặp theo âm lịch, lịch nghỉ cập nhật theo quyết định hằng năm | Calendar |
| Ký số PDF bằng USB token / ký số từ xa của CA VN | Qua plugin của CA | Không | Không | Tích hợp sẵn, hiển thị chữ ký theo NĐ 30/2020 | PDF |
| OCR tài liệu scan tiếng Việt | Có (chất lượng tùy) | Có (Drive) | Có | Tốt với dấu tiếng Việt, chạy được offline | PDF, Notion |
| Tìm kiếm không dấu ra kết quả có dấu | Hạn chế | Tốt | Hạn chế | Tốt ở mọi app | Tất cả |
| Nhận diện dữ liệu cá nhân VN (CCCD, MST, BHXH, SĐT, biển số) trước khi gửi AI | Không chuyên cho VN | Không | Không | PII Shield chuyên cho VN | AI dùng chung |
| Font tương thích mét với Times New Roman cho văn bản hành chính | Có TNR | Có TNR | Có | Font thay thế tương thích mét, hỗ trợ đủ dấu | Word, PDF |

## 4. Đối thủ và nguồn tham khảo theo từng nhóm app

Bảng tóm tắt. Phân tích sâu nằm trong PRD từng app.

| App | Đối thủ thương mại chính | Startup / sản phẩm mới đáng học | Mã nguồn mở tham khảo (license) |
|---|---|---|---|
| VietWord | Word, Google Docs, WPS Writer | Craft, iA Writer, Typst app, Overleaf | **WordCraft (MIT/Apache-2.0)**, Typst (Apache-2.0), LibreOffice Writer (MPL-2.0), ONLYOFFICE (AGPL-3.0, chỉ tham khảo hành vi) |
| VietCell | Excel, Google Sheets, WPS Spreadsheet | Quadratic, Rows, Grist, Equals | **GridCraft (MIT/Apache-2.0)**, IronCalc (Apache-2.0), Univer (Apache-2.0) |
| VietSlide | PowerPoint, Google Slides, Canva | Gamma, Pitch, Tome, Beautiful.ai | **DeckCraft (MIT/Apache-2.0)**, reveal.js, Slidev, Marp |
| VietPDF | Acrobat, Foxit, Smallpdf/iLovePDF | PDF.ai, ChatPDF (hỏi đáp PDF) | **PdfCraft (MIT/Apache-2.0)**, PDF.js (Apache-2.0), Stirling-PDF (kiểm tra license), VietOCR (Apache-2.0) |
| VietBrowser | Chrome, Edge, Safari, Cốc Cốc | Comet, Dia, Arc, Zen | Chromium (BSD-3), Brave (MPL-2.0), adblock-rust (MPL-2.0), Zen (MPL-2.0); theo dõi Servo (MPL-2.0), Ladybird (BSD-2) |
| VietMail | Gmail, Outlook | Superhuman, Spark, Hey, Shortwave | **Stalwart (AGPL-3.0 / SELv2)**, Thunderbird Android (Apache-2.0), Sequoia-PGP |
| VietCalendar | Google Calendar, Outlook | Notion Calendar, Fantastical, Cal.com, Reclaim, Motion | Stalwart (CalDAV, JMAP Calendars), Cal.com bản cộng đồng (kiểm tra license hiện tại), Radicale |
| VietNotion | Notion, Confluence, Microsoft Loop | Obsidian, Craft, Anytype, AFFiNE | Loro (MIT), Yjs (kiểm tra license), Automerge (MIT), AppFlowy (AGPL-3.0, chỉ tham khảo), Tantivy (MIT), Qdrant (Apache-2.0) |

> **Quy tắc license (bắt buộc):** Mã MIT/Apache-2.0/BSD được dùng và sửa. MPL-2.0 được dùng, phải công bố lại file đã sửa. AGPL/GPL chỉ được **tham khảo hành vi và kiến trúc**, không chép mã vào client, trừ khi Tech Lead và pháp chế đã duyệt. Chi tiết ở [../01-quy-trinh/03-reverse-engineering-hop-phap.md](../01-quy-trinh/03-reverse-engineering-hop-phap.md).

## 5. SWOT của VietSoft

| | Tích cực | Tiêu cực |
|---|---|---|
| **Nội tại** | **Điểm mạnh**<br>- Kênh phân phối sẵn: hàng chục nghìn sinh viên, giảng viên FPT<br>- Có nền mã nguồn mở chất lượng (ArtCraft) để tăng tốc<br>- Hạ tầng cloud và AI trong nước của FPT<br>- Hiểu nhu cầu, quy chuẩn Việt Nam | **Điểm yếu**<br>- Đội ngũ chủ yếu là thực tập sinh và kỹ sư trẻ<br>- Chưa có thương hiệu trong mảng văn phòng<br>- Phụ thuộc tốc độ phát triển của upstream ArtCraft<br>- 8 app cùng lúc dễ dàn trải |
| **Bên ngoài** | **Cơ hội**<br>- Luật BVDLCN, Luật AI tạo nhu cầu phần mềm tuân thủ trong nước<br>- Chủ trương chuyển đổi số, ưu tiên sản phẩm Make in Vietnam<br>- SME muốn giảm chi phí license<br>- AI làm giảm chi phí phát triển phần mềm | **Thách thức**<br>- Microsoft, Google miễn phí cho giáo dục<br>- Thói quen người dùng rất khó đổi<br>- Tương thích OOXML là cuộc đua không có đích<br>- Rủi ro bảo mật khi vận hành trình duyệt và mail server |

## 6. Định vị

> Với **sinh viên và người làm văn phòng Việt Nam**, những người cần làm việc nhóm nhanh và đúng chuẩn Việt Nam, **VietSoft** là **bộ phần mềm văn phòng tự chủ** giúp **soạn thảo, tính toán, trình chiếu và cộng tác bằng tiếng Việt một cách tự nhiên**. Khác với **Microsoft 365 và Google Workspace**, VietSoft **hiểu quy chuẩn Việt Nam (NĐ 30, âm lịch, chữ ký số, chính tả), chạy được offline và giữ dữ liệu ở Việt Nam.**

**Ba trụ khác biệt:**

1. **Hiểu Việt Nam:** Các tiện ích Việt hóa có sẵn, không cần add-in.
2. **Dữ liệu ở Việt Nam:** Tuân thủ luật trong nước, cài on-premise được.
3. **Nhanh và nhẹ:** Native Rust, chạy tốt trên máy sinh viên, offline.

## 7. Giả thuyết mô hình kinh doanh (cần kiểm chứng)

| Gói | Đối tượng | Giả thuyết |
|---|---|---|
| Education | Sinh viên, giảng viên các trường đối tác | Miễn phí, trường trả phí quản trị hoặc FPT tài trợ |
| Personal | Cá nhân | Miễn phí bản cơ bản; Pro trả phí cho AI nâng cao và dung lượng lưu trữ |
| Business | SME | Tính theo người dùng/tháng, thấp hơn Microsoft 365 Business |
| Government / On-prem | Cơ quan, doanh nghiệp lớn | License + hỗ trợ triển khai on-premise |

## 8. Việc cần làm tiếp (giao cho từng PIC)

| # | Việc | Người làm | Đầu ra | Hạn |
|---|---|---|---|---|
| M1 | Khảo sát 30 sinh viên về công cụ đang dùng cho bài nhóm (Google Form + 5 phỏng vấn sâu) | BA + 2 PIC tình nguyện | Báo cáo khảo sát, cập nhật persona P1 | Tuần 2 |
| M2 | Phỏng vấn 5 giảng viên về định dạng file nhận/gửi và yêu cầu trình bày báo cáo | BA | Danh sách mẫu biểu, yêu cầu định dạng | Tuần 3 |
| M3 | Thu thập corpus 200 file docx/xlsx/pptx thật (đã ẩn danh) từ môn học | Mỗi PIC Word/Cell/Slide | Corpus + bảng phân loại | Tuần 3 |
| M4 | Teardown 1 đối thủ chính/app theo mẫu [competitive teardown](../01-quy-trinh/templates/competitive-teardown-template.md) | Mỗi PIC | 1 file teardown/app | Tuần 2 |
| M5 | Kiểm chứng số liệu thị phần, giá đối thủ với nguồn gốc | BA | Cập nhật tài liệu này | Tuần 2 |

## Nguồn

- Statcounter, thị phần trình duyệt tại Việt Nam: https://gs.statcounter.com/browser-market-share/desktop/viet-nam (truy cập 12/2026)
- Trang ArtCraft: https://getartcraft.com/apps (truy cập 07/12/2026)
- README OpenSpec: https://github.com/Fission-AI/OpenSpec (truy cập 07/12/2026)
- Thông tin license lấy từ GitHub API của từng repo, ngày 07/12/2026
- Các văn bản pháp luật: xem nguồn trong [04-phap-ly-va-tu-chu.md](04-phap-ly-va-tu-chu.md)
