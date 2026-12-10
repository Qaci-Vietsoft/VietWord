# 01. Tầm nhìn sản phẩm VietSoft

## 1. Bối cảnh

VietSoft là bộ phần mềm văn phòng **tự chủ** do FPT phát triển cho thị trường Việt Nam, gồm 8 ứng dụng:

| # | Ứng dụng | Tương đương trên thị trường | PIC |
|---|---|---|---|
| 1 | VietWord | Microsoft Word, Google Docs | LamTHH |
| 2 | VietCell | Microsoft Excel, Google Sheets | HuyNV99 |
| 3 | VietSlide | Microsoft PowerPoint, Google Slides, Canva | LongTG |
| 4 | VietPDF | Adobe Acrobat, Foxit | trinm94 |
| 5 | VietBrowser | Chrome, Edge, Cốc Cốc | phucttm2 (duyệt web), KhoaHLD (trợ lý AI) |
| 6 | VietMail | Gmail, Outlook | TinPT19 |
| 7 | VietCalendar | Google Calendar, Outlook Calendar | HuyVD31 |
| 8 | VietNotion | Notion, Confluence, Obsidian | anhpt140 |

Nhóm khách hàng đầu tiên là **sinh viên FPT**. Sau đó mở rộng sang **học sinh** (FPT Schools và các trường khác), **dân văn phòng** (doanh nghiệp vừa và nhỏ), cuối cùng là **cơ quan, tổ chức** cần dữ liệu nằm trong nước.
<!-- 
## 2. "Tự chủ" nghĩa là gì: định nghĩa đo được

"Tự chủ" dễ thành khẩu hiệu nếu không định nghĩa rõ. Đề xuất dùng 5 trục dưới đây, mỗi trục có tiêu chí kiểm tra được. Mọi PRD phải chỉ ra tính năng của mình đáp ứng trục nào.

| Trục | Định nghĩa | Tiêu chí chấp nhận (đo được) |
|---|---|---|
| **T1. Mã nguồn** | FPT nắm toàn bộ mã nguồn, build được từ đầu mà không cần dịch vụ đóng của nước ngoài | Pipeline CI build lại toàn bộ 8 app trên hạ tầng đặt tại Việt Nam; 100% dependency có license được phép và có SBOM |
| **T2. Dữ liệu** | Dữ liệu người dùng lưu ở Việt Nam, mã hóa, người dùng xuất được bất cứ lúc nào | Dữ liệu SaaS nằm trong data center tại VN; xuất toàn bộ dữ liệu ra định dạng mở trong ≤ 24 giờ |
| **T3. Vận hành** | Không có "công tắc tắt" từ bên ngoài; chạy được offline hoặc on-premise | Các app desktop dùng được đầy đủ chức năng soạn thảo khi mất mạng; có gói cài on-premise cho tổ chức |
| **T4. Định dạng mở** | Không khóa người dùng vào định dạng riêng | Đọc/ghi OOXML (docx/xlsx/pptx), PDF, ICS, EML, Markdown; không có tính năng nào chỉ lưu được ở định dạng độc quyền |
| **T5. AI** | Mô hình AI chạy trên hạ tầng trong nước; dữ liệu cá nhân không ra nước ngoài khi chưa có căn cứ pháp lý | Mặc định gọi mô hình host tại VN; mọi lời gọi ra nước ngoài phải qua PII Shield và được bật rõ ràng |

> **Ghi chú của BA:** T1 không có nghĩa là "viết mọi thứ từ đầu". Kế thừa mã nguồn mở có license cho phép (MIT, Apache-2.0, BSD, MPL) vẫn đáp ứng T1, miễn là FPT tự build, tự vá lỗi và tự phát hành được. Xem [03-artcraft-va-chien-luoc-fork.md](03-artcraft-va-chien-luoc-fork.md). -->

## 2. Tầm nhìn và sứ mệnh

**Tầm nhìn:** Mỗi sinh viên và người làm văn phòng Việt Nam có một bộ công cụ làm việc hiểu tiếng Việt, hiểu quy chuẩn Việt Nam, chạy tốt trên máy cấu hình vừa phải, và dữ liệu thuộc về chính họ.

**Sứ mệnh (3 tháng tới):** Đưa bản MVP của VietWord, VietCell, VietSlide, VietPDF và VietNotion tới tay sinh viên FPT, đủ tốt để dùng cho bài tập, đồ án và làm việc nhóm trong một học kỳ mà không cần quay lại công cụ cũ.

