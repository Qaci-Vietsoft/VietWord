# 03. ArtCraft là gì và VietSoft nên kế thừa thế nào

> **Không áp dụng cho VietWord** từ 10/12/2026: VietWord tự phát triển, chỉ đọc WordCraft để học ([ADR-0013](../02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md)). Chiến lược fork dưới đây còn hiệu lực cho VietCell, VietSlide, VietPDF.

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-ART-03 |
| Phiên bản | 0.1 |
| Ngày khảo sát | 07/12/2026 (số liệu lấy trực tiếp từ getartcraft.com và GitHub hôm đó) |
| Liên quan | [ADR-0001](../02-nen-tang-chung/adr/ADR-0001-nen-tang-ui-rust-egui.md), [ADR-0002](../02-nen-tang-chung/adr/ADR-0002-fork-artcraft-cho-office.md) |

> **Trả lời câu hỏi "repo mentor gửi là gì":** getartcraft.com là trang của **ArtCraft**, một nhóm làm phần mềm sáng tạo mã nguồn mở. Trang `/apps` liệt kê **17 ứng dụng desktop viết hoàn toàn bằng Rust**, trong đó có 4 app văn phòng trùng gần như khớp với VietSoft: **WordCraft ↔ VietWord, GridCraft ↔ VietCell, DeckCraft ↔ VietSlide, PdfCraft ↔ VietPDF**. Mentor muốn đội tham khảo (và nhiều khả năng kế thừa) cách họ xây các app này.

---

## 1. Sự thật đã kiểm chứng

| Hạng mục | Thông tin | Nguồn |
|---|---|---|
| Đơn vị phát triển | ArtCraft; tổ chức GitHub `storytold`; liên hệ qua storyteller.ai | getartcraft.com, github.com/storytold |
| Số app | 17 "Crafting Apps": PhotoCraft, VectorCraft, FilmCraft, LightCraft, PdfCraft, EffectCraft, AniCraft, DesignCraft, FigCraft, TextureCraft, MaterialCraft, SoundCraft, WordCraft, DeckCraft, CADCraft, GridCraft, Craft Anything | getartcraft.com/apps |
| Ngôn ngữ | 100% Rust ("Every Crafting App is written from scratch in Rust"); Rust edition 2024, rust-version 1.95 | Trang app, `Cargo.toml` |
| Giao diện | egui chạy trên GPU qua wgpu ("No Electron, no Tauri: native egui on the GPU"). Windows mặc định DirectX 12, tự lùi về OpenGL khi không có driver | README WordCraft, GridCraft |
| Nền tảng | macOS, Windows (x64, arm64, x86), Linux (AppImage, Flatpak, deb, rpm), FreeBSD, **Web qua WebAssembly** | README |
| License | **MIT OR Apache-2.0** (dual) cho các app văn phòng; "clean-room: built from public specifications and observation" | README, `Cargo.toml` |
| Thư viện dùng chung | `craft-libs` (Apache-2.0): craft-opc, craft-xml, craft-drawingml, craft-xlsx, craft-pptx, craft-docx, craft-rtf, craft-pdf, craft-cfb, craft-offcrypto, craft-csv, craft-codepage, craft-proof (chính tả, ngữ pháp, gạch nối), craft-i18n, craft-font-store, craft-print, craft-update, craft-mcp-server, craft-control, craft-automation, craft-media/audio/video… | `Cargo.toml` các repo |
| Điều khiển bằng agent | Mọi thao tác là một lệnh có ID, chạy được qua CLI, kênh điều khiển JSON và **MCP server**. WordCraft có 433 lệnh | README WordCraft |
| Bản địa hóa | Giao diện WordCraft đã có **Tiếng Việt** (qua craft-i18n). Chính tả có sẵn tiếng Anh, tiếng Ba Lan…, **chưa thấy tiếng Việt** | README WordCraft |
| Cách phát triển | Có `AGENTS.md`, `CLAUDE.md`; ước lượng công việc bằng "agent-hours" của mô hình AI. Tức là đội ArtCraft phát triển chủ yếu bằng AI coding agent, có quy trình kiểm soát chặt (xtask, kiểm tra phân tầng, checklist tương đương tính năng) | ROADMAP.md, cây thư mục repo |
| Trình cài | `craft-launcher` cài và cập nhật mọi app | getartcraft.com/apps |

