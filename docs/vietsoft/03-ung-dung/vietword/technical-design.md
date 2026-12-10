# Phân tích kỹ thuật: VietWord

> **Theo [ADR-0013](../../02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) (10/12/2026): VietWord tự phát triển, không fork WordCraft.** Mọi chỗ ghi "upstream đã có", đường dẫn `crates/...` của WordCraft, "PR upstream" hay "vá vào upstream" trong tài liệu này đọc là *bản tham khảo đã làm thế này*: đội học cách làm rồi tự cài đặt trong crate `vw-*`/`vs-*`, không chép mã, không gửi PR upstream. Ước lượng effort dựa trên "có sẵn upstream" cần PIC làm lại.

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | WRD-TDD |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| PIC | LamTHH |
| BA | BA dự án |
| Người duyệt | Tech Lead |
| Trạng thái | Draft, cần PIC xác nhận các mục "Cần kiểm chứng" |
| Liên quan | [PRD](PRD.md), [spec](../../../../openspec/specs/vietword/spec.md), [change chính tả](../../../../openspec/changes/vietword-add-vietnamese-spellcheck/design.md), [ADR-0003 OOXML](../../02-nen-tang-chung/adr/ADR-0003-dinh-dang-file-ooxml-native.md), [ADR-0007 tiếng Việt](../../02-nen-tang-chung/adr/ADR-0007-xu-ly-tieng-viet.md) |
| Mã nguồn đã đọc | `storytold/wordcraft` commit `2f964f5` (07/12/2026, bản 0.20.2); `storytold/craft-libs` commit `a7472d3` (06/12/2026), các crate `proof`, `docx`, `pdf` |

Tài liệu này là phần "Technical" cho từng dòng tính năng VietWord trong sheet phân công. Mỗi nhóm tính năng có năm phần: upstream đã có gì (kèm đường dẫn file), phần OOXML liên quan, việc VietSoft phải làm, rủi ro, và cách kiểm thử. Cuối tài liệu là bảng task cho LamTHH.

Quy ước: **[Đã kiểm]** là điều đã đọc trực tiếp trong mã nguồn hoặc tài liệu upstream ở commit trên. **[Cần kiểm chứng]** là suy luận hoặc thông tin chưa xác minh, PIC phải chạy thử trước khi dùng làm căn cứ.

---

## 1. Tóm tắt cho Tech Lead

