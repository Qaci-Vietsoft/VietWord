# Đối chiếu menu Microsoft và Google với 8 app VietSoft

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-FEAT-01 |
| Phiên bản | 0.1 |
| Ngày | 08/12/2026 |
| Người viết | BA |
| Dùng để | PIC rà xem app mình còn thiếu nút nào so với Word/Excel/PowerPoint và Google Docs/Sheets/Slides; bổ sung dòng vào sheet phân công |
| Liên quan | [Tổng hợp tính năng](00-tong-hop-tinh-nang.md), [Desktop-first và chia sẻ](../02-nen-tang-chung/04-desktop-first-va-chia-se.md), [Trợ lý AI](../02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md), [Agent-ready](../00-dinh-huong/05-ai-native-va-agent-ready.md) |

> **Cách đọc.** Mỗi app là một bảng, đi theo từng tab menu: tab ribbon của Microsoft 365 bản desktop, menu của Google Workspace bản web. Danh sách do BA lập theo giao diện thường gặp. Tên nút có thể khác giữa các phiên bản và **chưa liệt kê hết từng lệnh nhỏ**. PIC mở bản hiện hành để kiểm lại khi rà app của mình.

**Mã nguồn:**

| Mã | Nghĩa |
|---|---|
| **C** | Upstream (ArtCraft, Chromium) có sẵn, đã kiểm trong tài liệu |
| **C?** | Có trong danh mục tự đánh giá của upstream, chưa kiểm thử riêng: đưa vào buổi đánh giá A1–A5 |
| **V** | Có sẵn nhưng phải Việt hóa hoặc mở rộng |
| **M** | Làm mới |
| **Không** | Không làm, kèm lý do |

**Đợt:** MVP, Beta, GA, hoặc "—" nếu không làm.

---

## 0. Các ý xuyên suốt (áp dụng cho mọi bảng)

| Ở Microsoft/Google | Ở VietSoft | Vì sao |
|---|---|---|
| **Copilot** (Microsoft), **Gemini** "Help me write/organize/visualize" (Google) | **Plug-in AI**: người dùng tự đưa API key (Claude, OpenAI, Gemini…), dùng mô hình trên máy (Ollama, LM Studio), dùng gói Claude của chính họ qua Claude Code đã cài trên máy, hoặc để Claude Desktop/Cursor điều khiển qua MCP | [ADR-0012](../02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md), quyết định 9. App không có nút "Đăng nhập bằng Claude" của riêng mình: việc đăng nhập do Claude Code làm |
| **Add-ins** (Microsoft), **Extensions › Add-ons, Apps Script** (Google) | Cổng MCP cho agent; gói tác vụ AI chỉ chứa chữ; macro ghi lại bằng chuỗi lệnh (VietCell) | Không cho chạy mã bên thứ ba ở MVP (rủi ro bảo mật) |
| **Share**, **Copy link**, cùng sửa thời gian thực | Bậc chia sẻ S0 (gửi file) và S1 (bình luận, track changes trong file): MVP. S3 (link VietSoft mở app hoặc bản xem trước): Beta. Cùng sửa: GA (riêng VietNotion có từ MVP) | [Desktop-first và chia sẻ](../02-nen-tang-chung/04-desktop-first-va-chia-se.md) |
| **Version history** | Trên máy: lưu tự động và các bản chụp, khôi phục được (MVP). Trên cloud: theo S3 (Beta) | Desktop không có server vẫn cần lịch sử |
| **Make available offline** (Google) | Không cần: app desktop vốn chạy offline | Lợi thế desktop |
| **Dictate**, **Voice typing** | Dùng bộ nhận giọng nói của hệ điều hành trước (Windows, macOS có tiếng Việt: cần kiểm chứng chất lượng), Beta | Tự làm nhận giọng nói tiếng Việt là dự án riêng |
| **Read Aloud**, **Immersive Reader** | Giọng đọc tiếng Việt có sẵn của Windows/macOS, Beta | Như trên |
| **Translate** | Qua Plug-in AI | Không dùng dịch vụ Google |
| **Editor / Spelling & grammar** | `vs-proof-vi`: chính tả tiếng Việt 3 tầng | Khác biệt lớn nhất so với Office |
| **Present online**, **Q&A khán giả**, **Teams/Meet** | Không làm | Cần máy chủ và hạ tầng video; ngoài phạm vi |

---

## 1. VietWord ↔ Word / Google Docs