## 4. Chiến lược sản phẩm: Kế thừa → Việt hóa → Kết nối → Thông minh

| Bước | Nội dung | Ví dụ cụ thể |
|---|---|---|
| **Kế thừa** | Không xây lại thứ đã có mã nguồn mở tốt. Bốn app văn phòng kế thừa bộ ArtCraft (Rust, MIT/Apache-2.0); Browser kế thừa Chromium; Mail/Calendar server kế thừa Stalwart | VietCell dựa trên GridCraft (514 hàm, pivot, 17 loại biểu đồ đã có) |
| **Việt hóa** | Làm những thứ phần mềm nước ngoài làm kém hoặc không làm cho người Việt | Chính tả tiếng Việt, mẫu văn bản theo NĐ 30/2020, đọc số thành chữ, âm lịch, sắp xếp theo tên, chuyển mã TCVN3/VNI, ký số bằng CA Việt Nam |
| **Kết nối** | Biến 8 app rời rạc thành một bộ: một tài khoản, một kho lưu trữ, chia sẻ và cộng tác | Đăng nhập F-Eco, lưu đám mây, chia sẻ link, bình luận, cộng tác thời gian thực |
| **Thông minh** | AI có kiểm soát, chạy trong nước, gắn nhãn đúng Luật AI | Tóm tắt, soạn thảo, hỏi đáp tài liệu, tạo slide từ dàn ý; PII Shield trước khi gửi mô hình |

Thứ tự này cũng là thứ tự ưu tiên khi thiếu nguồn lực: chưa Việt hóa xong thì chưa làm AI.

## 5. Chân dung người dùng (personas)

### P1. Sinh viên FPT, năm 2 ngành Kỹ thuật phần mềm (persona chính của MVP)

| Mục | Mô tả |
|---|---|
| Thiết bị | Laptop tầm trung (Core i5 thế hệ 10–12 hoặc Ryzen 5, RAM 8–16 GB, card đồ họa tích hợp), điện thoại Android hoặc iPhone |
| Công cụ đang dùng | Google Docs/Slides cho bài nhóm, Word cho báo cáo nộp (thường bản có sẵn trên máy hoặc tài khoản trường), Canva cho slide đẹp, Notion cho ghi chép, Zalo/Messenger để gửi file |
| Việc cần làm (JTBD) | "Khi làm đồ án nhóm 4–5 người, tôi muốn cùng soạn báo cáo và slide một lúc, để không phải gộp file thủ công trước hạn nộp" |
| | "Khi viết báo cáo, tôi muốn mục lục, trích dẫn APA và định dạng đúng mẫu của trường tự động, để không bị trừ điểm hình thức" |
| | "Khi thuyết trình, tôi muốn slide đẹp nhanh từ dàn ý, để dành thời gian luyện nói" |
| Nỗi đau | Mất định dạng khi chuyển giữa Google Docs và Word; mẫu báo cáo của trường phải tự căn lề; bản Office không bản quyền hay lỗi; gộp file nhóm vào phút chót |
| Điều làm họ đổi công cụ | Bạn cùng nhóm dùng được ngay (không phải cài, chỉ mở link); mở file Word/PowerPoint của giảng viên không vỡ; miễn phí với tài khoản trường |

### P2. Học sinh THPT (16–18 tuổi)

| Mục | Mô tả |
|---|---|
| Đặc điểm | Dùng máy gia đình hoặc phòng máy; tài khoản do trường cấp; nhiều em dưới 18 tuổi |
| JTBD | "Khi làm bài thuyết trình nhóm, tôi muốn làm slide trên web ở phòng máy rồi về nhà làm tiếp" |
| Ràng buộc đặc biệt | Dữ liệu trẻ em được pháp luật bảo vệ chặt hơn; cần cơ chế đồng ý của cha mẹ/người giám hộ khi xử lý dữ liệu cá nhân. Tính năng AI phải có bộ lọc nội dung phù hợp lứa tuổi |

### P3. Giảng viên đại học

| Mục | Mô tả |
|---|---|
| JTBD | "Khi chuẩn bị bài giảng, tôi muốn dùng lại slide PowerPoint cũ mà không vỡ bố cục" |
| | "Khi chấm báo cáo, tôi muốn bình luận và theo dõi thay đổi giống Word" |
| | "Khi xếp lịch hướng dẫn đồ án, tôi muốn sinh viên tự chọn khung giờ trống của tôi" |
| Ảnh hưởng | Người quyết định công cụ sinh viên phải dùng. Thuyết phục được giảng viên thì sinh viên đi theo |