## 2. Bốn app văn phòng: đã làm được bao nhiêu?

Số liệu tự đánh giá của ArtCraft trong `ROADMAP.md` (cập nhật tháng 10–11/2026). Đây là số họ tự công bố, VietSoft cần tự kiểm chứng bằng corpus riêng.

| VietSoft | App ArtCraft | Phiên bản | Giai đoạn | Mức độ sẵn sàng (tự đánh giá) | Repo |
|---|---|---|---|---|---|
| VietWord | **WordCraft** | 0.20.2 | Alpha | Phủ 512/524 tính năng trong catalog (97,7%); độ sâu tính năng ~71%; **"sẵn sàng cho công việc thật" ~63%** (đo lại 28/11/2026); ~421.700 dòng Rust (đếm 07/12/2026). Phân tích chi tiết: [VietWord technical-design](../03-ung-dung/vietword/tham-khao-wordcraft.md) | github.com/storytold/wordcraft |
| VietCell | **GridCraft** | 0.20.0 | Alpha | Ribbon 281/296 (94,9%); 514/523 hàm (505 chạy đúng); độ rộng ~75%; **sẵn sàng ~50%** | github.com/storytold/gridcraft |
| VietSlide | **DeckCraft** | 0.20.0 | Alpha | Còn ~20 điểm để lên beta (ước ~120–210 agent-hours); mục tiêu tương đương PowerPoint for Mac | github.com/storytold/deckcraft |
| VietPDF | **PdfCraft** | 0.23.1 | Alpha | Đang ở các mốc M2–M10 (form, chữ ký, biên tập, in); chưa có con số tổng hợp trong phần đã đọc | github.com/storytold/pdfcraft |

### 2.1. Những gì đã có (kế thừa được ngay)

| App | Tính năng đã có theo README |
|---|---|
| WordCraft | Ribbon, styles, bảng, danh sách đa cấp, track changes, bình luận, so sánh tài liệu, mục lục, chú thích cuối trang, trích dẫn APA/MLA/Chicago/IEEE, chỉ mục, chú thích hình, trộn thư, hạn chế chỉnh sửa, kiểm tra trợ năng; mở/lưu .docx, .odt, .rtf, .html, .md, .tex, .txt; mở .doc cũ; xuất PDF có chữ chọn được; gõ có IME; chế độ tối |
| GridCraft | 500+ hàm, mảng động, LET/LAMBDA/MAP/REDUCE, tham chiếu bảng có cấu trúc, PivotTable (lọc, nhóm ngày, show-values-as), 17 loại biểu đồ, định dạng có điều kiện, sparkline, kiểm tra dữ liệu, sắp xếp/lọc, Flash Fill, outline/subtotal, Goal Seek, Solver, form controls, chế độ Python trong thanh công thức; XLSX là định dạng gốc; đọc .xls, nhập XLSB/ODS; in, xuất PDF |
| DeckCraft | Slide master, 11 layout, 8 theme, 150+ hình, connector, chuyển cảnh (cả Morph), hiệu ứng vào/nhấn/ra/đường đi, presenter view, ghi chú, hẹn giờ, bút vẽ; mở/lưu .pptx, nhập .ppt; xuất PDF, PNG/JPEG; giải mã video H.264/HEVC/VP9/AV1, âm thanh Opus |
| PdfCraft | Đọc, sắp xếp, gộp, tách, bảo mật; bình luận; Fill & Sign; form AcroForm (cả JavaScript); che (redaction); tối ưu; đo đạc; sửa chữ; xuất Word/RTF; in |

### 2.2. Khoảng trống VietSoft phải tự làm

