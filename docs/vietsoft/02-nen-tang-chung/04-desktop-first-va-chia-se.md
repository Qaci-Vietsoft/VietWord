# 04. Desktop-first (Windows, macOS) và bài toán chia sẻ, cộng tác

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-ARC-04 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Quyết định liên quan | [ADR-0011](adr/ADR-0011-desktop-first-windows-macos.md), [ADR-0004](adr/ADR-0004-crdt-loro-cho-cong-tac.md) |

## 1. Thay đổi

Ban đầu, mỗi app có cả bản desktop lẫn bản web (WASM) chạy trong trình duyệt. Định hướng mới:

- Làm **app desktop cho Windows và macOS** trước.
- Đóng gói thành bộ cài và đưa lên **Store có sẵn của viện** để người dùng tải về.
- Bản web để sau.

Lưu ý: file `.exe` chỉ chạy trên Windows. MacBook cần gói riêng (`.dmg` hoặc `.pkg`), chứa bản chạy được trên cả chip Apple lẫn chip Intel. Phải hỏi Store có nhận gói macOS không (câu hỏi DQ1).

## 2. Hiểu đúng: desktop không có nghĩa là không cần máy chủ

Google Docs gồm hai phần: (1) **máy chủ**, giữ tài khoản, file, quyền và chuyển tiếp thay đổi giữa các máy; (2) **trình soạn thảo trên web**, để ai có link cũng mở được mà không cần cài gì.

Desktop-first chỉ bỏ phần (2). Phần (1) vẫn cần cho mọi kiểu chia sẻ bằng link.

Figma, Notion, Slack đều có app desktop và vẫn cộng tác thời gian thực được, vì app desktop của họ nói chuyện với máy chủ.

Vì vậy, câu hỏi "link sharing có còn khả thi không" có câu trả lời ngắn:

> **Vẫn khả thi.** Thứ mất đi chỉ là việc "người nhận link mở ngay trong trình duyệt mà không cần cài app". Phần khó nhất của cộng tác (gộp thay đổi của nhiều người trên file Word/Excel) **không dễ hơn mà cũng không khó hơn** khi chuyển sang desktop, vì cái khó nằm ở mô hình tài liệu chứ không nằm ở nền tảng.

Desktop-first còn bớt được một việc lớn: không phải làm cho bốn app ArtCraft chạy mượt trên trình duyệt. Bản WASM tải nặng, khó dùng IME, khó dùng font hệ thống.

## 3. Năm bậc chia sẻ khi chỉ có app desktop

| Bậc | Người dùng làm gì | Cần gì | Chi phí | Đề xuất |
|---|---|---|---|---|
| **S0. Gửi file** | Lưu .docx/.xlsx/.pptx/.pdf rồi gửi qua mail, Zalo, Teams, LMS. Người nhận mở bằng VietSoft hoặc Office đều được | Không cần gì thêm | 0 | MVP, có sẵn |
| **S1. Góp ý trong file** | Bình luận, theo dõi thay đổi, chú thích PDF ghi thẳng vào file. Giảng viên dùng Word góp ý, sinh viên dùng VietWord trả lời rồi gửi lại | Upstream đã có (bình luận, track changes, so sánh hai bản); chỉ cần kiểm thử khứ hồi với Office | Thấp | MVP. Đây là "cộng tác không đồng thời" (L1) **không cần server** |
| **S2. Thư mục đồng bộ** | Lưu file trong OneDrive, Google Drive hoặc ổ mạng của trường. App phát hiện khi người khác đang mở cùng file (giống file khóa `~$` của Word), cảnh báo, và khi có hai bản xung đột thì mở công cụ so sánh | Nhận biết thư mục đồng bộ, file khóa, so sánh hai bản (upstream có) | Thấp–TB | MVP hoặc Beta, tùy câu hỏi DQ4 |
| **S3. Link VietSoft** | Bấm "Chia sẻ", được link `https://…/d/abc`. Người nhận bấm link: máy đã cài app thì mở thẳng trong app; chưa cài thì thấy **bản xem trước** (ảnh/PDF của file) kèm nút tải app từ Store | Máy chủ: đăng nhập, lưu file, quyền, phiên bản, dựng bản xem trước. App: đăng ký giao thức `vietsoft://` trên Windows và macOS | TB–cao | Beta (MVP nếu có người làm backend) |
| **S4. Cùng có mặt, cùng sửa** | Thấy ai đang mở; khóa theo slide hoặc vùng ô (L2); cùng sửa một đoạn (L3) | Máy chủ chuyển tiếp thời gian thực. L3 trên Word/Cell/Slide cần ánh xạ mô hình tài liệu sang CRDT | Cao, rất cao | VietNotion: L3 theo ADR-0004. Word/Cell/Slide: L2 ở Beta, L3 ở GA |