### P4. Nhân viên văn phòng doanh nghiệp vừa và nhỏ (hành chính, kế toán, nhân sự)

| Mục | Mô tả |
|---|---|
| JTBD | "Khi soạn công văn, quyết định, tôi muốn mẫu đúng NĐ 30/2020 (quốc hiệu, tiêu ngữ, căn lề, font) sẵn có" |
| | "Khi làm bảng lương, tôi muốn hàm đọc số tiền thành chữ tiếng Việt mà không cần cài add-in" |
| | "Khi nhận hợp đồng PDF, tôi muốn ký số bằng USB token hoặc ký số từ xa của nhà cung cấp CA Việt Nam" |
| | "Khi nhận file cũ font .VnTime, tôi muốn chuyển sang Unicode một cú bấm" |
| Nỗi đau | Mua bản quyền Microsoft 365 cho cả công ty đắt; dữ liệu khách hàng nằm trên máy chủ nước ngoài; add-in tiếng Việt rời rạc (đọc số, chuyển mã, lịch âm) |

### P5. Quản trị IT của trường hoặc doanh nghiệp (người mua, người triển khai)

| Mục | Mô tả |
|---|---|
| JTBD | "Khi triển khai cho 5.000 sinh viên, tôi muốn tạo tài khoản hàng loạt từ hệ thống đào tạo, đặt chính sách chia sẻ và có nhật ký kiểm toán" |
| | "Khi có thanh tra về dữ liệu cá nhân, tôi muốn chứng minh dữ liệu nằm ở Việt Nam và có hồ sơ đánh giá tác động" |
| Tiêu chí chọn | Quản trị tập trung, SSO, chi phí, tuân thủ pháp luật, hỗ trợ tiếng Việt, cài on-premise được |

## 6. Đề xuất giá trị theo phân khúc

| Phân khúc | Đề xuất giá trị | Vì sao đối thủ khó sao chép |
|---|---|---|
| Sinh viên | Miễn phí qua tài khoản trường; cộng tác nhóm mở bằng link; mẫu báo cáo/đồ án của trường; AI hỗ trợ học tập có kiểm soát | Kênh phân phối trực tiếp qua FPT Education; mẫu biểu riêng của trường |
| Văn phòng SME | Các tiện ích tiếng Việt có sẵn (NĐ 30, đọc số, âm lịch, chuyển mã, ký số CA VN); chi phí thấp hơn; dữ liệu ở VN | Microsoft/Google không ưu tiên các nhu cầu riêng của thị trường nhỏ |
| Cơ quan, tổ chức | On-premise, dữ liệu trong nước, mã nguồn kiểm toán được, tuân thủ luật BVDLCN và Luật AI | Đối thủ nước ngoài khó cam kết lưu trữ và vận hành hoàn toàn trong nước |

## 7. Nguyên tắc sản phẩm

Khi hai yêu cầu mâu thuẫn, dùng thứ tự nguyên tắc dưới đây để quyết định.

1. **Tiếng Việt là công dân hạng nhất.** Gõ tiếng Việt bằng mọi bộ gõ phổ biến không được lỗi. Tìm kiếm không dấu phải ra kết quả có dấu. Sắp xếp phải đúng thứ tự chữ cái tiếng Việt.
2. **Mở được file người khác gửi.** Người dùng không đổi công cụ nếu file của sếp, của giảng viên mở ra bị vỡ. Độ tương thích OOXML quan trọng hơn tính năng mới.
3. **Offline trước, đám mây sau.** Soạn thảo không phụ thuộc mạng. Đám mây để đồng bộ, chia sẻ, cộng tác.
4. **Quen tay.** Giữ phím tắt, vị trí lệnh, thuật ngữ mà người dùng Office đã quen. Không bắt người dùng học lại.
5. **AI có kiểm soát.** AI tắt được, gắn nhãn nội dung do AI tạo, không gửi dữ liệu cá nhân ra nước ngoài khi chưa được phép.
6. **Một bộ, một tài khoản.** Đăng nhập một lần, file đi lại giữa các app không mất định dạng.
7. **Riêng tư mặc định.** Telemetry tắt mặc định (opt-in). Không quảng cáo dựa trên nội dung người dùng.
8. **Nhẹ trên máy yếu.** Đạt ngân sách hiệu năng trên laptop sinh viên phổ thông, có đường dự phòng khi GPU/driver lỗi.