| Tab | Tính năng ở Microsoft / Google | VietWord | Mã | Đợt |
|---|---|---|---|---|
| **File** | New: mẫu (báo cáo, thư, CV) | Upstream có mẫu blank, letter, resume, report. Thêm **mẫu FPT** (báo cáo, đồ án), **mẫu NĐ 30**, đơn từ sinh viên | C + M | MVP (FPT), Beta (NĐ 30) |
| File | Open, Save, Save As; Google: Download (docx, odt, pdf, rtf, txt, html, epub, md) | Mở và lưu docx (mặc định), doc (chỉ mở), odt, rtf, html, md, tex, txt; lưu thêm pdf, png. Chưa có epub | C | MVP |
| File | Export PDF, PDF/A | Có PDF. PDF/A: thư viện có hỗ trợ nhưng WordCraft chưa nối vào | C + V | MVP (PDF), Beta (PDF/A) |
| File | Info › Protect Document (mật khẩu, giới hạn sửa) | Có lệnh bảo vệ tài liệu trong engine | C? | MVP |
| File | Info › Inspect Document (xóa metadata, nội dung ẩn) | Làm sạch trước khi gửi | C? | Beta |
| File | Version history; Google: Version history, Name version | Bản chụp trên máy (MVP); trên cloud (Beta) | M | MVP/Beta |
| File | Print, Page setup | In, thiết lập trang | C | MVP |
| File | Share; Google: Share, Email as attachment | Gửi file (S0); gửi qua VietMail (deep link); link VietSoft (S3) | M | MVP/Beta |
| File | Options; Google: Language | Ngôn ngữ giao diện tiếng Việt; ngôn ngữ kiểm tra chính tả (`w:lang`) | C + V | MVP |
| **Edit** (Google) | Undo/Redo, Cut/Copy/Paste, **Paste without formatting** | Có; dán từ web, Zalo: chuẩn hóa NFC | C + V | MVP |
| Edit | **Find and replace** (có regex) | Có; thêm **tìm không dấu** ("nguyen" ra "Nguyễn") | C + V | MVP |
| **Home** | Clipboard: Paste options, **Format Painter** (Google: Paint format) | Có | C | MVP |
| Home | Font: font, cỡ, đậm, nghiêng, gạch chân, gạch ngang, chỉ số trên/dưới, màu, tô sáng, **Change Case**, Clear formatting | Có. Change Case phải viết hoa đúng chữ có dấu (ă → Ă, đ → Đ), không lỗi với dạng NFD | C + V | MVP |
| Home | Paragraph: bullets, numbering, **multilevel list**, thụt lề, căn lề, giãn dòng, đổ màu, viền, hiện ký tự ¶ | Có. Mẫu đánh số "Chương 1 → 1.1 → 1.1.1" gắn tiêu đề; "CHƯƠNG I" mà mục con vẫn là "1.1" | C + V | MVP |
| Home | Paragraph › **Sort** | Sắp xếp theo thứ tự chữ cái tiếng Việt (a ă â b c d đ…) | V | MVP |
| Home | Styles (Heading 1–9, Normal, Title) | Bộ style hiển thị tên tiếng Việt, trong file vẫn giữ "heading 1" để Word nhận | C + V | MVP |
| Home | Editing: Find, Replace, Select | Như Edit | C + V | MVP |
| Home | **Dictate** | Bộ nhận giọng nói của hệ điều hành | M | Beta |
| Home | **Editor** | Chính tả tiếng Việt và tiếng Anh | M | MVP |
| Home | **Copilot** | Plug-in AI | M | MVP |
| **Insert** | Pages: **Cover Page**, Blank Page, Page Break | Ngắt trang có. Trang bìa: mẫu bìa FPT, bìa báo cáo | C + M | MVP |
| Insert | **Table**: chèn, vẽ, chuyển chữ ↔ bảng, Quick Tables, Excel Spreadsheet | Bảng có (gộp ô, lặp hàng tiêu đề). Nhúng bảng VietCell sống: GA | C; M | MVP; GA |
| Insert | Pictures, Shapes, Text box, WordArt | Có | C | MVP |
| Insert | Icons, 3D Models, Stock images | Không: cần kho ảnh có bản quyền | Không | — |
| Insert | **SmartArt** | Theo danh mục upstream | C? | Beta |
| Insert | **Chart**; Google: Chart (từ Sheets) | Biểu đồ trong Word: kiểm chứng; dán biểu đồ từ VietCell giữ dữ liệu: Beta | C?; M | Beta |
| Insert | Screenshot | Chụp cửa sổ/vùng màn hình rồi chèn | M | GA |
| Insert | Online Video | Không: tài liệu học thuật ít cần, kéo theo tải nội dung từ ngoài | Không | — |
| Insert | Links: **Link**, **Bookmark**, **Cross-reference** | Có | C | MVP |
| Insert | **Comment** | Có | C | MVP |
| Insert | **Header, Footer, Page Number** | Có, theo section: số La Mã, bắt đầu lại từ 1 | C | MVP |
| Insert | Quick Parts / **Field**, Date & Time | Có field. Ngày kiểu Việt: "ngày 08 tháng 12 năm 2026" | C + V | MVP |
| Insert | Drop Cap, Object, Signature Line | Drop Cap, Object: theo danh mục. Signature Line: chuyển sang VietPDF ký số | C?; — | Beta |
| Insert | **Equation**, Symbol | Có OMML, nhập LaTeX, font toán | C | MVP |
| Insert (Google) | **Smart chips** (@người, @ngày, @tệp), dropdown, building blocks | @người gắn với F-eco: Beta (cần máy chủ thông báo). @ngày, dropdown: GA | M | Beta/GA |
| Insert (Google) | Watermark, Horizontal line, Emoji, Special characters | Có / theo danh mục | C? | MVP |
| Insert (Google) | **Table of contents** | Có (ở References của Word) | C | MVP |
| **Draw** | Bút, highlighter, tẩy, ink to shape/math | Laptop cảm ứng ít; để sau | M | GA |
| **Design** | Themes, Style Sets, Colors, Fonts, Paragraph Spacing | Theo danh mục; thêm bộ style "Báo cáo FPT", "Hành chính NĐ 30" | C? + V | MVP |
| Design | **Watermark**, Page Color, Page Borders | Theo danh mục | C? | MVP |
| **Layout** | Margins, Orientation, Size, Columns, Breaks (trang, section), Line Numbers | Có. Thêm preset lề NĐ 30 (trên/dưới 20–25 mm, trái 30–35 mm, phải 15–20 mm) | C + V | MVP |
| Layout | Hyphenation | Tiếng Việt không ngắt âm tiết bằng gạch nối, chỉ tiếng Anh cần | C | MVP |
| Layout | Indent, Spacing, Position, Wrap Text, Align, Group, Rotate | Có | C | MVP |
| **References** | **Table of Contents**, Update Table | Có; cập nhật lặp tới khi số trang ổn định | C | MVP |
| References | **Footnote, Endnote** | Có | C | MVP |
| References | **Citations & Bibliography** (APA, MLA, IEEE…) | 12 kiểu có sẵn, Zotero. Thêm **APA 7 – Việt Nam**, **IEEE – Việt Nam** (xếp tài liệu tiếng Việt trước, xếp theo **tên**); CSL ở Beta | C + V | MVP / Beta |
| References | **Captions**, Table of Figures | Có; nhãn "Hình", "Bảng", "Biểu đồ", đánh số theo chương "Hình 2.3" | C + V | MVP |
| References | Cross-reference | Có | C | MVP |
| References | **Index** | Có; sắp xếp chỉ mục theo thứ tự tiếng Việt | C + V | Beta |
| References | Table of Authorities | Dùng cho văn bản luật Mỹ; giữ nếu upstream có, không ưu tiên | C? | — |
| References | Researcher, Smart Lookup | Qua Plug-in AI | M | Beta |
| **Mailings** | Envelopes, Labels | Có | C | Beta |
| Mailings | **Start Mail Merge**, Select Recipients (CSV, Excel), Edit List, Merge Field, Rules (IF, SKIPIF…), Address Block, Greeting Line, Preview, Finish & Merge | Có. Thêm cột tự sinh "**số tiền bằng chữ**" và "**ngày theo NĐ 30**"; mở CSV bảng mã cũ | C + V | MVP (cơ bản), Beta |
| Mailings | Finish & Merge › **Send Email** | Qua VietMail | M | GA |
| **Review** | **Spelling & Grammar** | Chính tả tiếng Việt 3 tầng + tiếng Anh | M | MVP |
| Review | Thesaurus (từ đồng nghĩa) | Chưa có dữ liệu từ đồng nghĩa tiếng Việt với license dùng được; tạm dùng AI | M | GA |
| Review | **Word Count** | Có; ghi chú "âm tiết" và số "từ" ước lượng | C + V | MVP |
| Review | **Read Aloud** | Giọng đọc tiếng Việt của hệ điều hành | M | Beta |
| Review | Check Accessibility | Theo danh mục | C? | GA |
| Review | Translate, Language | Translate qua AI; Language đặt ngôn ngữ kiểm tra | M; C | Beta; MVP |
| Review | **Comments** (New, Reply, Resolve), **@mention** | Có; @mention cần máy chủ thông báo | C; M | MVP; Beta |
| Review | **Track Changes**, Accept/Reject; Google: **Suggesting mode** | Có; tên tác giả lấy từ F-eco; AI sửa cũng hiện dưới dạng track changes, tác giả "AI (tên mô hình)" | C + V | MVP |
| Review | **Compare**, **Combine** | Có so sánh; chuẩn hóa NFC trước khi so | C + V | MVP |
| Review | Restrict Editing, Block Authors | Restrict Editing: có. Block Authors: cần máy chủ | C?; M | MVP; GA |
| **View** | Read Mode, Print Layout, Web Layout, Outline, Draft | Theo danh mục | C? | MVP |
| View | **Navigation Pane** (kéo thả chương) | Có | C | MVP |
| View | Focus, Immersive Reader, Ruler, Gridlines, Zoom, Split, Side by Side, New Window | Phần lớn có | C? | MVP |
| View | **Macros** (VBA) | Giữ nguyên VBA trong file nhưng **không chạy** | Không | — |
| View (Google) | Mode: Editing / Suggesting / Viewing | Như Track Changes, Protect | C | MVP |
| **Tools** (Google) | Spelling, Word count, Compare documents, **Citations**, Dictionary, Translate document, **Voice typing**, Accessibility | Đã ánh xạ ở trên | — | — |
| **Extensions** (Google), **Add-ins** | Add-ons, Apps Script | MCP + gói tác vụ AI | M | MVP/Beta |
| Góc phải | **Share**, Comments, Copilot/Gemini | Như §0 | M | MVP/Beta |