1. **Upstream lớn hơn số liệu cũ trong bộ tài liệu.** Ngày 07/12/2026 WordCraft có 421.684 dòng Rust (đếm `find crates apps xtask -name '*.rs' | xargs cat | wc -l`), 16 crate, 3 app. Bảng tính năng nội bộ của họ phủ 512/524 tính năng Word (97,7%). Họ tự đánh giá mức "sẵn sàng cho công việc thật" là ~63% (đo lại ngày 28/11/2026). Con số "~88.700 dòng, 855 test" trong [chiến lược fork](../../00-dinh-huong/03-artcraft-va-chien-luoc-fork.md) đã cũ và được sửa cùng đợt này. [Đã kiểm]
2. **Cả 8 nhóm tính năng trong sheet đều đã có bản chạy được ở upstream.** Khoảng trống thật nằm ở phần tiếng Việt và độ trung thực so với Word, không nằm ở việc thiếu lệnh:
   - Chính tả tiếng Việt: `craft-proof` mới chỉ nhận diện đoạn tiếng Việt để *tắt* gạch đỏ, chưa kiểm tra gì (`crates/proof/src/vi.rs`).
   - Sắp xếp tiếng Việt: bảng collation chung gộp `ă`, `â` vào `a` và `đ` vào `d` (`crates/doc/src/collate.rs`). Vì vậy sắp xếp bảng, chỉ mục và danh mục tài liệu tham khảo đều sai thứ tự chữ cái tiếng Việt.
   - Đọc số thành chữ tiếng Việt và định dạng ngày theo NĐ 30: chưa có.
   - Chuyển mã font cũ TCVN3/VNI: chưa có.
   - Kiểu trích dẫn theo quy định trường Việt Nam: chưa có. Các trường xếp tác giả người Việt theo *tên* và giữ nguyên thứ tự họ tên.
   - PDF/A: `craft-pdf` đã hỗ trợ PDF/A-2b nhưng `wordcraft-pdf` chưa nối ra giao diện.
   - Độ trung thực .docx: upstream tự ghi là chưa từng thử trên bộ file thật (gap #1, chặn beta), phân trang còn lệch Word (gap #4).
3. **Công thức toán đã có** (OMML, bố cục OpenType MATH, nhập LaTeX trong `crates/doc/src/math_latex.rs`). Câu hỏi WQ4 trong PRD được trả lời là "có". WRD-F3.4 chuyển từ "xây mới" sang "có sẵn", rủi ro WRD-R3 giảm. [Đã kiểm]
4. **Chính tả cần đổi kiến trúc trước khi thêm tầng ngữ cảnh.** Hiện chính tả chạy trong đường layout, trên luồng giao diện. Upstream ghi việc "đưa proofing ra khỏi luồng UI" vẫn đang mở (#3613). Tầng ngữ cảnh tiếng Việt (n-gram) chậm hơn tra từ điển nhiều lần, nên phải chạy ở luồng nền ngay từ đầu.
5. **`craft-proof` không có cơ chế plug-in.** Ngôn ngữ được chọn bằng `enum ProofLang` và một mảng tĩnh `LANGUAGES: [Language; 14]` chứa con trỏ hàm. Muốn thêm tiếng Việt mà không fork lâu dài thì cần một PR upstream nhỏ: thêm biến thể `ProofLang::Vi` và một điểm đăng ký engine ngoài. Câu hỏi D-Q2 của change chính tả được trả lời ở §5.5.
6. **Nguồn dữ liệu chính tả:** các từ điển Hunspell tiếng Việt phổ biến đều có license copyleft (GPL-2.0, GPL-3.0 hoặc LGPL-3.0 tùy bản đóng gói), nên không nhúng được vào bản phát hành MIT/Apache. Quy tắc của ArtCraft còn cấm người đóng góp đọc mã GPL (`AGENTS.md` mục 23). VietSoft nên tự dựng từ điển từ văn bản quy phạm pháp luật, loại văn bản không thuộc đối tượng bảo hộ quyền tác giả.

**Ước lượng tổng** cho phần VietSoft phải làm trong 8 nhóm tính năng: khoảng 115–160 ngày công, chưa gồm cloud, AI và mẫu NĐ 30 (chi tiết ở §8). Phần nặng nhất là chính tả (45–60 ngày công) và bộ corpus kiểm tra độ trung thực (20–30 ngày công).

---

## 2. Kiến trúc WordCraft cần nắm trước khi sửa

### 2.1 Các tầng

Nguồn: `docs/architecture.md`, `Cargo.toml`. [Đã kiểm]

| Tầng | Crate | Việc | VietSoft cắm vào đâu |
|---|---|---|---|
| L0 | `geom` | Đơn vị (pt, twip, EMU), hình chữ nhật | |
| L1 | `doc` | Mô hình tài liệu: đoạn, run, bảng, section, style, numbering, field, ghi chú, bình luận, revision, công thức; thao tác sửa; bidi; collation | `collate.rs` thêm bảng `vi`; hàm đọc số `NumFormat` |
| L1 | `fonts` | Cơ sở dữ liệu font, shaping HarfRust, bảng thay thế font của Word | `word.rs` bảng thay thế font `.VnTime`, `VNI-*` |
| L1 (ngoài) | `craft-proof` (alias `wordcraft-proof`) | Chính tả, ngữ pháp, gạch nối theo ngôn ngữ | Điểm nối `ProofLang::Vi` → crate `vs-proof-vi` |
| L2 | `docx`, `docbin`, `formats` | Đọc/ghi .docx, đọc .doc, TXT/MD/HTML/RTF/ODT/LaTeX | Bước chuyển mã TCVN3/VNI sau khi đọc |
| L2 | `layout` | Ngắt dòng, ngắt trang, bảng, header/footer, ghi chú, danh sách hiển thị | `para/proof.rs` (đường chính tả) |
| L3 | `pdf`, `render` | Xuất PDF qua krilla/craft-pdf; vẽ raster bằng vello_cpu | Tùy chọn PDF/A |
| L4 | `engine` | `Session`, undo, đăng ký lệnh (`cmd/`), mở/lưu file | Lệnh mới của VietSoft đăng ký ở đây |
| L5 | `mcp`, `zotero` | MCP server, giao thức Zotero | |
| L6 | `ui-egui` | Ribbon, hộp thoại, canvas, i18n | Chỉ phần giao diện |

`cargo xtask layers` chặn phụ thuộc ngược tầng. Mọi crate `vs-*` phải được khai báo tầng rõ ràng: `vs-text-vi` và `vs-proof-vi` ở L1, `vs-cloud` ở L5, không crate nào dưới L6 được phụ thuộc egui.

### 2.2 Mô hình dữ liệu và luồng xử lý

- **Đoạn văn** (`crates/doc/src/para.rs`): `Paragraph { text: String, runs: Vec<Run>, props, mark, objects, section }`. Chữ của cả đoạn nằm trong một `String` UTF-8. Mỗi run là một khoảng byte kèm `CharProps`. Hình, field, ghi chú, mốc bình luận là `InlineObject` đặt tại một vị trí byte. Mọi xử lý tiếng Việt (chính tả, tìm không dấu, chuyển mã) đều làm việc trên offset byte của `text`, nên cần bảng ánh xạ offset khi biến đổi chuỗi (xem §3.1). [Đã kiểm]
- **Lệnh:** mọi hành động người dùng là một command id chạy qua `Session::run`. Ribbon, phím tắt, CLI, MCP đều gọi cùng đường này. `Session::run` chụp snapshot để undo (khối dùng `Arc` nên chụp rẻ) và bắt panic để khôi phục tài liệu. Tính năng VietSoft phải là lệnh đăng ký trong `engine/src/cmd/`, không sửa trạng thái trực tiếp từ panel (`AGENTS.md` mục 14). [Đã kiểm]
- **Layout tăng dần:** một lần sửa chỉ layout lại phần thay đổi, đo được 1,4 ms trên tài liệu 188 trang (06/10/2026). Đây là căn cứ để giữ PLT-NFR-02 (độ trễ gõ p95 ≤ 16 ms), với điều kiện không chèn việc nặng vào đường này. [Đã kiểm, số đo của upstream]
- **Giữ nguyên phần không hiểu** (`crates/doc/src/kept.rs`): mỗi đoạn giữ XML gốc kèm dấu vân tay. Nếu đoạn chưa bị sửa, trình ghi xuất lại đúng XML gốc. Phần (part) không mô hình hóa được chép nguyên (`craft-docx/src/read/embed.rs`, `unmodelled_roots`). Cơ chế này đáp ứng yêu cầu pass-through của WRD-F10.1. [Đã kiểm]
- **Lưu an toàn** (`crates/engine/src/io/safe_save.rs`): ghi ra file tạm cùng thư mục, đồng bộ đĩa rồi mới thay file đích. Lỗi trước bước thay thì file gốc còn nguyên. [Đã kiểm]

### 2.3 Quy tắc upstream ảnh hưởng tới cách VietSoft làm

Trích `AGENTS.md` của WordCraft (chuẩn chung của mọi repo ArtCraft):

| Quy tắc | Hệ quả cho VietSoft |
|---|---|
| Không đọc mã GPL/LGPL/AGPL (mục 23) | Không lấy dữ liệu từ điển Hunspell tiếng Việt bản GPL để đóng góp upstream. Kỹ sư làm phần đóng góp upstream không mở mã LibreOffice. |
| Người vận hành phần mềm độc quyền chỉ được viết đặc tả hành vi; người viết mã không vận hành phần mềm đó (mục 23) | Quan sát Word để so sánh phải do một người (QA hoặc BA) làm và ghi thành đặc tả. Người viết mã chỉ đọc đặc tả. Áp dụng cho corpus so trang (§7). |
| Không dùng tên thương hiệu của hãng khác cho tính năng (mục 22) | Không đặt tên tính năng là "Track Changes", "Copilot"… trong giao diện. Tên tiếng Việt tự đặt: "Theo dõi thay đổi" dùng được vì là mô tả thông thường. |
| Không `unsafe` (workspace cấm) | `vs-*` cũng đặt `#![forbid(unsafe_code)]` để giữ khả năng đóng góp ngược. |
| Dependency mới phải có license trong danh sách cho phép | Kiểm tra license của `fst`, `hayagriva` với `standards/licences.md` của craft-contrib trước khi đề xuất PR upstream. |

---

## 3. Đường xử lý tiếng Việt dùng chung cho mọi tính năng

### 3.1 Chuẩn hóa Unicode và ánh xạ offset

- **Không tự chuẩn hóa khi mở file.** Tài liệu Word có thể chứa chữ dựng sẵn (NFC) lẫn chữ tổ hợp (NFD, ví dụ dán từ PDF hoặc từ macOS). Nếu chuẩn hóa khi mở, mọi đoạn bị đổi sẽ mất XML gốc (`kept.rs` so vân tay) và file lưu ra khác file vào dù người dùng chưa sửa gì.
- **Chuẩn hóa ở chỗ cần so sánh:** chính tả, tìm kiếm, so sánh tài liệu và sắp xếp đều làm trên bản gấp (fold) do `vs-text-vi::normalize` tạo ra, kèm `Vec<u32>` ánh xạ offset bản gấp về offset gốc. Kết quả (vị trí gạch chân, vùng tìm thấy) được ánh xạ ngược trước khi trả về engine.
- **Chuẩn hóa khi gõ và dán:** chữ mới chèn vào được chuyển sang NFC. Có lệnh riêng "Chuẩn hóa Unicode toàn tài liệu" (một bước undo) cho người cần.
- **Kiểm thử thuộc tính (proptest):** với mọi chuỗi, `fold` không làm hỏng ranh giới cụm ký tự, ánh xạ offset đơn điệu, và `normalize(normalize(x)) == normalize(x)`.

### 3.2 Gõ tiếng Việt (IME)

| Bộ gõ | Cơ chế gửi chữ | WordCraft hỗ trợ | Rủi ro cần thử |
|---|---|---|---|
| Unikey, EVKey (Windows) | Hook bàn phím, gửi phím Backspace rồi gửi chữ có dấu, không dùng vùng soạn (composition) | Xử lý như phím gõ bình thường | AutoCorrect và dấu nháy thông minh chen vào giữa chuỗi Backspace; mỗi Backspace thành một bước undo riêng; khi bật theo dõi thay đổi, Backspace xóa chính chữ mình vừa chèn phải xóa hẳn, không để lại dấu xóa (Word xử lý như vậy) [Cần kiểm chứng] |
| Bộ gõ Telex/VNI có sẵn của macOS | Văn bản đánh dấu (marked text, có gạch chân) | Có: vẽ vùng soạn tại con trỏ, cửa sổ ứng viên theo con trỏ IME (`docs/typing-parity.md`) [Đã kiểm] | Vùng soạn khi đang có gạch chân chính tả; vùng soạn bị hủy khi tự lưu |
| IBus-Bamboo, Fcitx5-Unikey (Linux) | Preedit hoặc sửa văn bản xung quanh (surrounding text), tùy cấu hình | Có `DeleteSurrounding` đếm theo ký tự hoặc byte [Đã kiểm] | Trên X11, đòi focus mỗi khung hình làm reset XIM (upstream đã sửa, #2986) |
| Gboard, Laban Key (bản web trên di động) | Composing text và `deleteSurroundingText` | Ô nhập ẩn của bản web xử lý xóa/thay thế [Đã kiểm] | Chưa kiểm tra trên trình duyệt thật, upstream tự ghi |

Ma trận I1–I12 × C1–C14 trong [yêu cầu chung §3](../../02-nen-tang-chung/02-yeu-cau-chung-nfr.md#3-ma-trận-kiểm-thử-bộ-gõ-tiếng-việt) là bài kiểm tra bắt buộc. Cần thêm ba ca riêng cho VietWord:
- C15: gõ Unikey khi bật theo dõi thay đổi.
- C16: gõ trong ô bảng có văn bản tiếng Việt dài.
- C17: gõ trong chú thích cuối trang.

### 3.3 Font, shaping, ngắt dòng

- **Shaping:** HarfRust (bản Rust của HarfBuzz) xử lý dấu chồng (ế, ặ, ỡ) bằng bảng GPOS/mark khi font không có glyph dựng sẵn. Font thiếu glyph tiếng Việt sẽ rơi sang font dự phòng giữa chừng một chữ, làm chữ "lệch nét". Mỗi font thay thế phải được kiểm tra độ phủ đủ 134 chữ cái có dấu (67 thường, 67 hoa). [Cần kiểm chứng cho Carlito, Caladea]
- **Bảng thay thế font** (`crates/fonts/src/word.rs`): đã có Liberation/Tinos cho Times New Roman, Arimo cho Arial, Carlito cho Calibri, Caladea cho Cambria. Hậu tố `" (vietnamese)"` trong tên font kiểu cũ đã được bỏ khi tra. Chưa có thay thế tương thích số đo cho **Aptos**, font mặc định của Microsoft 365 bản mới (gap #4). Bài của sinh viên dùng Word mới sẽ lệch trang. [Đã kiểm]
- **Ngắt dòng:** `unicode-linebreak` (UAX #14). Tiếng Việt viết cách theo âm tiết nên ngắt dòng ở khoảng trắng là đủ. Upstream đã tắt gạch nối tự động cho đoạn tiếng Việt (`crates/layout/src/para/justify.rs`, dùng `looks_vietnamese` và `is_vietnamese_word`). [Đã kiểm]
- **Căn đều hai bên:** chỉ giãn khoảng trắng. Văn bản tiếng Việt có nhiều khoảng trắng hơn tiếng Anh nên giãn đều tốt hơn, không cần thuật toán riêng.

### 3.4 Thẻ ngôn ngữ `w:lang`

Word gán ngôn ngữ cho chữ theo bố cục bàn phím đang bật. Người dùng Unikey thường để bàn phím English (US), nên chữ tiếng Việt bị gắn `en-US`. Upstream bù bằng hàm nhận diện `looks_vietnamese`: đoạn có từ hai từ mang chữ cái chỉ tiếng Việt có (ơ, ư, ĩ, ũ, nguyên âm có dấu thanh trong khối Latin Extended Additional) và các từ đó chiếm ít nhất 1/6 số từ thì coi là tiếng Việt. Bản build VietSoft cần thêm hai việc:
- Đặt ngôn ngữ soạn thảo mặc định là `vi-VN`. Lệnh "Set As Default" đã lưu được vào tùy chọn người dùng (#2882).
- Khi có `ProofLang::Vi`, đổi một dòng trong `check_text_once` (`crates/proof/src/lib.rs`): đoạn nhận diện là tiếng Việt thì gán `Vi`, không gán `Other` (không kiểm tra) như hiện nay.

---

## 4. Phân tích theo nhóm tính năng (ứng với các dòng trong sheet)

### 4.1 Soạn và định dạng văn bản (WRD-F1.1–F1.4, F5.6)

**Upstream đã có** [Đã kiểm]
- Thuộc tính ký tự và đoạn: `crates/doc/src/props/char_props.rs`, `para_props.rs`. Chuỗi kế thừa trong `crates/doc/src/resolve.rs`: mặc định tài liệu → chuỗi style đoạn → chuỗi style ký tự → định dạng trực tiếp.
- Upstream tự chấm: gõ/chọn/clipboard/undo/tìm 85%, định dạng ký tự và đoạn 84%, danh sách 78% (`docs/target-app-parity.md`).
- Tìm và thay thế có biểu thức chính quy (`engine/src/cmd/find_pattern.rs`), Advanced Find. Dấu nháy thẳng khớp với nháy cong.
- Danh sách 9 cấp (`crates/doc/src/numbering.rs`), có `w:lvlOverride`, khởi động lại số. Upstream ghi còn thiếu: hộp thoại "Define New Multilevel List" chưa đủ sâu, list style, các trường hợp biên của đánh số kiểu pháp lý (legal numbering).

**OOXML liên quan**
- `w:rPr`: `w:rFonts` (`w:ascii`, `w:hAnsi`, `w:eastAsia`, `w:cs`, `w:hint`). Chữ tiếng Việt nằm trong dải `hAnsi`. `w:lang w:val="vi-VN"`. Cỡ chữ `w:sz` tính bằng nửa point (13 pt là `26`).
- `w:pPr`: `w:spacing` (`w:line`, `w:lineRule`), `w:ind` (`w:firstLine`), `w:jc w:val="both"`.
- Đánh số chương: `w:abstractNum` gồm các `w:lvl`, mỗi cấp có `w:lvlText` (ví dụ `"Chương %1."`, `"%1.%2."`, `"%1.%2.%3."`), `w:pStyle` gắn cấp với Heading, `w:lvlRestart`, và `w:isLgl`. `w:isLgl` cần cho mẫu "CHƯƠNG I" ở cấp 1 nhưng "1.1" ở cấp 2: thiếu nó, Word hiển thị "I.1".

**VietSoft phải làm**

| Việc | Chi tiết kỹ thuật | Nguồn |
|---|---|---|
| Danh sách đa cấp gắn Heading cho báo cáo | Định nghĩa sẵn trong mẫu FPT. Kiểm tra `isLgl`, khởi động lại cấp 2 khi sang chương mới, số chương La Mã và Ả Rập | V |
| Tìm không dấu | `vs-text-vi::fold`: NFD, bỏ dấu thanh và dấu mũ/móc, `đ`→`d`, giữ bảng offset. Hộp thoại Find có ô "Phân biệt dấu" (mặc định tắt khi người dùng gõ chữ không dấu). Biểu thức chính quy chạy trên bản gấp, kết quả ánh xạ về offset gốc. Thay thế ghi vào văn bản gốc | V |
| Đếm từ | Word đếm theo khoảng trắng, tức là với tiếng Việt Word đếm **âm tiết**. Giữ nguyên con số này (giảng viên so với Word, field `NUMWORDS` phải khớp). Hộp thoại hiển thị thêm "Số từ (ước lượng theo tách từ)" và ghi rõ nhãn để không gây hiểu nhầm | V |

**Rủi ro:** tìm không dấu trên tài liệu dài. Bản gấp tính một lần cho mỗi đoạn và lưu đệm theo bộ đếm thay đổi của đoạn (`Paragraph` đã có change counter cho cache).

**Kiểm thử:** 30 cặp truy vấn/kết quả (ví dụ "nguyen" khớp "Nguyễn", "duong" khớp "đường", không khớp "dương" khi bật phân biệt dấu); proptest cho ánh xạ offset; đếm từ so với Word trên 10 tài liệu corpus.

### 4.2 Kiểu (style) và mục lục tự động (WRD-F2.1–F2.4)

**Upstream đã có** [Đã kiểm]
- Style đoạn, ký tự, bảng, style liên kết, chuỗi "based on", bộ style dựng sẵn (`crates/doc/src/styles.rs`), Manage Styles, Style Inspector. Upstream chấm 77%.
- Mục lục là field cập nhật được (`engine/src/cmd/references/toc.rs`, 701 dòng), đọc các switch `\o \u \t \f \n \p \h`. Danh mục hình/bảng đọc `\c \a \n \p` với nhãn chú thích bất kỳ.
- Field `STYLEREF`, `SEQ`, `PAGEREF` có trong danh sách field được tính (`crates/layout/src/fields.rs`).

**OOXML liên quan**
- `word/styles.xml`: `w:style w:styleId="Heading1"` với `w:name w:val="heading 1"`. Word nhận diện style dựng sẵn qua **tên tiếng Anh**. Word bản tiếng Việt chỉ đổi tên hiển thị.
- Mục lục: `{ TOC \o "1-3" \h \z \u }`, thường bọc trong `w:sdt` có `w:docPartGallery w:val="Table of Contents"`. Số trang trong mục lục là kết quả lưu sẵn (cached), tính từ layout.
- Chú thích hình kèm số chương: `Hình { STYLEREF 1 \s }.{ SEQ Hình \* ARABIC \s 1 }`, vùng số được bọc bookmark ẩn `_Ref…` để tham chiếu chéo.

**VietSoft phải làm**

| Việc | Chi tiết kỹ thuật | Nguồn |
|---|---|---|
| Bộ style tiếng Việt | **Không** tạo style mới tên "Tiêu đề 1". Giữ `w:name="heading 1"`, chỉ dịch tên hiển thị qua catalog giao diện. Tạo style riêng sẽ làm `TOC \o` và Word ở máy khác không nhận ra cấp đề mục. Style riêng của VietSoft (Nội dung báo cáo, Chú thích hình) dùng tiền tố `VS` trong `styleId` | V |
| Nhãn chú thích mặc định | "Hình", "Bảng", "Biểu đồ", "Công thức". Nhãn được lưu dạng chữ trong tài liệu nên không phụ thuộc ngôn ngữ giao diện của người mở | V |
| Cập nhật mục lục ổn định | Chèn hoặc cập nhật mục lục làm đổi số trang, nên phải lặp: layout, tính số trang, cập nhật, layout lại, tối đa 3 vòng hoặc tới khi số trang không đổi. Kiểm tra upstream đã lặp chưa [Cần kiểm chứng] | C |

**Rủi ro:** số trang trong mục lục lệch so với Word vì phân trang khác (gap #4). Đây là lỗi giảng viên thấy ngay. Chỉ tiêu WRD-NFR-06 và corpus §7 dùng để đo.

**Kiểm thử:** mẫu FPT có 5 chương, 20 hình, 10 bảng. Cập nhật mục lục, danh mục hình, danh mục bảng rồi so số trang từng mục với bản Word tham chiếu (do người vận hành Word ghi lại theo §2.3).

### 4.3 Bảng, hình ảnh, hình vẽ (WRD-F3.1–F3.5)

**Upstream đã có** [Đã kiểm]
- **Bảng** (78%): gộp/tách ô, style bảng (lưu style tự tạo vào .docx), bảng nổi, hàng tách qua trang, lặp hàng tiêu đề, sắp xếp, công thức, vẽ bảng bằng bút, bảng lồng tối đa 18 cấp. Thiếu: chia sẻ độ rộng khi trộn chiều rộng tuyệt đối và phần trăm.
- **Hình, shape, text box, WordArt** (64%): chèn, cắt, tô màu lại, đặt nổi như Word, bao chữ (vuông, chặt, trên-dưới, sau/trước chữ, theo đường viền), xoay tự do, text box VML, text box liên kết.
- **Biểu đồ, SmartArt** (30%): sửa được biểu đồ do WordCraft tạo. Biểu đồ từ Word chỉ đọc, không sửa được workbook nhúng.
- **Công thức** (78%): OMML đọc/ghi, bố cục OpenType MATH, trình soạn tại chỗ, tab Equation, nhập LaTeX (`crates/doc/src/math_latex.rs`).

**OOXML liên quan**
- Bảng: `w:tbl` > `w:tblPr` (`w:tblLayout`, `w:tblW`), `w:tblGrid/w:gridCol`, `w:tcPr` (`w:gridSpan`, `w:vMerge w:val="restart"` rồi các ô `w:vMerge` tiếp nối), `w:trPr` (`w:tblHeader`, `w:cantSplit`).
- Hình: `w:drawing` > `wp:inline` hoặc `wp:anchor` (`wp:positionH/V relativeFrom`, `wp:wrapSquare|wrapTight|wrapTopAndBottom|wrapNone`, `behindDoc`) > `a:graphic` > `pic:pic` > `a:blip r:embed`. Shape và text box: `wps:wsp`, thường kèm `mc:AlternateContent` với bản dự phòng VML.
- Nhúng bảng tính: `w:object` + `o:OLEObject ProgID="Excel.Sheet.12"` + gói nhúng trong `word/embeddings/`. Biểu đồ: part `chart` + `c:externalData`.

**VietSoft phải làm**

| Việc | Chi tiết kỹ thuật | Nguồn |
|---|---|---|
| Sắp xếp bảng theo tiếng Việt | Thêm bảng `vi` vào `crates/doc/src/collate.rs` (đóng góp upstream). Thứ tự chữ cái: a ă â b c d đ e ê g h i k l m n o ô ơ p q r s t u ư v x y. `ă`, `â`, `đ`, `ê`, `ô`, `ơ`, `ư` là **chữ cái riêng**, phải có trọng số chính (primary). Dấu thanh là trọng số phụ (secondary) theo thứ tự ngang, huyền, hỏi, ngã, sắc, nặng. Chữ ghép (ch, ng, nh…) không tách thành chữ cái riêng. Hiện bảng chung xếp "Đặng" lẫn với "Dương" và "Ân" lẫn với "An" | M (upstream-first) |
| Dấu thập phân | `crates/doc/src/locale_number.rs` đã xếp `vi` vào nhóm dấu phẩy thập phân cho công thức bảng và sắp xếp số. Chỉ cần kiểm thử [Đã kiểm] | C |
| Công thức toán | Không xây mới. Chạy thử 20 công thức điển hình của sinh viên kỹ thuật (tích phân, ma trận, hệ phương trình) và kiểm tra Word mở lại được | C |
| Nhúng bảng/biểu đồ VietCell (F3.5, GA) | Lưu OLE chuẩn với ảnh xem trước để Word vẫn hiển thị được. Thêm part `customXml` chứa id tài liệu VietCell trên cloud để cập nhật liên kết. Không phụ thuộc vào việc upstream sửa được workbook nhúng | M |

**Rủi ro:** thuật toán tự co giãn bảng (autofit) khác Word làm lệch trang. Bảng nhiều chữ tiếng Việt dài ảnh hưởng nhiều nhất.

**Kiểm thử:** sắp xếp danh sách 200 họ tên người Việt so với đáp án do BA lập tay; corpus có ít nhất 10 tài liệu nhiều bảng gộp ô.

### 4.4 Đầu trang, chân trang, số trang (WRD-F4.1–F4.4)

**Upstream đã có** [Đã kiểm]
- `crates/doc/src/section.rs` (1.118 dòng): khổ giấy, cột, header/footer trang đầu/chẵn/lẻ, "Link to previous", định dạng số trang và số bắt đầu (La Mã, chữ cái; #5855). Có sẵn `NumFormat::VietnameseCounting` (một, hai, ba…).
- Field `PAGE`, `NUMPAGES`, `SECTIONPAGES` (đã tính trang của section liên tục dùng chung). Layout header/footer: `crates/layout/src/headers.rs`.
- Upstream chấm 74% cho nhóm header/footer/số trang/field.

**OOXML liên quan**
- `w:sectPr` nằm trong `w:pPr` của đoạn cuối mỗi section. Section cuối nằm trong `w:body`.
- Header/footer: `w:headerReference w:type="default|first|even" r:id`. `w:titlePg` bật trang đầu khác. `w:evenAndOddHeaders` khai báo trong `settings.xml`.
- `w:pgNumType w:fmt="lowerRoman" w:start="1"`.
- Khổ A4: `w:pgSz w:w="11906" w:h="16838"`. Lề `w:pgMar` tính bằng twip (1 mm ≈ 56,7 twip).

**Hai mẫu bố cục cần dựng sẵn**

| Mẫu | Cấu trúc section | Ghi chú |
|---|---|---|
| Báo cáo/đồ án FPT | S1 bìa (không số, `titlePg`); S2 phần mở đầu (lời cam đoan, mục lục) số `lowerRoman` từ i; S3 trở đi là nội dung, số `decimal` bắt đầu từ 1, tắt "Link to previous" | Mẫu cụ thể chờ trả lời WQ1 |
| Văn bản hành chính NĐ 30/2020 | Một section. A4. Lề trên và dưới 20–25 mm (1134–1417 twip), trái 30–35 mm (1701–1984), phải 15–20 mm (850–1134). Times New Roman, phần lời văn 13–14 pt. Số trang chữ số Ả Rập, cỡ 13–14, đặt **giữa, trong lề trên** (tức là header, không phải footer), không hiện ở trang đầu (`titlePg` với header trang đầu rỗng) | Theo Phụ lục I NĐ 30/2020; đối chiếu bản Công báo trước khi chốt mẫu |

**VietSoft phải làm**
- Dựng hai mẫu trên dưới dạng `.dotx`.
- Thêm lệnh "Đánh số trang kiểu báo cáo": tự chia section tại đề mục cấp 1 đầu tiên và đặt định dạng số cho từng phần. Lệnh này chỉ gọi các lệnh section có sẵn, không thêm logic layout.
- Bộ kiểm tra thể thức NĐ 30 (WRD-F9.2) đọc `w:sectPr`, `w:pgMar`, `w:rFonts`, `w:sz` và vị trí field `PAGE`. Phần này thuộc E9 nhưng dùng chung dữ liệu với nhóm này.

**Kiểm thử:** mở bằng Word bản tham chiếu, so vị trí số trang và định dạng số từng section; kiểm tra "Link to previous" không bị bật lại sau khi lưu.

### 4.5 Kiểm tra chính tả tiếng Việt và tiếng Anh (WRD-F5.1–F5.5)

**Upstream đã có** [Đã kiểm]
- `craft-proof` (craft-libs `crates/proof`). Ngôn ngữ của từng run lấy từ `w:lang` qua `ProofLang::from_tag`. Tiếng Anh tra từ điển SCOWL 2026 cộng danh sách từ hiện đại bổ sung, gợi ý theo khoảng cách sửa, kèm vài luật ngữ pháp rẻ (lặp từ, a/an, chữ hoa đầu câu, khoảng trắng). Các ngôn ngữ khác dùng từ điển Hunspell cài trên máy hoặc gói ngôn ngữ (Language pack).
- **Tiếng Việt:** chỉ có `vi.rs` (39 dòng). Module này nhận diện đoạn tiếng Việt để *không* gạch đỏ theo từ điển tiếng Anh. Chú thích trong mã ghi rõ chưa có công cụ kiểm tra tiếng Việt.
- Giao diện API: `check_text_with(text, spans, opts, grammar, list_item) -> Vec<Issue>`. `Issue { start, end, kind: Spelling|Grammar, message, suggestions, lang }`. Từ điển người dùng: `add_word`, `remove_word`, `ignore_word`, `load/save_user_dictionary`, và `dictionary_generation()` tăng mỗi khi từ điển đổi để bỏ cache.
- Đường gọi trong layout: `crates/layout/src/para/proof.rs`. Mỗi run thành một `ProofRun { range, lang, skip }`. Run bị bỏ qua khi có "Do not check spelling", chữ ẩn hoặc hyperlink. Đoạn dài hơn 100.000 byte không kiểm tra.
- **Chạy trên luồng giao diện:** gap #3 của upstream ghi "proofing off the UI thread" vẫn còn mở (#3613).

**Trả lời D-Q2 (change chính tả): `craft-proof` kiểm tra từng từ hay cả cụm?**
- *Chính tả* chạy từng từ: `spelling_issues` tách từ bằng `words()` rồi gọi `is_correct` của ngôn ngữ ứng với chữ cái đầu của từ.
- *Ngữ pháp* nhận **cả đoạn văn**: con trỏ hàm `grammar: fn(&str, ProofLang, bool) -> Vec<Issue>` trong `struct Language` (`languages.rs`), báo lỗi trong vùng của ngôn ngữ đó.
- Kết luận: tầng 3 (ngữ cảnh, ví dụ "sử lý" gồm hai âm tiết đều hợp lệ nhưng ghép sai) cài được vào điểm `grammar` của tiếng Việt. Lỗi trả về vẫn mang `kind: Spelling` và trải trên cả hai âm tiết để hiện gạch đỏ kèm gợi ý "xử lý".

**Điểm nối với `vs-proof-vi`: ba phương án**

| Phương án | Cách làm | Ưu | Nhược | Đề xuất |
|---|---|---|---|---|
| A. PR upstream thêm điểm đăng ký | Thêm `ProofLang::Vi` và một mục trong `LANGUAGES`. Các con trỏ hàm của mục này gọi vào một engine đăng ký lúc khởi động (`OnceLock<&'static dyn ExternalProofer>`). Không có engine thì giữ hành vi hiện tại (không gạch) | Fork không phải vá `craft-proof`. Engine tiếng Việt nằm trong repo VietSoft. Cộng đồng ArtCraft cũng dùng được | Cần upstream đồng ý, phải theo quy trình RFC nếu họ coi đây là API mới | **Chọn** |
| B. Gói ngôn ngữ Hunspell | Phát hành từ điển âm tiết dạng `.aff/.dic`, nạp qua `ProofLang::Pack` | Không cần sửa mã | Chỉ làm được tầng 1. Từ điển Hunspell tiếng Việt có sẵn đều là copyleft | Không chọn, chỉ là phương án dự phòng |
| C. Vá trong fork | Sửa thẳng `craft-proof` trong nhánh VietSoft | Nhanh | Mỗi lần nâng `rev` của craft-libs phải vá lại (craft-libs đổi `rev` thường xuyên) | Chỉ dùng tạm khi PR A chưa được nhận |

**Ba tầng kiểm tra** (chi tiết thuật toán ở [design.md của change](../../../../openspec/changes/vietword-add-vietnamese-spellcheck/design.md))

| Tầng | Kỹ thuật | Chi phí | Chạy ở đâu |
|---|---|---|---|
| 1. Âm tiết | Máy trạng thái hữu hạn theo cấu trúc âm tiết: phụ âm đầu (gồm gi, qu, ngh), âm đệm o/u, âm chính, âm cuối (p t c ch m n ng nh i/y o/u). Ràng buộc thanh: âm cuối p, t, c, ch chỉ đi với thanh sắc hoặc nặng. Luật chính tả: k đứng trước i/e/ê/y, gh và ngh đứng trước i/e/ê, q luôn đi với u. Chấp nhận cả hai kiểu bỏ dấu (hoà/hòa) | Vài trăm ns mỗi âm tiết | Cùng luồng với layout được |
| 2. Từ điển | Từ điển từ ghép dạng FST (crate `fst`, MIT, tùy chọn kép với Unlicense). Bảng cặp dễ nhầm s/x, tr/ch, d/gi/r, l/n, hỏi/ngã, i/y lưu dạng dữ liệu. Gợi ý xếp hạng theo tần suất | Vài µs mỗi từ | Luồng nền |
| 3. Ngữ cảnh | Mô hình n-gram âm tiết nhỏ, lượng tử hóa, tự huấn luyện. Không dùng KenLM (LGPL) | Hàng chục µs mỗi cụm | Bắt buộc luồng nền |

**Việc phải làm về luồng xử lý.** Hiện kết quả chính tả được tính khi layout đoạn, trên luồng giao diện. Đề xuất:
- Layout chỉ đọc kết quả có sẵn trong cache, khóa là `(id đoạn, bộ đếm thay đổi, dictionary_generation)`. Chưa có kết quả thì vẽ không gạch.
- Một luồng nền nhận hàng đợi đoạn cần kiểm tra, ưu tiên đoạn đang hiện trên màn hình. Làm xong thì gửi kết quả về và yêu cầu vẽ lại.
- Debounce 300 ms sau phím gõ cuối cùng. Riêng tầng 1 cho đoạn đang gõ có thể chạy ngay trên luồng chính vì rẻ.
- Đây là thay đổi chung có lợi cho mọi ngôn ngữ, nên đề xuất làm cùng issue #3613 của upstream thay vì làm riêng.

**Dữ liệu từ điển.** Các bản đóng gói từ điển Hunspell tiếng Việt (bản gốc hunspell-vi, gói npm `dictionary-vi`, gói của Fedora/Arch/FreeBSD) đều mang GPL-2.0, GPL-3.0 hoặc LGPL-3.0. Mozilla từng gỡ từ điển tiếng Việt khỏi cây mã vì không tương thích license. Đề xuất cho VI-4: tự dựng danh sách âm tiết theo luật (tầng 1 không cần dữ liệu) và danh sách từ ghép, tần suất từ văn bản quy phạm pháp luật công khai. Loại văn bản này không thuộc đối tượng bảo hộ quyền tác giả theo Điều 15 Luật Sở hữu trí tuệ. BA đề nghị pháp chế FPT xác nhận trước khi dùng.

**Kiểu bỏ dấu cũ/mới (F5.5).** `vs-text-vi::tone_style` chuyển từng âm tiết giữa "hòa, thủy" và "hoà, thuỷ" (kiểu mà Unikey gọi là "kiểu mới"). Áp dụng như một lệnh có thể undo (hoặc ghi thành thay đổi được theo dõi nếu đang bật). Bỏ qua field code, URL, vùng có `noProof`. Chính tả luôn chuẩn hóa về một kiểu trước khi tra, nên cả hai kiểu đều đúng.

**Chuyển mã TCVN3/VNI (F5.4)**
- *Nhận diện* theo tên font của run: `.VnTime`, `.VnTimeH`, `.VnArial`, `.VnArialH`… là TCVN3 (ABC); `VNI-Times`, `VNI-Helve`… là VNI. Không có tên font gợi ý thì dùng thống kê ký tự (ví dụ "ViÖt Nam" là dấu hiệu TCVN3, "Vieät Nam" là dấu hiệu VNI) và chỉ gợi ý, không tự chuyển.
- *Dữ liệu đầu vào:* trong .docx chữ đã ở dạng Unicode nhưng là các ký tự Latin-1 tương ứng với byte cũ. Với .doc, `docbin` giải mã theo cp1252 trước. Vì vậy bảng chuyển đổi nhận ký tự sau giải mã cp1252, không nhận byte thô.
- *Biến thể chữ hoa:* font `…H` (như `.VnTimeH`) vẽ chữ hoa tại vị trí mã của chữ thường. Khi chuyển phải viết hoa kết quả rồi mới đổi sang font Unicode.
- *Thao tác:* lệnh "Chuyển mã sang Unicode" có xem trước số run bị ảnh hưởng. Một bước undo. Đổi font theo bảng (`.VnTime` → Times New Roman, `.VnArial` → Arial…), kết quả chuẩn hóa NFC.
- *Nơi đặt mã:* bảng mã thuộc `craft-codepage` (đóng góp upstream, đã nêu trong chiến lược fork), phần nhận diện theo font và lệnh nằm ở `vs-text-vi::legacy` cùng một lệnh engine.

**Kiểm thử**
- Các scenario trong spec `vietword` và change chính tả.
- Đo tỷ lệ báo lỗi sai (mục tiêu ≤ 3 trên 1.000 từ) trên 50.000 từ văn bản đúng chính tả.
- Benchmark 100 trang ≤ 10 giây ở luồng nền (WRD-NFR-04), đồng thời đo độ trễ gõ p95 khi đang kiểm tra (PLT-NFR-02).
- Chuyển mã: 20 file .doc/.docx thật dùng .VnTime và VNI-Times, so từng ký tự với bản chuyển tay.
- Fuzz `vs-proof-vi` và `vs-text-vi::legacy` với chuỗi dài bất thường và dấu tổ hợp lặp.

### 4.6 Theo dõi thay đổi và nhận xét (WRD-F6.1–F6.3)

**Upstream đã có** [Đã kiểm]
- `engine/src/cmd/review/changes.rs` (1.493 dòng): chèn và xóa được theo dõi, kể cả dấu đoạn; thay đổi định dạng; di chuyển (`w:moveFrom`/`w:moveTo` kèm vùng có tên); bóng chú thích lề (balloon); tùy chọn màu và kiểu đánh dấu; chấp nhận/từ chối; So sánh và Kết hợp ở mức từ hoặc ký tự; Restrict Editing có mật khẩu và ngoại lệ.
- Mô hình bình luận (`crates/doc/src/review.rs`): `author`, `initials`, `date`, `parent` (trả lời), `resolved`, `durable_id` (`w16cid:durableId`, giữ qua các lần lưu để Word nhận ra cùng bình luận), `date_utc` (`w16cex:dateUtc`).
- Upstream chấm 72%. Thiếu: kéo thả để tạo thay đổi kiểu di chuyển; thay đổi section/bảng trong RTF.

**OOXML liên quan**
- Thay đổi: `w:ins` và `w:del` (thuộc tính `w:id`, `w:author`, `w:date`), `w:delText`, `w:rPrChange`, `w:pPrChange`, `w:sectPrChange`, `w:tblPrChange`, chèn/xóa hàng trong `w:trPr`, `w:moveFrom`/`w:moveTo` với `w:moveFromRangeStart/End`. Bật theo dõi bằng `w:trackRevisions` trong `settings.xml`.
- Bình luận dùng năm part:
  - `comments.xml` (`w:comment` gồm `w:id`, `w:author`, `w:date`, `w:initials`).
  - `commentsExtended.xml` (`w15:commentEx` gồm `w15:paraId`, `w15:paraIdParent` cho trả lời, `w15:done` cho đã xong).
  - `commentsIds.xml` (`w16cid:durableId`).
  - `commentsExtensible.xml` (`w16cex:dateUtc`).
  - `people.xml` (`w15:person` kèm `w15:presenceInfo w15:providerId w15:userId`).
  - Trong thân bài: `w:commentRangeStart`, `w:commentRangeEnd`, `w:commentReference`.

**VietSoft phải làm**

| Việc | Chi tiết kỹ thuật | Nguồn |
|---|---|---|
| Danh tính tác giả | `author` lấy tên hiển thị từ tài khoản F-eco (OIDC). Ghi thêm `w15:person` với `presenceInfo` (providerId của VietSoft, userId là định danh ổn định không chứa email) để thông báo và lọc theo người khi có cloud. Không thấy mã xử lý `people.xml` trong `craft-docx` (tìm `people.xml`, `w15:person` không có kết quả) nên phải bổ sung và đóng góp upstream [Cần kiểm chứng: có thể part này đang được chép nguyên nhờ cơ chế pass-through] | M |
| @nhắc tên | Cách Word lưu @mention trong file chưa được kiểm chứng. Spike SPK-WRD-03: tạo bình luận có @mention bằng Word, giải nén, ghi lại cấu trúc (người vận hành Word ghi đặc tả theo §2.3). Phía VietSoft: gợi ý tên từ danh bạ của tài liệu được chia sẻ; gửi thông báo qua dịch vụ thông báo của nền tảng (VietMail khi có) | M |
| Nơi lưu bình luận theo mức cộng tác | L0–L1: file .docx là nguồn sự thật, server chỉ lập chỉ mục bình luận để gửi thông báo. L3: chuỗi bình luận là phần tử trong CRDT (Loro), xuất ra năm part trên khi tải .docx | M |
| So sánh tài liệu tiếng Việt | Chuẩn hóa NFC trên bản gấp trước khi so (§3.1) để tránh báo khác giữa chữ dựng sẵn và chữ tổ hợp trông giống hệt nhau | V |
| Gõ Unikey khi bật theo dõi | Ca C15 ở §3.2. Nếu WordCraft để lại dấu xóa khi Backspace xóa chữ vừa chèn của cùng tác giả, cần sửa theo hành vi Word (xóa hẳn) | C (kiểm thử) |

**Rủi ro:** metadata tác giả và thời gian bị lộ khi gửi file ra ngoài (WRD-SEC-06). Upstream đã có Document Inspector; VietSoft gợi ý chạy nó trước khi chia sẻ link ra ngoài tổ chức.

**Kiểm thử:** vòng khứ hồi với Word: giảng viên bình luận bằng Word, sinh viên trả lời bằng VietWord, giảng viên mở lại bằng Word. Chuỗi trả lời, trạng thái "đã xong" và tên tác giả phải giữ nguyên (US-WRD-05).

### 4.7 Chú thích cuối trang, trích dẫn, tham chiếu chéo (WRD-F7.1–F7.4)

**Upstream đã có** [Đã kiểm]
- **Chú thích cuối trang và cuối tài liệu** (60%): đặt, sửa, nối sang trang sau dưới đường phân cách nối tiếp; tùy chọn theo section (vị trí, định dạng số, số bắt đầu, đánh lại theo trang hoặc section, ký hiệu tự chọn, chuyển đổi qua lại).
- **Trích dẫn:** `engine/src/cmd/citations/` có 12 kiểu dựng sẵn: APA, Chicago, GB/T 7714, GOST (2 kiểu), Harvard (Anglia), IEEE, ISO 690 (2 kiểu), MLA, SIST02, Turabian. Nguồn lưu trong `customXml` theo định dạng thư mục nguồn của Word (`b:Sources`), nhập được `Sources.xml`. Mỗi kiểu là một cấu hình gồm `Order` (theo tác giả, theo tiêu đề, theo thứ tự trích) và `Name` (Họ, Tên; Tên Họ; Họ, chữ cái đầu…).
- **Zotero** (`crates/zotero`): cài giao thức tích hợp trình soạn thảo của Zotero, nên Zotero tự định dạng bằng CSL. Field `ADDIN` của Zotero và Mendeley được giữ khi lưu.
- **Tham chiếu chéo:** `citations/cross_refs.rs`, tham chiếu `REF` có số (#4533), bookmark thật; chú thích hình/bảng (`SEQ`); chỉ mục (`XE`, `INDEX`); danh mục căn cứ pháp lý (`TA`, `TOA`).

**OOXML liên quan**
- `footnotes.xml`: `w:footnote w:id`; id `-1` và `0` dành cho đường phân cách và đường phân cách nối tiếp. Trong thân bài là `w:footnoteReference`. Tùy chọn nằm ở `w:footnotePr` trong `w:sectPr`.
- Trích dẫn kiểu Word: field `{ CITATION Tag \l 1066 }` (1066 là LCID của vi-VN) và `{ BIBLIOGRAPHY }`. Nguồn: `customXml/item*.xml` gồm `b:Source` > `b:Tag`, `b:SourceType`, `b:Author/b:NameList/b:Person` (`b:Last`, `b:First`, `b:Middle`).
- Zotero: `ADDIN ZOTERO_ITEM CSL_CITATION {json}` và `ADDIN ZOTERO_BIBL`. Mendeley: `ADDIN CSL_CITATION`.
- Tham chiếu chéo: bookmark ẩn `_Ref…` bao số chú thích, field `{ REF _Ref… \h }`.

**Yêu cầu riêng của Việt Nam** (đã đối chiếu hướng dẫn trình bày luận văn của UIT, UEL, TDTU, Đại học Duy Tân)
1. Tài liệu tham khảo xếp theo nhóm ngôn ngữ, tiếng Việt trước.
2. Tác giả người Việt xếp theo **tên** (âm tiết cuối, ví dụ "An" trong "Nguyễn Văn An") nhưng vẫn giữ nguyên thứ tự họ tên thông thường. Tác giả nước ngoài xếp theo họ.
3. Tên tác giả người Việt viết đầy đủ theo thứ tự thường, không đảo thành "Nguyễn, V. A." như APA gốc.
4. Thuật ngữ tiếng Việt: "và cộng sự" (hoặc "và nnk") thay "et al.", "tr." cho số trang, "truy cập ngày".
5. So sánh chuỗi theo collation tiếng Việt (§4.3).

Không có văn bản chung của Bộ GD&ĐT được tìm thấy. Mỗi trường có thể khác nhau, nên kiểu trích dẫn phải cấu hình được. FPT cần trả lời WQ1, WQ2.

**Phương án engine trích dẫn (làm rõ WRD-ADR-03)**

| Phương án | Mô tả | Đánh giá |
|---|---|---|
| A. Mở rộng bảng kiểu dựng sẵn | Thêm `Order::VietnameseGiven` (khóa sắp xếp: nhóm ngôn ngữ → tên → tên đệm → họ → năm) và `Name::FullNatural` vào `citations/styles.rs`. Thêm kiểu "APA 7 (Việt Nam)" và "IEEE (Việt Nam)" | Thay đổi nhỏ, dùng field Word chuẩn. Khi mở bằng Word, kết quả đã lưu vẫn hiển thị đúng, nhưng nếu bấm cập nhật trong Word thì Word định dạng lại theo kiểu XSL của nó. **Chọn cho MVP** |
| B. CSL qua `hayagriva` | Thư viện Rust của Typst, MIT/Apache-2.0, đọc được kiểu CSL. Kho kiểu CSL đi kèm mang license CC-BY-SA 3.0, nên chỉ bật tính năng `archive` sau khi pháp chế đồng ý, hoặc chỉ phát hành kiểu tự viết. Locale CSL `vi-VN` có sẵn cho thuật ngữ [Cần kiểm chứng] | Phục vụ F7.4 (trường tự định nghĩa kiểu). Quy tắc "xếp theo tên" không biểu diễn trực tiếp được trong CSL, cần khóa sắp xếp mở rộng. **Beta** |
| C. Chỉ dựa vào Zotero | Đã có giao thức | Cần cài Zotero desktop, không chạy trên web. Là lựa chọn bổ sung cho người dùng nâng cao |

**Mô hình tên người Việt:** lưu `b:Last="Nguyễn"`, `b:First="Văn An"` để Word vẫn hiểu. Thêm thuộc tính mở rộng trong part `customXml` riêng của VietSoft (Word bỏ qua) đánh dấu `nameOrder="vi"` để engine biết dùng quy tắc tiếng Việt. Nhập từ BibTeX: tên có dấu tiếng Việt và không có dấu phẩy thì gợi ý `nameOrder="vi"` cho người dùng xác nhận.

**Kiểm thử:** danh mục 40 tài liệu (25 tiếng Việt, 15 tiếng Anh) với đáp án sắp xếp do giảng viên duyệt; vòng khứ hồi `CITATION/BIBLIOGRAPHY` với Word; tham chiếu chéo "xem Hình 2.3" cập nhật đúng sau khi chèn thêm hình phía trước.

### 4.8 Trộn thư (WRD-F8.1–F8.3)

**Upstream đã có** [Đã kiểm]
- `engine/src/cmd/mailings/` (`merge.rs`, `recipients.rs`, `filter.rs`, `labels.rs`).
- Nguồn dữ liệu: CSV/TSV/TXT với mọi bảng mã phổ biến, `.xlsx/.xlsm`, `.xls`, `.ods`, danh sách gõ tay. Lọc, sắp xếp, tìm bản ghi.
- Field: `MERGEFIELD`, `IF`, `SKIPIF`, `NEXT`, `NEXTIF`, `MERGEREC`, `ADDRESSBLOCK`, `GREETINGLINE`. Xem trước kết quả.
- Finish & Merge ra tài liệu mới: thư cách nhau bằng ngắt trang hoặc dạng danh bạ; header/footer có field trộn thì mỗi thư thành một section riêng. Phong bì, nhãn.
- Không có: trộn ra email, nguồn Outlook/Access/cơ sở dữ liệu.

**OOXML liên quan**
- `settings.xml` > `w:mailMerge` (`w:mainDocumentType`, `w:dataType`, `w:connectString`, `w:query`, `w:dataSource r:id`, `w:odso`).
- Switch của `MERGEFIELD`: `\* MERGEFORMAT`, `\# "#.##0"` (định dạng số), `\@ "dd/MM/yyyy"` (định dạng ngày), `\b`, `\f`.

**Đọc số thành chữ (F8.2): đề xuất đổi thiết kế so với PRD**

PRD đang ghi `{ MERGEFIELD SoTien \* VNWords }`. Switch này không có trong Word. Khi mở bằng Word và cập nhật field, Word báo "Error! Unknown switch argument.", tức là phá vỡ tương thích (US-WRD-05). Đề xuất **cột dẫn xuất**:
- Người dùng chọn cột `SoTien` và kiểu "Số tiền bằng chữ". VietWord thêm cột ảo `SoTien_BangChu` vào nguồn dữ liệu lúc trộn.
- Tài liệu dùng `{ MERGEFIELD SoTien_BangChu }`, là field chuẩn.
- Khai báo cột dẫn xuất lưu trong part `customXml` của VietSoft. Word bỏ qua part này. Trộn bằng Word thì field trống, không báo lỗi.
- Cùng cơ chế dùng cho ngày kiểu NĐ 30 (`NgayVanBan`). NĐ 30 yêu cầu ngày nhỏ hơn 10 và tháng 1, 2 phải thêm số 0 phía trước, còn tháng 3–12 thì không. `\@ "MM"` của Word thêm số 0 cho mọi tháng nên không làm được.

**Quy tắc đọc số** (`vs-text-vi::numwords`, có bộ test vector)

| Số | Kết quả (miền Bắc mặc định) | Quy tắc |
|---|---|---|
| 21 | hai mươi mốt | "mốt" sau "mươi" |
| 24 | hai mươi tư | "tư" sau "mươi"; số 4 đứng một mình là "bốn" |
| 15 / 25 | mười lăm / hai mươi lăm | "lăm" sau "mười/mươi" |
| 105 | một trăm linh năm | "linh" (miền Nam: "lẻ") khi hàng chục bằng 0 |
| 1.005.000 | một triệu không trăm linh năm nghìn | Giữ "không trăm" ở nhóm giữa |
| 10 / 20 | mười / hai mươi | "mười" khác "mươi" |
| 1.000.000.000.000 | một nghìn tỷ | Lặp đơn vị "tỷ" |
| 1.250.000 đ | Một triệu hai trăm năm mươi nghìn đồng chẵn | Viết hoa chữ đầu, hậu tố tiền tệ, "chẵn" tùy chọn |
| 12,5 | mười hai phẩy năm | Phần thập phân |

Tùy chọn vùng miền: Bắc (linh, nghìn) hoặc Nam (lẻ, ngàn). Upstream đã có `NumFormat::CardinalText`/`DollarText` cho tiếng Anh; định dạng tiếng Việt nên đóng góp ngược thành `NumFormat` mới chỉ khi dùng được trong số trang và danh sách. Với trộn thư thì dùng cột dẫn xuất.

**Định dạng số theo vùng.** Mẫu tạo trên Word tiếng Việt với `\# "#.##0"` dùng dấu chấm làm phân cách hàng nghìn, nhưng Word hiểu ký hiệu trong picture theo thiết lập vùng của máy. Cùng một mẫu sẽ cho kết quả khác nhau trên máy en-US. WordCraft gộp `settings.xml` khi lưu nên `w:decimalSymbol` và `w:listSeparator` không bị mất (test `crates/docx/tests/it/settings_merge.rs`) [Đã kiểm]. Chưa rõ hai giá trị này có được dùng khi định dạng kết quả field không [Cần kiểm chứng, SPK-WRD-06].

**Nguồn VietCell trên cloud (F8.3, GA):** chụp một bản đọc-only của sheet lúc bắt đầu trộn để dữ liệu nhất quán; kiểm tra quyền xem của người trộn; lưu cache để trộn lại khi offline. Connector nằm ở `vs-cloud` (L5).

**Bảo mật bổ sung (đề xuất WRD-SEC-08):** `w:connectString` và `w:dataSource` có thể trỏ tới đường dẫn mạng UNC hoặc file ngoài. Không tự kết nối nguồn dữ liệu khi mở tài liệu; hỏi người dùng và hiển thị đường dẫn. Đã biết WordCraft giữ quan hệ `mailMergeSource` (`TargetMode="External"`) khi lưu (cùng test trên). Chưa rõ khi mở có tự đọc nguồn đó không [Cần kiểm chứng].

**Kiểm thử:** 200 giấy báo có số tiền bằng chữ trong ≤ 1 phút (US-WRD-08); 50 test vector đọc số do kế toán duyệt; mở mẫu trộn bằng Word không báo lỗi field.

---

## 5. Các phần nền ảnh hưởng mọi tính năng

### 5.1 Độ trung thực .docx (WRD-F10.1, F10.2)

- **Đã có:** đọc/ghi WordprocessingML (Transitional và Strict), OMML, thuộc tính tùy biến, giữ VBA; mở file mã hóa agile và Standard; giữ nguyên XML của đoạn chưa sửa (§2.2). [Đã kiểm]
- **Gap #1 của upstream:** chưa từng chạy trên bộ file thật từ Word, Google Docs, LibreOffice, Pages. Công cụ `cargo xtask docx-corpus` đã viết xong (mở, vẽ, lưu, mở lại mọi file trong thư mục, báo khác biệt chữ và số trang) nhưng chưa có corpus. [Đã kiểm]
- **Đóng góp lớn nhất VietSoft có thể làm:** corpus tiếng Việt (báo cáo, đồ án, công văn, file .VnTime cũ). File thật của sinh viên có dữ liệu cá nhân nên chỉ dùng nội bộ. Phần đóng góp upstream là file tự tạo hoặc đã xóa thông tin cá nhân, có ghi nguồn gốc (`AGENTS.md` mục 24).

### 5.2 Xuất PDF và PDF/A (WRD-F10.3, F10.4)

- **Đã có:** `crates/pdf` dùng craft-pdf/krilla. Font nhúng dạng tập con. Bảng Unicode lấy từ chữ của đoạn, nên chữ tiếng Việt chọn, tìm và chép được. Có liên kết, outline từ đề mục, metadata (gồm ngôn ngữ), PDF có thẻ (tagged) ở mức cố gắng. [Đã kiểm]
- **PDF/A:** `craft-pdf/src/settings.rs` có `PdfA2b` và `write.rs` có `with_archival_validator`. `wordcraft-pdf` chưa gọi tới (tìm `archival` không có kết quả). Việc cần làm là nối tùy chọn vào hộp thoại xuất và lệnh CLI, rồi kiểm tra bằng veraPDF trong CI (chạy như công cụ ngoài). [Đã kiểm]
- **Kiểm thử tiếng Việt:** trích chữ từ PDF bằng một công cụ khác, so với chữ gốc sau NFC. Thử đủ font thay thế và font dự phòng.

### 5.3 Hiệu năng

| Chỉ tiêu | Hiện trạng upstream | Việc của VietSoft |
|---|---|---|
| PLT-NFR-02 gõ p95 ≤ 16 ms | Layout tăng dần 1,4 ms trên 188 trang | Không đặt tầng 2–3 chính tả vào đường layout (§4.5) |
| WRD-NFR-01/02 mở 50 trang ≤ 2 s, 300 trang ≤ 6 s | Chỉ có benchmark 188 trang; mở tài liệu 1.096 trang vẫn mất vài giây (gap #20) | Đo trên corpus tiếng Việt, báo cáo theo phân vị |
| WRD-NFR-04 chính tả 100 trang ≤ 10 s | Chính tả chạy đồng bộ | Luồng nền, cache theo đoạn |
| WRD-NFR-05 PDF 50 trang ≤ 5 s | Chưa có số đo | Benchmark trong CI |

### 5.4 Bảo mật

Bổ sung cho threat model trong PRD:

| ID | Kịch bản | Biện pháp |
|---|---|---|
| WRD-SEC-08 | Nguồn dữ liệu trộn thư trỏ tới UNC/file ngoài, tự kết nối khi mở | Không tự kết nối; hỏi kèm đường dẫn đầy đủ |
| WRD-SEC-09 | Từ điển cá nhân đồng bộ lên cloud chứa tên riêng, thông tin nhạy cảm | Mã hóa khi truyền; người dùng xem và xóa được; không đưa vào dữ liệu huấn luyện |
| WRD-SEC-10 | File .VnTime/VNI dị dạng làm treo bộ chuyển mã | Giới hạn độ dài run, fuzz, chạy trong `Session::run` để panic được bắt |

Upstream đã có sẵn: kiểm thử tham số độc hại cho mọi lệnh (`hostile_params_never_panic`), giới hạn đọc từ điển 64 MiB, sửa các vòng lặp bậc hai trên file độc. VietSoft giữ quy ước: mọi lỗi crash phải thêm đầu vào vào bộ quét đầu vào độc của crate tương ứng.

### 5.5 Trả lời các câu hỏi mở

| # | Câu hỏi | Trả lời | Căn cứ |
|---|---|---|---|
| WQ4 (PRD) | WordCraft có trình soạn công thức chưa? | Có: OMML, bố cục OpenType MATH, soạn tại chỗ, nhập LaTeX | `crates/doc/src/math_latex.rs`, `docs/target-app-parity.md` |
| D-Q2 (change chính tả) | `craft-proof` kiểm tra theo cụm hay từng từ? | Chính tả từng từ; ngữ pháp nhận cả đoạn, đủ để cài tầng ngữ cảnh | `crates/proof/src/lib.rs`, `languages.rs` |
| D8 (change chính tả) | Có điểm nối ngôn ngữ mới không? | Không có plug-in, cần PR thêm `ProofLang::Vi` và điểm đăng ký engine ngoài | §4.5 |

---

## 6. Chiến lược kiểm thử

| Lớp | Nội dung | Công cụ |
|---|---|---|
| Đơn vị | Bộ test vector của `vs-text-vi` (fold, collate, numwords, legacy, tone_style, syllable) | `cargo test` |
| Thuộc tính | Ánh xạ offset, NFC bất biến, đọc số rồi phân tích lại ra đúng số | `proptest` (upstream đã dùng) |
| Tích hợp engine | Mỗi lệnh VietSoft chạy qua `Session::run`, có undo/redo, có ca tham số độc hại | Bộ test của `engine` |
| Corpus | 30 file ở Sprint 0, tăng lên 300 trước Beta. Đo: mở được, chữ khớp, số trang lệch ≤ 1 (WRD-NFR-06), lưu rồi mở bằng Word không báo lỗi | `cargo xtask docx-corpus`, bản tham chiếu do người vận hành Word ghi |
| Ảnh chụp giao diện | Ribbon và hộp thoại tiếng Việt không tràn chữ | `ui_shot` của upstream |
| IME | Ma trận I1–I12 × C1–C17 | Thủ công + kịch bản điều khiển qua control channel |
| Hiệu năng | Gõ p95, mở file, chính tả 100 trang, xuất PDF | Benchmark trong CI, báo cáo theo phân vị |

Theo chuẩn upstream, test phải kiểm tra quan hệ ("rộng hơn", "nằm trong", "đã đổi"), không khẳng định giá trị tuyệt đối tự chọn hay thời gian chạy. Ngoại lệ là benchmark hiệu năng, đặt ngoài bộ test chính.

---

## 7. Rủi ro và spike

| ID | Nội dung | Câu hỏi cần trả lời | Hạn | Người làm |
|---|---|---|---|---|
| SPK-WRD-01 | Chính tả tầng âm tiết (đã có) | Nhận đúng ≥ 99% trên 10.000 âm tiết | S1 | LamTHH |
| SPK-WRD-02 | Kiến trúc chính tả luồng nền | Đưa chính tả ra luồng nền mà không làm nhấp nháy gạch chân khi gõ? Upstream có nhận làm chung với #3613 không? | S1 | LamTHH |
| SPK-WRD-03 | @mention trong bình luận | Word lưu @mention thế nào trong .docx? WordCraft có giữ được khi lưu lại không? | S2 | QA (vận hành Word) + LamTHH (đọc đặc tả) |
| SPK-WRD-04 | Font thay thế | Carlito, Caladea, Liberation, Tinos, Arimo có đủ 134 chữ cái có dấu không? Bài dùng Aptos lệch bao nhiêu trang? | S0 | LamTHH |
| SPK-WRD-05 | Unikey và theo dõi thay đổi | Ca C15 ở §3.2 có để lại dấu xóa thừa hay tạo quá nhiều bước undo không? | S0 | QA |
| SPK-WRD-06 | Định dạng số theo vùng trong field | WordCraft có đọc `w:decimalSymbol`, `w:listSeparator` không? | S2 | LamTHH |
| SPK-WRD-07 | PR upstream cho `craft-proof` và `collate.rs` | Upstream có cần RFC không? Thời gian duyệt PR trung bình bao lâu? | S0 | Tech Lead |

---

## 8. Bảng task cho LamTHH

Effort tính bằng ngày công. "Upstream" nghĩa là làm thành PR lên ArtCraft trước, rồi kéo về fork.

| Task | Tính năng | Nơi sửa | Upstream | Effort | Sprint |
|---|---|---|---|---|---|
| T-WRD-01 | Khung crate `vs-text-vi` (normalize, fold kèm ánh xạ offset), proptest | `vs-text-vi` | Không | 4–5 | S0 |
| T-WRD-02 | Spike font và Aptos (SPK-WRD-04) | `fonts/src/word.rs` | Có thể | 2–3 | S0 |
| T-WRD-03 | Dựng corpus 30 file và chạy `docx-corpus` | corpus nội bộ | Một phần | 5–7 | S0 |
| T-WRD-04 | PR `ProofLang::Vi` + điểm đăng ký engine ngoài | `craft-proof` | Có | 3–5 | S0–S1 |
| T-WRD-05 | Tầng 1 âm tiết + bộ test 12.000 âm tiết | `vs-proof-vi` | Không | 8–10 | S1 |
| T-WRD-06 | Chính tả luồng nền + cache theo đoạn (SPK-WRD-02) | `layout/para/proof.rs`, `engine` | Có (#3613) | 8–12 | S1–S2 |
| T-WRD-07 | Tầng 2 từ điển FST + cặp dễ nhầm + gợi ý | `vs-proof-vi` | Không | 12–15 | S2–S3 |
| T-WRD-08 | Tầng 3 ngữ cảnh (n-gram nhỏ) | `vs-proof-vi` | Không | 12–18 | Beta |
| T-WRD-09 | Collation tiếng Việt | `doc/src/collate.rs` | Có | 3–4 | S1 |
| T-WRD-10 | Tìm không dấu | `vs-text-vi::fold`, `engine/cmd/find_pattern.rs` | Có thể | 4–5 | S2 |
| T-WRD-11 | Đếm từ: âm tiết và từ | `engine` | Không | 1–2 | S2 |
| T-WRD-12 | Bộ style và danh sách đa cấp cho mẫu FPT, kiểm tra `isLgl` | mẫu `.dotx` | Không | 3–4 | S2 |
| T-WRD-13 | Lệnh "Đánh số trang kiểu báo cáo" | `engine/cmd/page` | Không | 2–3 | S2 |
| T-WRD-14 | Kiểm tra vòng lặp cập nhật mục lục | `references/toc.rs` | Có nếu lỗi | 1–2 | S2 |
| T-WRD-15 | Kiểu trích dẫn APA 7 / IEEE bản Việt Nam, khóa sắp xếp theo tên | `citations/styles.rs` | Có thể | 5–7 | S3 |
| T-WRD-16 | Mô hình tên người Việt (`nameOrder`), nhập BibTeX | `citations/sources.rs` | Không | 3–4 | S3 |
| T-WRD-17 | `people.xml` + danh tính F-eco cho tác giả | `craft-docx`, `engine` | Có (phần đọc/ghi) | 3–5 | S3 |
| T-WRD-18 | Spike @mention (SPK-WRD-03) | | | 2 | S2 |
| T-WRD-19 | Đọc số thành chữ + cột dẫn xuất cho trộn thư | `vs-text-vi::numwords`, `mailings` | Không | 4–5 | Beta |
| T-WRD-20 | Ngày kiểu NĐ 30 | `vs-text-vi::format` | Không | 1 | Beta |
| T-WRD-21 | Chuyển mã TCVN3/VNI (bảng mã + lệnh) | `craft-codepage`, `vs-text-vi::legacy` | Có (bảng mã) | 6–8 | Beta |
| T-WRD-22 | Kiểu bỏ dấu cũ/mới | `vs-text-vi::tone_style` | Không | 2–3 | Beta |
| T-WRD-23 | Nối PDF/A-2b + veraPDF trong CI | `pdf` | Có | 2–3 | Beta |
| T-WRD-24 | Không tự kết nối nguồn trộn thư (WRD-SEC-08) | `mailings`, `docx` | Có nếu thiếu | 1–2 | Beta |
| T-WRD-25 | Ma trận IME C15–C17 | | | 3 | S1 |
| T-WRD-26 | Benchmark hiệu năng trong CI | `xtask` hoặc CI VietSoft | Không | 3–4 | S1 |

**Tổng:** 115–160 ngày công. Phần MVP (S0–S3) khoảng 80–110 ngày công, tức là cần thêm người cho chính tả nếu muốn giữ mốc MVP. Đề xuất Tech Lead tách T-WRD-05/07/08 cho một kỹ sư NLP riêng, LamTHH giữ phần tích hợp WordCraft.

---

## 9. Nguồn

Mã nguồn và tài liệu upstream (đọc tại commit ghi ở đầu tài liệu):
- `wordcraft/docs/architecture.md`, `docs/gaps.md`, `docs/target-app-parity.md`, `docs/parity-checklist.md`, `docs/typing-parity.md`, `AGENTS.md`
- `wordcraft/crates/doc/src/{para.rs, review.rs, fields.rs, numbering.rs, styles.rs, resolve.rs, kept.rs, collate.rs, section.rs, locale_number.rs, math_latex.rs}`
- `wordcraft/crates/layout/src/{para/proof.rs, para/justify.rs, fields.rs, kinsoku.rs}`
- `wordcraft/crates/engine/src/cmd/{citations, references, mailings, review}/`, `engine/src/io/safe_save.rs`
- `wordcraft/crates/fonts/src/word.rs`, `wordcraft/crates/pdf/src/lib.rs`
- `craft-libs/crates/proof/src/{lib.rs, lang.rs, languages.rs, slot.rs, vi.rs, user_dict.rs}`, `craft-libs/crates/pdf/src/{write.rs, settings.rs}`, `craft-libs/crates/docx/src/read/embed.rs`

Nguồn bên ngoài:
- [hayagriva (README trên docs.rs)](https://docs.rs/crate/hayagriva/latest/source/README.md): license MIT/Apache-2.0, hỗ trợ CSL, kho kiểu đi kèm CC-BY-SA 3.0
- [License của gói hunspell-vi (CentOS)](https://git.stg.centos.org/source-git/hunspell-vi/blob/2d1e698af65fc19bd83e1722825b9f4dc0cd9327/f/LICENSES-en.txt), [README gói npm dictionary-vi](https://cdn.jsdelivr.net/npm/dictionary-vi@3.0.0/readme.md), [hunspell-vi trên AUR](https://aur.archlinux.org/packages/hunspell-vi), [Mozilla bug 1912392](https://bugzilla.mozilla.org/show_bug.cgi?id=1912392)
- Hướng dẫn trình bày tài liệu tham khảo: [UIT](https://cntt.uit.edu.vn/attachments/article/1224/hinh_thuc_trinh_bay_TLTK.doc), [UEL](https://psdh.uel.edu.vn/Resources/Docs/SubDomain/psdh/THAM%20KHAO%20HUONG%20DAN%20TRINH%20BAY%20LUAN%20AN%20TOM%20TAT%20LUAN%20AN%20TS.pdf), [TDTU](https://grad.tdtu.edu.vn/sites/graduate/files/GRAD/2020_11_09_2055_H%C6%B0%E1%BB%9Bng%20d%E1%BA%ABn%20tr%C3%ACnh%20LVThS_LATS_%C4%91%C3%A3%20ban%20h%C3%A0nh.pdf), [Đại học Duy Tân](https://files01.duytan.edu.vn/svruploads/lhss-duytan/upload/files/639141702838393011-sdh-quy-chuan-trinh-bay-chuyen-de-de-an-luan-van-thac-si.pdf)
- Thể thức NĐ 30/2020: [Phụ lục (VCCI đăng lại)](https://vanban.vcci.com.vn/hm_content/uploads/van-ban/ND_30-2020-ND-CP_Phu_luc.pdf), [Phụ lục I (thuvienphapluat)](https://cdn.thuvienphapluat.vn/phap-luat/2022-2/THN/pl-nghi-dinh-30.doc). Đây là bản đăng lại, cần đối chiếu Công báo.

## Lịch sử thay đổi

| Ngày | Phiên bản | Thay đổi |
|---|---|---|
| 07/12/2026 | 0.1 | Bản đầu, đọc mã WordCraft `2f964f5` và craft-libs `a7472d3` |