## 8. Phạm vi và những gì KHÔNG làm (non-goals)

| Không làm | Lý do |
|---|---|
| Tự viết engine trình duyệt (HTML/CSS/JS) | Chi phí hàng nghìn người-năm; dùng Chromium. Theo dõi Servo, Ladybird như phương án dài hạn |
| Tự huấn luyện mô hình nền (foundation model) | Ngoài phạm vi. Dùng mô hình mã nguồn mở host trong nước hoặc dịch vụ AI của FPT |
| Chạy macro VBA | Rủi ro bảo mật cao; MVP chỉ giữ nguyên macro khi lưu, không thực thi |
| App mobile native trong MVP | Bản web (WASM) dùng được trên trình duyệt di động; app native để giai đoạn sau |
| Thay thế Zalo/Teams cho chat | Ngoài phạm vi; tích hợp chia sẻ link sang các kênh chat |

## 9. Bộ ứng dụng kết nối với nhau thế nào

```mermaid
flowchart LR
    ID[Tài khoản F-Eco / SSO] --> W[VietWord]
    ID --> C[VietCell]
    ID --> S[VietSlide]
    ID --> P[VietPDF]
    ID --> N[VietNotion]
    ID --> M[VietMail]
    ID --> K[VietCalendar]
    ID --> B[VietBrowser]
    C -- biểu đồ, bảng --> S
    C -- bảng nhúng --> W
    W -- xuất PDF --> P
    P -- chuyển sang Word --> W
    W -- nhập trang --> N
    M -- lời mời họp .ics --> K
    K -- nhắc lịch, thông báo --> M
    N -- trang lịch, cơ sở dữ liệu ngày --> K
    B -- chạy bản web của mọi app, Store --> ID
    M -- tệp đính kèm mở bằng --> W & C & S & P
```

## 10. Chỉ số thành công

**North Star Metric:** *Số người dùng tạo hoặc chỉnh sửa ít nhất một tài liệu có chia sẻ/cộng tác trong tuần* (Weekly Active Collaborators). Chỉ số này phản ánh cả việc dùng thật lẫn hiệu ứng lan truyền trong nhóm.

| Nhóm | Chỉ số | Mục tiêu pilot (học kỳ đầu, đề xuất) |
|---|---|---|
| Kích hoạt | % người đăng ký tạo tài liệu đầu tiên trong 24 giờ | ≥ 60% |
| Giữ chân | % người dùng còn hoạt động ở tuần thứ 4 | ≥ 35% |
| Tương thích | % file trong bộ corpus mở không lỗi hiển thị nghiêm trọng | ≥ 95% (docx), ≥ 93% (xlsx), ≥ 90% (pptx) |
| Chất lượng | Tỷ lệ phiên không crash | ≥ 99,5% |
| Hài lòng | NPS sinh viên pilot | ≥ 20 |
| Lan truyền | Số người được mời trung bình trên mỗi người dùng hoạt động | ≥ 1,5 |

Các con số là giả thuyết ban đầu, sẽ hiệu chỉnh sau 4 tuần pilot.

## 11. Câu hỏi mở cần mentor/PO trả lời

| # | Câu hỏi | Ảnh hưởng tới |
|---|---|---|
| Q1 | F-Eco, F-Launcher, Store là hệ thống đã có hay VietSoft phải xây? Có tài liệu API chưa? | Kiến trúc định danh, cài đặt, thông báo |
| Q2 | Mục tiêu pilot: học kỳ nào, bao nhiêu sinh viên, cơ sở nào? | Roadmap, ưu tiên MVP |
| Q3 | Có cam kết dùng hạ tầng FPT Cloud / FPT AI Factory cho SaaS và AI không? | ADR AI gateway, chi phí |
| Q4 | VietSoft sẽ mở mã nguồn (open source) hay giữ nội bộ? | Chiến lược fork, license AGPL của Stalwart |
| Q5 | Đối tượng học sinh dưới 18 tuổi có trong pilot đầu không? | Yêu cầu đồng ý của phụ huynh, lọc nội dung AI |
| Q6 | Ngân sách và số người cho mỗi app (ngoài PIC)? | Phạm vi MVP từng app |