Ghi chú về S3, phần dựng bản xem trước: WordCraft đã có chế độ chạy không cửa sổ (`wordcraft-cli`), xuất được trang thành PNG/PDF. Máy chủ gọi chính công cụ này để tạo bản xem trước, không cần viết bộ hiển thị mới. GridCraft, DeckCraft, PdfCraft có chế độ tương tự hay không thì cần kiểm chứng.

### 3.1. Link mở ra cái gì khi chưa có bản web

```mermaid
flowchart TD
    A[Người nhận bấm link https://.../d/abc] --> B{Đã đăng nhập và có quyền?}
    B -- Chưa --> L[Trang đăng nhập F-Eco/trường]
    L --> B
    B -- Có --> C{Máy đã cài app VietSoft?}
    C -- Có --> D["Trình duyệt mở vietsoft://open?doc=abc<br/>App tải file từ máy chủ, mở để xem hoặc sửa"]
    C -- Chưa / đang dùng điện thoại --> E["Trang xem trước: ảnh từng trang hoặc PDF,<br/>bình luận chỉ đọc, nút Tải về"]
    E --> F[Nút 'Cài VietSoft' dẫn tới Store của viện]
```

Điểm yếu còn lại: sinh viên ở phòng máy công cộng chưa cài app, hoặc chỉ có điện thoại, thì chỉ xem được chứ không sửa được. Nếu khảo sát pilot cho thấy đây là nhu cầu lớn, đó là lý do làm bản web ở GA.

## 4. Nhu cầu chia sẻ của từng app

| App | Chia sẻ để làm gì | Bậc tối thiểu cho MVP desktop | Cần thêm ở Beta/GA |
|---|---|---|---|
| VietWord | Làm báo cáo nhóm, nộp bài, giảng viên góp ý | S0 + S1 | S3 link; L2 khóa theo đoạn; L3 ở GA |
| VietCell | Bảng điểm, bảng chia việc, ngân sách câu lạc bộ | S0 + S1 (bình luận trên ô) | S3; L2 khóa theo trang tính hoặc vùng |
| VietSlide | Nhóm làm chung bài thuyết trình | S0 + S1 + gộp slide từ file của từng thành viên | S3; L2 khóa theo slide (trước đây xếp MVP, đề xuất dời Beta nếu chưa có backend) |
| VietPDF | Góp ý tài liệu, ký văn bản | S0 + S1 (chú thích chuẩn PDF) | Quy trình ký nhiều người qua máy chủ (GA) |
| VietMail | Bản chất đã là chia sẻ | Dùng máy chủ thư có sẵn: Gmail, mail trường | Hộp thư dùng chung của nhóm (cần Stalwart hoặc máy chủ VietSoft) |
| VietCalendar | Mời họp, xem lịch nhau | Lời mời `.ics` qua email chạy với mọi máy chủ thư | Rảnh bận, đặt phòng, trang đặt lịch hẹn (cần máy chủ) |
| VietNotion | Không gian nhóm, cùng sửa: đây là giá trị cốt lõi | **Bắt buộc có máy chủ** chuyển tiếp và phân quyền, nếu không VietNotion chỉ còn là app ghi chú cá nhân | Xuất bản web công khai |
| VietBrowser | Không chia sẻ tài liệu; chỉ đồng bộ dữ liệu của chính mình giữa các máy | Không đồng bộ (dùng trên một máy) | Máy chủ đồng bộ mã hóa đầu cuối |

**Kết luận cho PO:** nếu MVP chưa có đội backend, sáu trên tám app vẫn ra mắt được với S0 + S1. Hai app cần máy chủ VietSoft ngay từ đầu:

- **VietNotion**, cho cộng tác.
- **VietBrowser**, nếu đồng bộ giữa các máy được giữ là Must.

## 5. Việc phát sinh vì làm desktop cho Windows và macOS

| Việc | Vì sao | Ai |
|---|---|---|
| **Ký mã trên Windows** (chứng thư ký mã; hoặc dịch vụ ký trên cloud) | Không ký thì Windows SmartScreen cảnh báo "ứng dụng không rõ nguồn gốc", sinh viên sẽ sợ | Tech Lead, chờ DQ2 |
| **Ký và notarize trên macOS** (tài khoản Apple Developer, Developer ID) | Không có thì macOS chặn mở app | Tech Lead, chờ DQ2 |
| Gói macOS chạy cả chip Apple và Intel | MacBook sinh viên có cả hai loại | CI |
| Tự cập nhật | Bản vá bảo mật (đặc biệt VietBrowser: ≤ 72 giờ) không thể chờ người dùng tự vào Store tải lại | Phụ thuộc Store có cơ chế cập nhật hay không (DQ3) |
| Liên kết loại tệp, giao thức `vietsoft://` | Bấm đúp .docx thì mở VietWord; bấm link chia sẻ thì mở đúng app | Từng PIC |
| Bộ gõ trên macOS | Bộ gõ tiếng Việt có sẵn của macOS dùng vùng soạn thảo tạm (preedit), khác Unikey trên Windows. Ma trận IME (I6, I7) phải chạy trên máy Mac thật | QA, cần máy Mac trong phòng lab |
| Font | Máy Mac không có sẵn Times New Roman giống bản trên Windows, nên phải kiểm tra font thay thế và phân trang | LamTHH, LongTG |
| Đường dẫn file NFD | macOS hay trả tên file dạng NFD (dấu tách rời), phải chuẩn hóa NFC (PLT-NFR-VI-02) | `vs-text-vi` |
| Máy build | Build macOS cần máy Mac. Chromium cho macOS cần thêm máy build mạnh | Tech Lead |

## 6. Mục nên dời hoặc bỏ khỏi MVP

| Mục | Hiện tại | Đề xuất |
|---|---|---|
| CEL-F11.1, SLD-F9.1, PDF-F11.1: bản web WASM | Must, MVP | Could, GA |
| NTN-F6.2: bản web và di động | MVP (web) / Beta (di động) | Desktop: MVP; web: GA; di động: chưa xếp lịch |
| Ma trận IME dòng I10 (web) | ✅ | Dời theo bản web |
| BRW-F6.x: tích hợp Store | Must, Beta | Xếp lại sau khi biết Store là trang web hay app (Q1) |
| SLD-F7.3: khóa theo slide (L2) | Must, MVP | Should, Beta; thay bằng gộp slide từ file ở MVP |
| Ubuntu trong "máy tối thiểu" của NFR | Có | Giữ trong CI nếu build được rẻ; không cam kết hỗ trợ ở MVP |

## 7. Câu hỏi cần trả lời

| # | Câu hỏi | Hỏi ai | Ảnh hưởng |
|---|---|---|---|
| DQ1 | Store của viện có nhận gói macOS (`.dmg`/`.pkg`) không, hay chỉ `.exe`/`.msi`? | Đơn vị quản lý Store | Có phát hành được cho MacBook không |
| DQ2 | Viện có chứng thư ký mã Windows và tài khoản Apple Developer của tổ chức chưa? | Viện, phòng IT | Cảnh báo bảo mật khi cài |
| DQ3 | Store có tự cập nhật app đã cài không? Có API để app tự kiểm tra bản mới không? | Đơn vị quản lý Store | Thời gian vá lỗi, đặc biệt VietBrowser |
| DQ4 | Sinh viên FPT có sẵn OneDrive/Google Drive của trường không? | Phòng IT | Có làm S2 ở MVP không |
| DQ5 | MVP có người làm backend (đăng nhập, lưu trữ, chuyển tiếp) không? | PO, mentor | S3 và S4 ở MVP hay Beta; VietNotion có cộng tác ở MVP không |
| DQ6 | Phòng máy của trường có cài sẵn app được không? | Phòng IT | Mức cần thiết của bản web |