Các dòng trong sheet đã có chỗ ở bảng trên: Chèn bảng, Paint Format, Nhập/xuất file, Template văn bản phổ biến, Link sharing/real-time collab, So sánh và gộp phiên bản, Lịch sử phiên bản, Làm việc ngoại tuyến, Tìm kiếm và thay thế, Gõ giọng nói và đọc to.

## 2. VietCell ↔ Excel / Google Sheets

| Tab | Tính năng ở Microsoft / Google | VietCell | Mã | Đợt |
|---|---|---|---|---|
| **File** | New (mẫu), Open, Save (xlsx, xls, csv, ods, pdf); Google: Import, Download (xlsx, ods, pdf, csv, tsv) | xlsx mặc định, xls, ods; xlsb chỉ nhập; mẫu **bảng điểm, danh sách lớp** | C + M | MVP |
| File | **Import CSV** chọn bảng mã | UTF-8, UTF-16, Windows-1258, TCVN3, VNI; tự đề xuất bảng mã | M | MVP |
| File | Print, Print Area, **Xuất PDF** | Có, kèm page break preview | C | MVP |
| File | Version history; Google: Spreadsheet settings (Locale, Time zone, Calculation) | Lịch sử: như §0. Locale vi-VN: `1.234,5`, `dd/mm/yyyy`, dấu `;` trong công thức | M; V | MVP |
| **Home** | Clipboard, **Format Painter** | Có | C | MVP |
| Home | Font, Alignment (wrap, merge, xoay chữ), Borders | Có | C | MVP |
| Home | **Number format** (tiền tệ, %, ngày, tùy biến) | Có bộ thông dịch mã định dạng Excel; mặc định ₫, ngày Việt | C + V | MVP |
| Home | **Conditional Formatting**, **Format as Table**, Cell Styles | Có; sửa ⚠ neo vùng khi chèn/xóa hàng | C + V | MVP |
| Home | Cells: Insert, Delete, Format (độ rộng, ẩn, đổi tên trang tính) | Có | C | MVP |
| Home | Editing: **AutoSum**, Fill, Clear, **Sort & Filter**, **Find & Select** | Có; tìm không dấu | C + V | MVP |
| Home | Analyze Data / **Copilot**; Google: Gemini, Explore | **Plug-in AI**: tạo công thức từ câu tiếng Việt, giải thích công thức | M | MVP |
| **Insert** | **PivotTable**, Recommended PivotTables | Có (4 vùng, nhóm ngày, show values as); giải thích calculated field | C + V | MVP |
| Insert | Table | Có | C | MVP |
| Insert | Pictures, Shapes, Text box, WordArt, Icons | Có (trừ Icons, kho ảnh) | C | MVP |
| Insert | **Charts** (cột, đường, tròn, kết hợp, phân tán…), PivotChart | 17 loại có; trục thủ công, error bar: Beta; PivotChart: GA | C; M | MVP; Beta/GA |
| Insert | Maps (bản đồ), 3D Map | Không: cần dữ liệu bản đồ | Không | — |
| Insert | **Sparklines** | Có | C | MVP |
| Insert | **Slicer**, **Timeline** | Chưa có | M | GA |
| Insert | Link, **Comment**, **Note** | Có; @mention: Beta | C; M | MVP; Beta |
| Insert | Header & Footer, Symbol, Equation | Có | C? | MVP |
| Insert (Google) | **Checkbox**, **Dropdown** | Có (validation dạng list); dropdown tìm không dấu | C | MVP |
| Insert (Google) | Smart chips, Function | Function: có. Smart chips: GA | C; M | MVP; GA |
| **Draw** | Bút, ink | Không ưu tiên | — | GA |
| **Page Layout** | Themes, Margins, Orientation, Size, Print Area, Breaks, Background, **Print Titles**, Scale to Fit, Gridlines | Có | C | MVP |
| **Formulas** | Insert Function, **Function Library** (505+ hàm), mảng động, LAMBDA, LET | Có; **mô tả hàm tiếng Việt**; sửa ⚠ công thức lồng sâu làm sập app | C + V | MVP |
| Formulas | Hàm Việt Nam (Microsoft không có) | `VNWORDS` đọc số thành chữ; `VNNAME` tách họ, tên; `AMLICH` | M | MVP (VNWORDS), Beta |
| Formulas | **Name Manager**, Define Name | Có | C | MVP |
| Formulas | **Trace Precedents/Dependents**, Show Formulas, Error Checking, **Evaluate Formula**, Watch Window | Có trong upstream | C | Beta |
| Formulas | Calculation Options (Auto/Manual, iterative) | Có | C | MVP |
| **Data** | Get Data / **Power Query**, Queries & Connections, Refresh All | Không ở MVP: khối lượng rất lớn | Không | GA? |
| Data | From Text/CSV | Như File › Import CSV | M | MVP |
| Data | Data Types (Stocks, Geography) | Không: cần dịch vụ dữ liệu | Không | — |
| Data | **Sort** (nhiều cấp, theo màu, danh sách tùy chỉnh), **Filter**, Advanced Filter | Có; **thứ tự chữ cái tiếng Việt**; **sắp theo tên người Việt**; sửa ⚠ chênh lệch < 1e-6 | C + V | MVP |
| Data | **Text to Columns**, **Flash Fill**, **Remove Duplicates** | Có | C | MVP |
| Data (Google) | Data cleanup: Trim whitespace, Cleanup suggestions, Column stats | Trim: có. Gợi ý làm sạch: AI ở Beta | C; M | MVP; Beta |
| Data | **Data Validation** | Có (số, ngày, độ dài, công thức, danh sách, 3 mức cảnh báo) | C | MVP |
| Data | Consolidate, Relationships (Data Model) | Consolidate: theo danh mục. Data Model: Không | C?; Không | Beta; — |
| Data | What-If: **Goal Seek**, Scenario Manager, Data Table; **Solver**; Data Analysis | Có trong upstream | C | Beta |
| Data | Forecast Sheet | Chưa có | M | GA |
| Data | **Group / Ungroup / Subtotal** (outline) | Có | C | MVP |
| Data (Google) | **Protect sheets and ranges**, Named ranges, Filter views, Named functions | Protect: có. Filter views (bộ lọc riêng từng người): cần cộng tác | C; M | MVP; GA |
| **Review** | Spelling | Chính tả tiếng Việt trong ô | M | Beta |
| Review | Workbook Statistics, Accessibility | Theo danh mục | C? | GA |
| Review | Translate | Plug-in AI | M | Beta |
| Review | **Comments**, Notes | Có | C | MVP |
| Review | **Protect Sheet**, **Protect Workbook**, **Allow Edit Ranges** | Có | C? | MVP |
| **View** | Normal, **Page Break Preview**, Page Layout, Custom Views, Sheet View | Có | C | MVP |
| View | **Freeze Panes**, Split, Zoom, Gridlines, Headings, Formula Bar, New Window | Có | C | MVP |
| View / **Developer** | **Macros**, VBA | **Macro mới** do PIC thiết kế: ghi chuỗi lệnh (command journaling), chạy lại được, có điều kiện, lặp; một lần chạy = một bước undo; file mở từ nguồn ngoài hỏi trước khi chạy. VBA giữ nguyên nhưng không chạy | M | Beta |
| **Automate** | Office Scripts, Power Automate | Thay bằng macro chuỗi lệnh + cổng MCP + `--script` dòng lệnh | M | Beta |
| Google | **Apps Script**, AppSheet, Forms | Không ở MVP. Forms: không | Không | — |
| Khác | **Python in Excel** | Chế độ Python, tắt mặc định, sandbox không mạng | M | Beta |
| Góc phải | **Share**, cùng sửa, khóa vùng | S0/S1: MVP; khóa trang tính, vùng (L2): Beta; cùng sửa (L3): GA | M | MVP–GA |