| Nhóm | Khoảng trống | App | Ghi chú |
|---|---|---|---|
| **Tiếng Việt** | Chính tả, ngữ pháp tiếng Việt | Word, Slide | craft-proof chưa có dữ liệu tiếng Việt |
| | Bảng mã Windows-1258, TCVN3, VNI khi mở CSV/văn bản cũ | Cell, Word, PDF | HuyNV99 đã kiểm chứng GridCraft thiếu tham số bảng mã (xem cột Technical của VietCell) |
| | Locale công thức tiếng Việt (dấu thập phân phẩy, dấu phân cách `;`) | Cell | GridCraft đã có cho tiếng Tây Ban Nha, Ba Lan nên có sẵn cơ chế |
| | Hàm đọc số thành chữ, sắp xếp theo tên, thứ tự chữ cái tiếng Việt | Cell | Xây mới |
| | Mẫu văn bản NĐ 30/2020, mẫu báo cáo của trường | Word | Xây mới (chủ yếu là nội dung mẫu) |
| | Ma trận kiểm thử bộ gõ Unikey/EVKey/OpenKey/ibus-bamboo | Tất cả | WordCraft có IME nhưng chưa có bằng chứng kiểm thử với bộ gõ Việt |
| **Kết nối** | Tài khoản, đăng nhập SSO, lưu đám mây, chia sẻ, cộng tác thời gian thực | Tất cả | ArtCraft cố ý không có cloud ("No cloud round-trips"). Đây là phần VietSoft phải xây nhiều nhất |
| **AI** | Trợ lý AI bên trong app | Tất cả | ArtCraft cho agent bên ngoài điều khiển qua MCP, nhưng không có trợ lý tích hợp. VietSoft tận dụng lớp lệnh này |
| **Quy chuẩn VN** | Ký số bằng CA Việt Nam (USB token PKCS#11, ký số từ xa), hiển thị chữ ký theo NĐ 30/2020 | PDF | Xây mới |
| **Thương hiệu** | Đổi tên, icon, bundle ID (`ai.storyteller.*`), trang About | Tất cả | Bắt buộc, xem mục 5 |

## 3. Các phương án kế thừa

| Phương án | Mô tả | Ưu | Nhược | Đánh giá |
|---|---|---|---|---|
| A. Xây từ đầu | Không dùng mã ArtCraft, chỉ tham khảo | Toàn quyền kiến trúc | Mất 1–2 năm mới bằng chỗ ArtCraft đang đứng; đội chủ yếu thực tập sinh | Loại |
| B. Hard fork | Sao chép một lần, phát triển riêng, không đồng bộ lại | Đơn giản lúc đầu | Mất toàn bộ cải tiến của upstream (họ ra hàng chục PR mỗi ngày) | Chỉ dùng khi upstream ngừng phát triển |
| **C. Soft fork (bản phân phối hạ nguồn)** | Theo dõi upstream, đồng bộ định kỳ; phần Việt hóa và cloud nằm ở crate riêng `vs-*`; đóng góp ngược phần dùng chung | Nhận cải tiến liên tục; patch nhỏ, dễ đồng bộ; xây quan hệ cộng đồng | Cần kỷ luật kiến trúc; tốn công merge hằng tuần | **Đề xuất** |
| D. Plugin trên bản gốc | Không fork, chỉ viết plugin | Ít công bảo trì nhất | ArtCraft chưa có API plugin công khai đủ sâu; không đổi được thương hiệu | Không khả thi lúc này |

**Đề xuất: Phương án C.** Chi tiết quyết định và hệ quả ở [ADR-0002](../02-nen-tang-chung/adr/ADR-0002-fork-artcraft-cho-office.md).

## 4. Quy tắc vận hành soft fork

1. **Cấu trúc nhánh:** `upstream/main` (gương của storytold) → `vietsoft/main` (upstream + bộ patch của VietSoft). Mỗi tuần một lần (thứ Hai), bot tạo PR merge upstream; PIC app review và chạy toàn bộ test + corpus tiếng Việt.
2. **Cô lập phần riêng:** Tính năng Việt Nam và cloud viết trong crate riêng (`vs-text-vi`, `vs-proof-vi`, `vs-sync`, `vs-auth`, `vs-ai`…). Sửa trực tiếp file của upstream chỉ khi cần "điểm móc" (hook), và mỗi chỗ sửa phải có comment `// VIETSOFT-PATCH: <lý do> <mã yêu cầu>`.
3. **Đóng góp ngược (upstream-first) khi:** thay đổi có ích chung, không gắn với FPT. Ví dụ: hỗ trợ bảng mã Windows-1258/TCVN3/VNI trong `craft-codepage`, locale công thức tiếng Việt, dữ liệu chính tả tiếng Việt cho `craft-proof`, sửa lỗi IME. Mỗi patch đóng góp ngược thành công là một patch VietSoft không phải bảo trì nữa.
4. **Giữ ở hạ nguồn khi:** gắn với F-Eco, cloud VietSoft, AI gateway, thương hiệu, mẫu biểu của FPT.
5. **Phương án dự phòng:** Nếu upstream ngừng hoạt động hoặc đổi license, VietSoft chuyển sang hard fork từ commit cuối cùng còn MIT/Apache-2.0. License đã cấp cho các phiên bản đã phát hành không thu hồi được.

## 5. Nghĩa vụ license và thương hiệu (checklist bắt buộc trước khi phát hành)

| # | Việc | Căn cứ |
|---|---|---|
| L1 | Giữ nguyên `LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `ATTRIBUTION.md` trong mã nguồn và trong gói cài (màn hình "Giấy phép bên thứ ba") | MIT; Apache-2.0 §4(a), §4(d) |
| L2 | File đã sửa phải có ghi chú rõ đã bị thay đổi | Apache-2.0 §4(b) |
| L3 | Không dùng tên, logo "ArtCraft", "GridCraft", "WordCraft"… cho sản phẩm VietSoft | Apache-2.0 §6 không cấp quyền thương hiệu |
| L4 | Đổi bundle ID (ví dụ `ai.storyteller.gridcraft` → tên miền của FPT), icon, trang About, URL cập nhật | Tránh nhầm lẫn và tránh cập nhật nhầm từ kênh của ArtCraft |
| L5 | Rà `ATTRIBUTION.md` của từng repo: font, icon, hình mẫu có license riêng (OFL, CC…) | Mỗi asset có điều kiện riêng |
| L6 | Tạo SBOM (CycloneDX) và chạy `cargo deny` cho license + lỗ hổng trên toàn bộ dependency | Yêu cầu T1 trong tầm nhìn |
| L7 | Tắt hoặc đổi kênh cập nhật `craft-update` sang máy chủ cập nhật của VietSoft | Bảo mật chuỗi cung ứng |

## 6. Học gì từ cách ArtCraft làm việc (ngoài mã nguồn)

Đây là phần mentor muốn đội "tham khảo triển khai". Những thực hành đáng copy:

| Thực hành của ArtCraft | VietSoft áp dụng thế nào |
|---|---|
| **Đo mức tương đương (parity) bằng công cụ:** `cargo xtask parity` sinh checklist lệnh ribbon; có file `function-parity.md`, `chart-parity.md`, `file-format-parity.md` | Mỗi PRD có bảng parity so với Office; báo cáo tiến độ bằng % parity thay vì "đang làm" |
| **Chỉ số "sẵn sàng cho công việc thật"** có trọng số, chia theo tầng người dùng (Essentials, Mainstream, Full) | Dùng đúng 3 tầng này để chốt MVP: MVP = đạt ≥ 80% tầng Essentials cho persona sinh viên |
| **Kiến trúc phân tầng kiểm tra tự động** (L0 core → L7 app; `cargo xtask layers`) | Crate `vs-*` phải khai báo tầng; CI chặn phụ thuộc ngược |
| **Mọi thao tác là một lệnh có ID** dùng chung cho ribbon, phím tắt, CLI, MCP | Trợ lý AI của VietSoft gọi lệnh qua lớp này, không viết lại logic; kiểm thử tự động cũng dùng lớp này |
| **Ảnh chụp UI từ test harness** (`ui_shot`) | Dùng cho kiểm thử hồi quy giao diện tiếng Việt (dấu bị cắt, font thiếu glyph) |
| **AGENTS.md / CLAUDE.md** quy định cho AI agent: clean-room, chính sách asset, "không bao giờ crash", cổng chất lượng | VietSoft viết `AGENTS.md` riêng cho mỗi repo, kèm cấu hình `openspec/config.yaml` |
| **Phát triển bằng AI agent có kiểm soát** | Kết hợp OpenSpec: spec → AI viết mã → người review → test theo scenario |
| **Corpus kiểm thử** (`photocraft-corpus`, thư mục `corpus/` trong WordCraft) | VietSoft xây corpus tài liệu tiếng Việt thật (mục M3 trong phân tích thị trường) |
| **Clean-room** (chỉ dựa trên đặc tả công khai và quan sát hành vi) | Áp dụng cho mọi phần reverse engineering của VietSoft |

## 7. Rủi ro khi dựa vào ArtCraft

| ID | Rủi ro | Khả năng | Ảnh hưởng | Giảm thiểu |
|---|---|---|---|---|
| R-ART-1 | Upstream thay đổi quá nhanh (mã AI sinh, hàng nghìn PR) gây xung đột merge liên tục | Cao | Trung bình | Cô lập crate `vs-*`; merge hằng tuần, không để dồn; đóng góp ngược để giảm patch |
| R-ART-2 | Chất lượng mã do AI sinh không đồng đều; lỗi tinh vi | Trung bình | Cao | Corpus kiểm thử riêng; fuzzing parser; review bảo mật mỗi lần merge upstream |
| R-ART-3 | Upstream ngừng phát triển hoặc đổi license | Thấp | Cao | Phương án hard fork; lưu gương mã nguồn nội bộ |
| R-ART-4 | Một commit upstream bị chèn mã độc (tấn công chuỗi cung ứng) | Thấp | Rất cao | Pin theo commit; review diff upstream; `cargo vet`; build tái lập được; ký bản phát hành bằng khóa của FPT |
| R-ART-5 | egui còn hạn chế về trợ năng (screen reader) và IME với bộ gõ tiếng Việt | Trung bình | Cao | Spike tuần 1 (ma trận bộ gõ); đóng góp sửa lỗi IME cho egui/winit nếu cần |
| R-ART-6 | wgpu gặp lỗi driver trên laptop cũ (README GridCraft ghi nhận crash với một số driver AMD, Intel UHD) | Trung bình | Cao với sinh viên dùng máy yếu | Kiểm thử trên phòng máy FPT; giữ đường dự phòng OpenGL/CPU |
| R-ART-7 | Thiếu tầng cloud/cộng tác, phải thiết kế thêm vào mô hình tài liệu vốn local-first | Chắc chắn | Cao | Thiết kế cộng tác theo thang L0–L3 (xem [ADR-0004](../02-nen-tang-chung/adr/ADR-0004-crdt-loro-cho-cong-tac.md)) |

## 8. Việc giao ngay cho PIC 4 app văn phòng (Sprint 0)

| # | Việc | PIC | Đầu ra | Definition of Done |
|---|---|---|---|---|
| A1 | Build từ mã nguồn và chạy app ArtCraft tương ứng trên Windows + một máy phòng lab | LamTHH, HuyNV99, LongTG, trinm94 | Ghi chú build, thời gian build, lỗi gặp | Chạy được bản desktop và bản web WASM; ảnh chụp màn hình |
| A2 | Đọc `ROADMAP.md`, `docs/gaps.md`, `docs/target-app-parity.md` của app; tóm tắt 1 trang | Như trên | `03-ung-dung/<app>/danh-gia-nen-tang.md` | Có danh sách 10 khoảng trống quan trọng nhất với persona sinh viên |
| A3 | Chạy 30 file thật trong corpus tiếng Việt, chấm điểm mở/hiển thị/lưu lại | Như trên | Bảng kết quả corpus | Mỗi file có điểm 0–3 và ảnh lỗi |
| A4 | Chạy ma trận bộ gõ tiếng Việt (xem [yêu cầu chung](../02-nen-tang-chung/02-yeu-cau-chung-nfr.md#3-ma-trận-kiểm-thử-bộ-gõ-tiếng-việt)) | Như trên | Bảng pass/fail | Đủ các ô bắt buộc của ma trận |
| A5 | Thử điều khiển app qua MCP/CLI bằng một AI agent (ví dụ: "tạo bảng điểm 30 sinh viên, tính trung bình") | Như trên | Video/ghi chú 1 trang | Mô tả được lớp lệnh có thể dùng cho trợ lý AI |