## 3. VietSlide ↔ PowerPoint / Google Slides

| Tab | Tính năng ở Microsoft / Google | VietSlide | Mã | Đợt |
|---|---|---|---|---|
| **File** | New (mẫu), Open, Save (pptx, odp, pdf, ảnh, video); Google: Download (pptx, odp, pdf, txt, jpg, png, svg) | pptx mặc định, ppt (mở), odp; xuất PDF, PNG/JPEG, handout; **mẫu FPT** (bảo vệ đồ án, thuyết trình môn học, báo cáo tuần) | C + M | MVP |
| File | **Embed fonts** | Nhúng font khi license cho phép | M | Beta |
| File | Export › **Create a Video** | Xuất video kèm thuyết minh | M | GA |
| File | Version history, Print (handout, notes) | Như §0; in có | M; C | MVP |
| **Home** | **New Slide**, **Layout**, Reset, **Section** | Có (11 layout, master) | C | MVP |
| Home | **Reuse Slides**; Google: Import slides | Chèn slide từ file khác: cách nhóm làm chung khi chưa có máy chủ (mỗi người một file rồi gộp) | C? | MVP |
| Home | Font, Paragraph, Drawing (shapes, arrange, quick styles), Editing | Có; theme font đủ 134 chữ có dấu | C + V | MVP |
| Home | Dictate | Hệ điều hành | M | Beta |
| Home | **Designer**; Google: Help me visualize (Gemini) | Gợi ý bố cục bằng AI | M | Beta |
| Home | **Copilot** | Plug-in AI: **tạo bài từ dàn ý tiếng Việt**; tạo slide từ báo cáo VietWord | M | MVP; Beta |
| **Insert** | Table, Pictures, Shapes, Text Box, WordArt, Header & Footer, Slide Number, Date & Time, Equation, Symbol | Có | C | MVP |
| Insert | **Chart** | Có, dữ liệu sửa được; dán từ VietCell giữ dữ liệu: Beta | C; M | MVP; Beta |
| Insert | **SmartArt**; Google: Diagram | Có trong upstream | C | Beta |
| Insert | Icons, 3D Models, Stock images, Cameo (camera) | Không | Không | — |
| Insert | **Zoom** (summary zoom, slide zoom) | Theo danh mục | C? | Beta |
| Insert | Link, **Action**, **Comment** | Có | C | MVP |
| Insert | **Video**, **Audio**; Google: Video (YouTube/Drive), Audio | Video, âm thanh từ máy (H.264, HEVC, VP9, AV1, Opus); **không thêm ffmpeg**. Video YouTube: Không | C | MVP |
| Insert | **Screen Recording**, Photo Album | Chưa có | M | GA |
| **Draw** | Bút, ink | Có bút khi trình chiếu; ink khi soạn: GA | C; M | MVP; GA |
| **Design** | **Themes**, Variants, **Slide Size**, **Format Background** | Có (8 theme) | C | MVP |
| **Transitions** | Chuyển cảnh, kể cả **Morph**; thời lượng, âm thanh, tự chuyển | Có | C | MVP |
| **Animations** | Hiệu ứng vào/nhấn/ra/đường đi, **Animation Pane**, Trigger, Timing, Animation Painter; Google: Motion | Có | C | MVP |
| **Slide Show** | From Beginning, From Current, Custom Show, Set Up, Hide Slide | Có | C | MVP |
| Slide Show | **Presenter View** (ghi chú, slide kế, đồng hồ) | Có, màn hình thứ hai | C | MVP |
| Slide Show | **Rehearse Timings**, Record | Diễn tập có ghi thời gian: Beta; ghi thuyết minh: GA | C; M | Beta; GA |
| Slide Show | Present Online, Live Subtitles; Google: Audience Q&A | Không (§0) | Không | — |
| Slide Show | Điều khiển bằng điện thoại (Microsoft, Google không có sẵn trong app) | App mở trang nhỏ trong cùng Wi-Fi, điện thoại quét QR để điều khiển và xem ghi chú; không cần cloud | M | Beta |
| **Review** | Spelling, Thesaurus | Chính tả tiếng Việt | M | MVP |
| Review | Accessibility, **Alt Text** | Alt text gợi ý bằng AI | M | Beta |
| Review | Translate, Language | AI; đặt ngôn ngữ | M; C | Beta; MVP |
| Review | **Comments** | Có, trên slide và trên đối tượng | M | MVP |
| Review | **Compare** | Theo danh mục | C? | GA |
| **View** | Normal, **Outline**, **Slide Sorter**, **Notes Page**, Reading View | Có | C | MVP |
| View | **Slide Master**, Handout Master, Notes Master | Có | C | MVP |
| View | Ruler, Gridlines, Guides, Zoom | Có | C | MVP |
| Google | **Speaker notes** + Voice type speaker notes | Ghi chú có; viết ghi chú bằng AI: Beta | C; M | MVP; Beta |
| Google | **Arrange**: Order, Align, Distribute, Rotate, Group | Có | C | MVP |
| Google | **Slide** › Skip slide, Change theme | Có | C | MVP |
| Khác | Slide từ Markdown (Marp) | Cho sinh viên IT | M | GA |
| Góc phải | **Share**, cùng sửa | S0/S1 + gộp slide: MVP; **khóa theo slide (L2)**: Beta; giao slide cho thành viên: MVP; cùng sửa một slide: GA | M | MVP–GA |

## 4. VietPDF ↔ Adobe Acrobat / Microsoft Edge / Google Chrome và Drive

Microsoft và Google không có app sửa PDF riêng; người dùng xem PDF bằng trình duyệt Edge, Chrome hoặc trình xem của Drive. Thước đo thực tế là **Acrobat**.

| Nhóm công cụ | Tính năng ở Acrobat / Edge / Chrome / Drive | VietPDF | Mã | Đợt |
|---|---|---|---|---|
| **Xem** | Mở, phóng to, 1/2 trang, hình thu nhỏ, bookmark, xoay; Edge: Read aloud, page view | Có; mở nhanh PDF 1.000 trang | C | MVP |
| Xem | **Tìm** | Có; **tìm không dấu** | C + V | MVP |
| Xem | Reading mode, chế độ tối, **Read Out Loud** | Đọc to bằng giọng tiếng Việt của hệ điều hành | V | Beta |
| **Comment** | Sticky note, Highlight, Underline, Strikethrough, Text box, Drawing, Shapes; Edge/Chrome: Draw, Highlight, Add text | Có; hộp chữ dùng font có dấu được nhúng; hiện đúng ở Acrobat, Foxit, trình duyệt | C | MVP |
| Comment | **Stamps** | "Đã duyệt", "Đã xem", dấu riêng | V | Beta |
| Comment | Danh sách chú thích, lọc, xuất tóm tắt | Có | C | MVP |
| **Organize Pages** | Insert, Delete, **Extract**, **Rotate**, **Split**, Reorder, Replace; **Combine Files** | Có | C | MVP |
| **Compress / Optimize** | Giảm dung lượng | Nén theo mục tiêu ("dưới 10 MB" để nộp LMS) | V | MVP |
| **Create PDF** | Từ ảnh, Word, Office, scanner | Ảnh → PDF; Word → PDF qua VietWord | V | MVP |
| **Export PDF** | Sang Word, Excel, PowerPoint, ảnh | Sang Word/RTF có; sang Excel qua OCR bảng: GA | C; M | MVP; GA |
| **Edit PDF** | Sửa chữ, thay ảnh, link, header/footer, watermark, background, Bates | Sửa chữ, thay ảnh có; watermark, header/footer: theo danh mục | C; C? | MVP; Beta |
| **Fill & Sign** | Điền form, chữ ký hình ảnh, initials | Có (AcroForm, JavaScript giới hạn tài nguyên) | C | MVP |
| **Prepare Form** | Tạo form | Theo danh mục | C | GA |
| **Use a Certificate** | **Ký số**, dấu thời gian, **xác thực chữ ký** | Ký bằng **USB token CA Việt Nam** (PKCS#11), ký từ xa qua API của CA, mẫu hiển thị chữ ký theo NĐ 30, PAdES B-LT | V/M | Beta |
| Request e-signatures | Gửi nhiều người ký theo thứ tự | Ký nháy, ký chính; quy trình qua máy chủ | M | GA |
| **Protect** | Mật khẩu mở, quyền in/sao chép, mã hóa | Có | C | MVP |
| **Redact** | Đánh dấu, áp dụng, tìm chữ để che, **Sanitize** (xóa metadata, nội dung ẩn) | Che thật (xóa nội dung bên dưới); **gợi ý che CCCD, SĐT, STK** bằng PII Shield trên máy; làm sạch metadata | C + V | Beta |
| **Scan & OCR** | Nhận dạng chữ, tạo lớp chữ ẩn; Drive: Open with Google Docs (OCR) | **OCR tiếng Việt offline** | M | Beta |
| Chữ mã cũ | (Acrobat không có) | Chuyển chữ TCVN3/VNI sang Unicode khi sao chép, tìm | M | Beta |
| **Measure** | Đo khoảng cách, diện tích | Có | C | GA |
| **Compare Files** | So sánh hai PDF | AI nêu điều khoản thay đổi giữa hai bản hợp đồng | M | GA |
| **PDF Standards / Preflight** | PDF/A, PDF/UA | Kiểm tra, chuyển PDF/A | C? | GA |
| **Accessibility** | Autotag, kiểm tra trợ năng | Chưa ưu tiên | M | GA |
| **AI Assistant** (Acrobat); Copilot trong Edge; Gemini trong Drive | Tóm tắt, hỏi đáp có dẫn trang | Plug-in AI: tóm tắt, **hỏi đáp có số trang**; tìm trên máy trước rồi chỉ gửi trang liên quan | M | MVP |
| Bảo mật | JavaScript trong PDF | Tắt mặc định với tệp từ nguồn ngoài; hỏi trước khi chạy | V | MVP |
| Chia sẻ | Share, Review cùng nhau | Chú thích trong file (S1): MVP; bình luận chung qua máy chủ: Beta | M | MVP; Beta |

## 5. VietBrowser ↔ Microsoft Edge / Google Chrome

| Menu | Tính năng ở Edge / Chrome | VietBrowser | Mã | Đợt |
|---|---|---|---|---|
| Menu chính | New tab, New window, **InPrivate / Incognito** | Có | C | MVP |
| Menu chính | **Profiles** | Nhiều hồ sơ: cá nhân, trường, công ty | C | MVP |
| Menu chính | Zoom, Print, **Find on page** | Có; tìm không dấu | C + V | MVP |
| Thanh địa chỉ | Tìm kiếm, gợi ý, chọn công cụ tìm kiếm | Có; **gõ Telex/VNI không bị gợi ý ăn mất dấu** | C + V | MVP |
| Favorites / Bookmarks | Favorites / Bookmarks, Reading list, Collections (Edge) | Dấu trang, thư mục; Collections: GA | C | MVP |
| History | History | Lịch sử; tìm không dấu | C + V | MVP |
| Downloads | Downloads | Quản lý tải xuống | C | MVP |
| Passwords and autofill | Passwords and autofill (mật khẩu, passkey, địa chỉ, thẻ thanh toán) | Mật khẩu, passkey, cảnh báo mật khẩu yếu; **địa chỉ theo cấu trúc 2 cấp (tỉnh → xã/phường)**; thẻ thanh toán: GA | C + V | MVP |
| Sync | Sync (tài khoản Microsoft/Google) | Máy chủ đồng bộ riêng, mã hóa đầu cuối (Google chặn Chrome Sync với trình duyệt bên thứ ba) | M | MVP? (xem [Desktop-first §4](../02-nen-tang-chung/04-desktop-first-va-chia-se.md#4-nhu-cầu-chia-sẻ-của-từng-app)) |
| Menu chính | Import | Nhập từ Chrome, Edge, Cốc Cốc, Firefox | C | MVP |
| Extensions | Extensions | Cài từ Chrome Web Store; kênh tiện ích do VietSoft kiểm duyệt | C/P | MVP |
| Delete browsing data | Delete browsing data, Cookies, **Site permissions** | Có | C | MVP |
| Privacy | **Tracking prevention** (Edge) | **Chặn quảng cáo và trình theo dõi** (adblock-rust, bộ lọc Việt Nam) | P | MVP |
| Security | **SmartScreen** (Edge), **Safe Browsing** (Chrome) | Cảnh báo lừa đảo, ưu tiên mẫu lừa đảo ở Việt Nam; không dùng Safe Browsing bản miễn phí cho mục đích thương mại | M | MVP |
| Security | HTTPS-First, site isolation, tự cập nhật | Có; vá lỗi Critical ≤ 72 giờ | C/P | MVP |
| Performance | Performance: Sleeping tabs, Memory saver, Efficiency mode | Ngủ tab | C | MVP |
| Tabs | **Tab groups**, **Vertical tabs**, Split screen, Workspaces | Nhóm tab: MVP; tab dọc: Should; split screen, workspaces: GA | C/P | MVP/GA |
| Web capture / Screenshot | Web capture / Screenshot | Chụp vùng, cả trang, chú thích nhanh | P | MVP |
| Read aloud | Read aloud, **Immersive reader / Reading mode** | Chế độ đọc, font tiếng Việt dễ đọc; đọc to: Beta | C/V | MVP; Beta |
| Translate | Translate | Dịch qua Plug-in AI (không dùng dịch vụ Google) | M | Beta |
| Apps | Apps › Install as app (PWA) | Có | C | MVP |
| Menu chính | Save and share: Save page as, Create shortcut, QR code, **Cast** | Có, trừ Cast (Không) | C | MVP |
| Menu chính | More tools: **Developer tools**, Task manager | Có | C | MVP |
| Menu chính | PDF viewer | Xem PDF, nút "Mở bằng VietPDF" | C/P | MVP |
| Menu chính | Shopping, Games, Edge Drop, Google Lens | Không | Không | — |
| Copilot | Copilot (Edge), **Gemini in Chrome** | Plug-in AI: **tóm tắt trang, hỏi đáp có dẫn đoạn**; agent tự thao tác (thử nghiệm, xác nhận hành động nhạy cảm) | M | MVP; Beta |
| Agent-ready | WebMCP (Chrome đang thử nghiệm) | Cơ hội đi đầu hỗ trợ trang khai báo công cụ cho agent | M | GA |
| Quản trị | Enterprise | Chính sách quản trị, kênh cập nhật | C/P | GA |
| Khác | Khác | Chế độ thi (khóa vào trang thi) | M | GA |
| Tích hợp Store | (Microsoft Store, Chrome Web Store) | Mở app của Store của viện, SSO: chờ biết Store là trang web hay app | M | Beta |

## 6. VietMail ↔ Outlook / Gmail

| Tab / khu vực | Tính năng ở Outlook / Gmail | VietMail | Mã | Đợt |
|---|---|---|---|---|
| **Home** | New mail, Reply, Reply all, Forward | Có; hiển thị thư HTML an toàn (làm sạch, không chạy script, chặn ảnh từ xa) | M | MVP |
| Home | Delete, **Archive**, Move to, **Sweep** (Outlook) | Delete, Archive, Move: MVP; Sweep (dọn thư theo người gửi): GA | M | MVP; GA |
| Home | **Report** phishing/junk; Gmail: Report spam, Report phishing | Báo cáo một nút | M | MVP |
| Home | **Rules**; Gmail: **Filters** | Bộ lọc; tài khoản VietSoft lưu ở máy chủ (Sieve) | M | MVP |
| Home | Read/Unread, **Flag**, **Pin**, **Categorize**; Gmail: Star, **Labels**, Important | Nhãn, thư mục, gắn cờ, ghim | M | MVP |
| Home | **Snooze** | Tạm ẩn thư tới giờ hẹn | M | Beta |
| Home | **Quick steps** | Chuỗi thao tác một nút | M | GA |
| Home | Print, Immersive reader, **Translate** | In: MVP; dịch: AI ở Beta | M | MVP; Beta |
| Home | **Copilot** (tóm tắt, soạn); Gmail: Gemini, **Smart Compose, Smart Reply** | Tóm tắt chuỗi thư, viết lại theo giọng và người nhận: Beta; gợi ý trả lời nhanh: GA. **AI không tự gửi thư** | M | Beta/GA |
| **View** | Conversation view, Reading pane, Density, Sort, **Focused inbox**; Gmail: Inbox categories (Primary, Promotions…), Multiple inboxes | Gom hội thoại: MVP; phân loại Ưu tiên/Khác: GA | M | MVP; GA |
| Tìm kiếm | Search, bộ lọc nhanh; Gmail: search operators, search chips | **Tìm không dấu**, `from:`, `to:`, `has:attachment`, trước/sau ngày; tìm trong tệp đính kèm: GA | M | MVP |
| **Soạn thư** › Insert | Attach file, Link, Table, Pictures, Emoji, **Signature**; Gmail: Drive link, Confidential mode | Đính kèm; tệp lớn chuyển thành link cloud (cần máy chủ); chữ ký theo tài khoản | M | MVP |
| Soạn thư | **Templates** (My Templates; Gmail: Templates) | **Mẫu cho sinh viên**: xin phép nghỉ, hỏi điểm, xin xác nhận, xưng hô đúng | M | MVP |
| Soạn thư | Format text, **Editor** / Spelling | Chính tả tiếng Việt | M | MVP |
| Soạn thư › Options | **Delay delivery / Schedule send** | Có. Với Gmail/mail trường qua IMAP: chỉ gửi khi app đang mở. Với tài khoản VietSoft: máy chủ gửi kể cả khi máy tắt | M | MVP |
| Soạn thư | **Undo send** | 5–30 giây | M | MVP |
| Soạn thư | Nhắc quên đính kèm (Gmail, Outlook) | Có | M | MVP |
| Soạn thư › Options | **Encrypt**, Sign (S/MIME); Sensitivity | S/MIME (gồm CA Việt Nam), OpenPGP | M | Beta |
| Soạn thư › Options | Request read receipt, Direct replies to, Poll | Read receipt: GA; Poll: Không | M | GA |
| Soạn thư | Dictate | Hệ điều hành | M | Beta |
| **Settings** | Accounts (nhiều tài khoản), Automatic replies (vắng mặt), Forwarding, POP/IMAP, Delegation | Nhiều tài khoản: Gmail, Outlook, mail trường, VietSoft: MVP. Trả lời tự động: tài khoản VietSoft (Sieve), Beta. Cảnh báo khi có quy tắc chuyển tiếp mới ra ngoài: Beta. Ủy quyền, hộp thư dùng chung của nhóm: Beta | M | MVP/Beta |
| Settings | **Offline** | App desktop đọc và soạn được khi mất mạng, gửi khi có mạng lại | M | Beta |
| An toàn | Cảnh báo người gửi bên ngoài, SPF/DKIM/DMARC, tệp nguy hiểm, Unsubscribe | Cảnh báo giả mạo tên hiển thị, tên miền na ná; cảnh báo tệp macro, .lnk, .html, nén có mật khẩu | M | MVP |
| Tích hợp | Lời mời họp trong thư, mở tệp Office | Chấp nhận/từ chối, hiện lên VietCalendar; mở tệp bằng VietWord/VietCell/VietSlide/VietPDF | M | MVP |
| Tích hợp | (không có) | Nhận diện hóa đơn điện tử XML đính kèm | M | GA |

## 7. VietCalendar ↔ Outlook Calendar / Google Calendar

| Tab / khu vực | Tính năng ở Outlook / Google | VietCalendar | Mã | Đợt |
|---|---|---|---|---|
| **Home** | **New event**; Google: Create › Event, Task, Appointment schedule | Tạo sự kiện; tạo nhanh bằng câu tiếng Việt ("họp nhóm 3 giờ chiều thứ Năm phòng 204") bằng mô hình nhỏ trên máy | M | MVP; Beta |
| Home | **Day, Work week, Week, Month**, Board, Split view; Google: Day, Week, Month, Year, Schedule, 4 days | Ngày, tuần, tháng, danh sách; năm: Beta | M | MVP |
| Home | Lặp lại (RRULE), sửa "chỉ lần này / từ lần này / tất cả" | Có | M | MVP |
| Home | **Reminders / Notifications** | Thông báo trên máy, qua email (dòng "Chức năng thông báo, nhắc hẹn" trong sheet) | M | MVP |
| Home | Time zones, World clock | Múi giờ theo sự kiện | M | MVP |
| (không có ở Microsoft, Google) | **Âm lịch** | Hiện ngày âm, can chi; **lặp theo ngày âm** (giỗ, rằm, mùng 1) có quy tắc tháng thiếu, tháng nhuận; cố định UTC+7 | M | MVP |
| Home | Add calendar › **Holidays**; Google: Browse calendars of interest | **Ngày lễ, nghỉ bù Việt Nam** từ nguồn có chữ ký số | M | MVP |
| Home | Add calendar › From directory, **Subscribe from web**, **Upload file**; Google: Import/Export, From URL | Nhập `.ics` từ Google, Outlook; đăng ký feed URL; **nhập lịch học, lịch thi** (dán thời khóa biểu, hoặc từ cổng đào tạo khi có CQ1) | M | MVP; Beta |
| Đồng bộ | Kết nối tài khoản khác | **Đồng bộ hai chiều Google Calendar, Apple Calendar** (CalDAV); Outlook qua Microsoft Graph (dòng trong sheet) | M | Beta |
| Home | **Share calendar** (chỉ rảnh/bận, xem tiêu đề, xem đầy đủ, sửa) | Có 3 mức chia sẻ (cần máy chủ CalDAV) | M | Beta |
| Lời mời | Invite attendees, **RSVP**, Propose new time, Forward | Mời qua email kèm `.ics` (chạy với mọi máy chủ thư); link phản hồi riêng từng người; đề xuất giờ khác: Beta | M | MVP |
| Lời mời | Lời mời từ người lạ (Google có cài đặt "chỉ từ người đã biết") | Chờ duyệt, không tự thêm vào lịch | M | MVP |
| Tích hợp | (Outlook: lời mời nằm trong thư) | **Tích hợp VietMail:** lời mời gửi về mail, người nhận thêm vào lịch, gửi ngược lại cuộc họp vào mail (dòng trong sheet) | M | MVP |
| Scheduling Assistant | Scheduling Assistant, **Room Finder**; Google: Find a time, Rooms | Xem rảnh bận đồng nghiệp, tìm giờ chung; **đặt phòng họp, thiết bị**, chặn trùng ở máy chủ | M | Beta |
| Bookings | Bookings (Microsoft), **Appointment schedules** (Google) | **Trang đặt lịch hẹn công khai**; **giờ tiếp sinh viên theo nhóm** | M | Beta |
| Google | Working hours & location, **Out of office**, **Focus time** | Giờ làm việc dùng cho rảnh bận: Beta; out of office, focus time: GA | M | Beta/GA |
| Teams meeting | Teams meeting, **Google Meet** | Không có app họp. Cho dán link họp bất kỳ | Không | — |
| Google | **Tasks**, Birthdays | Sinh nhật (kể cả sinh nhật âm): MVP; Tasks: để VietNotion | M | MVP |
| People / Contacts | People / Contacts | Danh bạ cá nhân, danh bạ tổ chức, gợi ý tên khi mời; sắp xếp theo tên Việt | M | MVP |
| Home | Print | In lịch | M | Beta |
| Copilot / Gemini | Copilot / Gemini | Tìm giờ cho nhóm bằng câu tiếng Việt; tóm tắt lịch ngày mai | M | GA |

## 8. VietNotion ↔ Microsoft OneNote, Loop / Google Docs, Keep, Sites

Microsoft và Google không có một app trùng hẳn với Notion. Đối chiếu với **OneNote** và **Loop** (Microsoft), **Docs, Keep, Sites** (Google).

| Khu vực | Tính năng ở Microsoft / Google | VietNotion | Mã | Đợt |
|---|---|---|---|---|
| Cấu trúc | OneNote: Notebook › Section › Page; Loop: Workspace › Page | Trang lồng nhau không giới hạn; không gian nhóm | M | MVP |
| Soạn | Loop: gõ `/` để chèn; Docs: `@` building blocks, Markdown | Soạn theo khối; lệnh `/`; kéo thả khối; phím tắt Markdown | M | MVP |
| **Home** (OneNote) | Font, danh sách, **Tags** (To Do, Important, Question), Find tags | Định dạng; khối việc cần làm; callout; toggle | M | MVP |
| **Insert** (OneNote) | Table, File, Picture, Link, Audio, Video, Equation, Symbol, Meeting details | Bảng đơn; tệp; ảnh; link; nhúng nội dung ngoài chỉ tải khi bấm. Meeting details lấy từ VietCalendar: Beta | M | MVP |
| Insert | **Equation**, ink to math | **Render công thức toán (LaTeX)** (dòng trong sheet) | M | MVP |
| Insert | (không có sẵn) | **Code block có tô màu cú pháp** (dòng trong sheet) | M | MVP |
| Insert | (không có sẵn) | **Sơ đồ bằng chữ: Mermaid, PlantUML** (dòng trong sheet). Mermaid là thư viện JavaScript: cần chọn cách vẽ trong app; PlantUML cần Java và có nhiều bản license, phải chọn bản phù hợp ⚖️ | M | Beta |
| Insert | Audio recording, Transcribe | GA | M | GA |
| **Draw** (OneNote) | Bút, highlighter, ink to text, ink to shape | **Khung riêng cho chữ viết tay** (dòng trong sheet) | M | GA |
| Cơ sở dữ liệu | Loop: Table, Task list, Voting table, Progress tracker; Docs: Table templates; Lists | Bảng có kiểu cột; xem dạng **bảng, Kanban** (MVP); lịch, thư viện, dòng thời gian (Beta); lọc, sắp theo thứ tự tiếng Việt, nhóm | M | MVP/Beta |
| Cơ sở dữ liệu | Quan hệ, rollup, công thức (Notion; Microsoft Lists) | Quan hệ giữa bảng, cột tổng hợp, công thức | M | Beta |
| Cơ sở dữ liệu | Power Automate; Google: AppSheet | Tự động hóa: đổi trạng thái thì giao việc, gửi thông báo | M | Beta |
| Liên kết | OneNote: link tới page/paragraph; Loop components dùng chung giữa các app | Liên kết giữa trang, **liên kết ngược**; nhúng khối VietNotion vào VietMail: GA | M | MVP; GA |
| Mẫu | Loop, OneNote templates | Mẫu trang; **mẫu sinh viên** (ghi chép môn học, đồ án nhóm, kế hoạch học kỳ, biên bản họp) | M | MVP |
| **View** (OneNote) | Immersive reader, Page color, Rule lines, Full page | Chế độ đọc | M | Beta |
| **Share** | OneNote, Loop: Share, cùng sửa, quyền | **Cùng sửa thời gian thực** (L3), con trỏ người khác; quyền theo trang (xem, bình luận, sửa, quản lý) kế thừa từ trang cha. **Cần máy chủ ngay từ MVP** | M | MVP |
| Share | Comments, @mention | Bình luận, nhắc tên, thông báo | M | MVP |
| Share | Google Sites, Publish to web | Xuất bản trang ra web công khai, kiểm tra PII trước | M | Beta |
| History | **Page versions** (OneNote), Version history (Loop) | Lịch sử phiên bản, khôi phục trang | M | MVP |
| Search | Search all notebooks; OneNote tìm cả chữ trong ảnh | **Tìm toàn văn không dấu** (BM25 + bigram âm tiết); vector, đồ thị: Beta; tìm chữ trong ảnh: GA | M | MVP |
| Import / Export | OneNote: export PDF, docx; Docs: download | Nhập Notion, Word, Markdown, CSV; xuất PDF, Markdown, HTML, toàn bộ không gian | M | MVP |
| Offline | OneNote desktop chạy offline | Dữ liệu nằm trên máy, đồng bộ khi có mạng | M | MVP |
| Web clipper | OneNote Web Clipper | Lưu trang web từ VietBrowser vào VietNotion | M | GA |
| Copilot | Copilot (OneNote, Loop), Gemini | Viết, tóm tắt, dịch: MVP; hỏi đáp toàn không gian có dẫn nguồn: Beta; tự điền cột: Beta | M | MVP/Beta |
| Developer | Microsoft Graph API; Google Docs API | API, webhook: Beta; cổng MCP | M | Beta |

---

## 9. Lưu ý BA phát hiện khi đọc sheet (cột Technical)

| # | Điểm trong sheet | Vấn đề | Đề xuất |
|---|---|---|---|
| L1 | VietBrowser ghi **WebView2 + Tauri** (IsPasswordAutosaveEnabled, SmartScreen, AddBrowserExtension, tauri-plugin-updater) | Khác [ADR-0008](../02-nen-tang-chung/adr/ADR-0008-trinh-duyet-chromium-fork.md) (fork Chromium). Quan trọng hơn: **WebView2 chỉ có trên Windows**; trên macOS, Tauri dùng WebKit của Safari, không có các API trên, không cài được tiện ích Chrome. Với định hướng Windows + macOS, phần lớn cột Technical của VietBrowser không dùng được trên Mac | PO, Tech Lead chốt lại: fork Chromium (nặng, chạy được cả hai) hay WebView2 chỉ cho Windows ở MVP |
| L2 | VietNotion ghi **React + TipTap, PostgreSQL, Yjs, WebSocket, Redis, PWA, Capacitor** | Đây là kiến trúc web. Khác [ADR-0001](../02-nen-tang-chung/adr/ADR-0001-nen-tang-ui-rust-egui.md) (egui) và [ADR-0004](../02-nen-tang-chung/adr/ADR-0004-crdt-loro-cho-cong-tac.md) (Loro). Hướng này giải được chỗ khó "egui không có trình soạn thảo khối", nhưng app desktop sẽ phải bọc bằng Tauri/Electron | Cần một quyết định rõ: giữ hướng web của PIC (sửa ADR-0001, 0004 cho VietNotion) hay theo egui + Loro |
| L3 | VietSlide ghi **ffmpeg-next, wgpu, rodio** | Đã nêu trong PRD: DeckCraft có sẵn, ffmpeg kéo theo ràng buộc license | Giữ đề xuất trong PRD |
| L4 | VietCalendar có cột ghi thêm: đồng bộ Google/Apple Calendar, thông báo, tích hợp VietMail, nhập lịch không cần tự tạo từng môn | Đã đưa vào §7 | Thêm các dòng này vào sheet |
| L5 | VietNotion có cột ghi thêm: code block, LaTeX, Mermaid/PlantUML, khung viết tay | Đã đưa vào §8; PlantUML cần pháp chế xem license | Thêm các dòng này vào sheet |
| L6 | VietWord dòng "Plug-in AI" ghi API key Claude và "Claude Desktop, Claude Code" | Đúng hướng ADR-0012. Nhắc lại: **không** có "đăng nhập tài khoản Claude" trong app | Giữ nguyên câu chữ hiện tại |
