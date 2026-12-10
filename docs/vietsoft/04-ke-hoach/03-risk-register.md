# 03. Sổ rủi ro dự án

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-RISK-03 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người sở hữu | BA (cập nhật mỗi sprint review) |

**Cách chấm:** Khả năng (K) và Tác động (T) từ 1 (thấp) đến 3 (cao). Điểm = K × T. Điểm ≥ 6: báo mentor hằng tuần; điểm 9: cần kế hoạch ứng phó trước sprint kế tiếp.

Rủi ro riêng của từng app nằm trong PRD (WRD-R, CEL-R, SLD-R, PDF-R, BRW-R, MAL-R, CAL-R, NTN-R) và [VS-ART-03](../00-dinh-huong/03-artcraft-va-chien-luoc-fork.md) (R-ART). Sổ này chỉ giữ rủi ro cấp dự án hoặc rủi ro app đủ lớn để ảnh hưởng mốc chung.

## 1. Sổ rủi ro

| ID | Nhóm | Rủi ro | K | T | Điểm | Dấu hiệu sớm | Giảm thiểu | Người theo dõi | Trạng thái |
|---|---|---|---|---|---|---|---|---|---|
| R-01 | Phạm vi | 8 app với đội thực tập sinh: phạm vi MVP quá rộng, không app nào đủ tốt để pilot | 3 | 3 | **9** | Sau S2, < 50% change Must qua Cổng 1 | MoSCoW chặt; S4 xem lại, cắt Should; cân nhắc pilot 4–5 app trước (Word, Cell, Slide, Notion, Calendar) | BA, mentor | Mở |
| R-02 | Upstream | ArtCraft thay đổi lớn, chậm lại hoặc ngừng; fork bị lệch | 2 | 3 | 6 | Không commit upstream > 4 tuần; thay đổi API `craft-*` lớn | Soft fork (ADR-0002); gộp upstream mỗi sprint; phần riêng trong `vs-*` | 4 PIC office | Mở |
| R-03 | Vận hành | Không đủ người và máy để build, vá Chromium đúng BRW-OPS-01 | 3 | 3 | **9** | Build > 6 giờ; bản vá Critical trễ > 72 giờ trong diễn tập | Kỹ sư build/release chuyên trách; nếu không có, lùi VietBrowser sau MVP hoặc giới hạn pilot | phucttm2, mentor | Mở |
| R-04 | Pháp lý | Các mục ⚖️ chưa được pháp chế xác nhận; hiểu sai luật dẫn tới làm lại | 2 | 3 | 6 | LG1 chưa có phản hồi sau 3 tuần | Gửi sớm (S0); đánh dấu requirement phụ thuộc; không phát hành tính năng phụ thuộc khi chưa xác nhận | BA | Mở |
| R-05 | Pháp lý AI | Thiếu hồ sơ phân loại rủi ro, gắn nhãn AI theo Luật AI 134/2025 khi pilot | 2 | 3 | 6 | Chưa có PLT-LEG-23 trước Beta | LG2; Labeler trong AI Gateway từ MVP; hồ sơ phân loại theo từng tính năng AI | BA, KhoaHLD, anhpt140 | Mở |
| R-06 | Phụ thuộc nội bộ | API F-Eco (SSO, F-Launcher, thông báo, Store) chưa có hoặc chưa ổn định | 2 | 3 | 6 | Q1 chưa trả lời trước S2 | Định danh VietSoft chạy độc lập, F-Eco là nhà cung cấp OIDC cắm vào sau (ADR-0006) | BA, mentor | Mở |
| R-07 | Kỹ thuật | Lỗi gõ tiếng Việt trong egui (IME, preedit) trên một số nền tảng | 2 | 3 | 6 | Ma trận IME có ca đỏ sau S2 | Test IME tự động từ S3; đóng góp sửa lỗi lên egui/winit; ưu tiên nền tảng Windows | Tất cả PIC dùng egui | Mở |
| R-08 | Kỹ thuật | Tương thích file Office không đạt mục tiêu, người dùng mất định dạng | 2 | 3 | 6 | Điểm tương thích corpus < 2/3 ở S5 | Pass-through (ADR-0003); corpus thật từ trường; ưu tiên loại tài liệu sinh viên dùng nhiều | LamTHH, HuyNV99, LongTG | Mở |
| R-09 | Bảo mật | Sự cố bảo mật công khai từ tính năng AI (agent trình duyệt, prompt injection qua thư, RAG lộ quyền) | 2 | 3 | 6 | Red team phát hiện lỗi mức Cao chưa sửa | Tính năng agent tắt mặc định; red team trước Beta; lọc ACL trước truy hồi | KhoaHLD, anhpt140 | Mở |
| R-10 | Riêng tư | Lộ dữ liệu cá nhân sinh viên (bao gồm người dưới 18 tuổi ở giai đoạn học sinh) | 1 | 3 | 3 | DPIA chưa duyệt trước pilot | DPIA (LG3); PII Shield; dữ liệu đặt tại Việt Nam; không mở cho học sinh trước khi trả lời Q5 | BA | Mở |
| R-11 | License | AGPL của Stalwart, license mô hình AI, font, bộ lọc quảng cáo không tương thích mô hình phát hành | 2 | 2 | 4 | Chưa có quyết định Q4 trước S4 | Checklist L1–L7; bảng license cho mọi phụ thuộc mới; pháp chế duyệt | BA | Mở |
| R-12 | Năng lực | Đội chưa quen Rust, Chromium, chuẩn file; tốc độ thấp ở 2–3 sprint đầu | 3 | 2 | 6 | Velocity S1–S2 thấp hơn kế hoạch > 40% | Lộ trình học (VS-TEAM-02 §3); pair programming; dùng AI agent theo quy định | Mentor | Mở |
| R-13 | Nhân sự | Thực tập sinh nghỉ giữa chừng hoặc đổi lịch học, mất kiến thức | 2 | 2 | 4 | Một PIC vắng > 1 tuần | Tài liệu trong OpenSpec và ADR; mỗi app có người dự phòng đọc hiểu mã | Mentor, BA | Mở |
| R-14 | Hạ tầng | Hạ tầng cloud và mô hình AI host trong nước chưa sẵn sàng khi pilot | 2 | 3 | 6 | Q3 chưa trả lời trước S4 | Chế độ không cloud (L0) vẫn dùng được; AI tắt được mà app vẫn chạy (PLT-NFR-54) | Mentor | Mở |
| R-15 | Thị trường | Sinh viên không đổi thói quen vì giảng viên, trường yêu cầu Google/Microsoft | 3 | 2 | 6 | Tỷ lệ dùng lại tuần 2 của pilot < 30% | Tương thích file và liên kết chia sẻ; vận động giảng viên trong lớp pilot; tính năng chỉ VietSoft có (tiếng Việt, âm lịch, mẫu FPT) | BA, PO | Mở |
| R-16 | Hiệu năng | Ứng dụng chậm trên máy chuẩn 8 GB, đặc biệt khi mở nhiều app cùng lúc | 2 | 2 | 4 | NFR hiệu năng đỏ ở S5 | Đo trên máy chuẩn từ S1; ngân sách RAM cho từng app | Tất cả PIC | Mở |
| R-17 | Đối tác | Không tích hợp được CA cho ký số hoặc OAuth Gmail đúng hạn | 2 | 2 | 4 | LG5 / MAL-R1 không tiến triển sau S2 | Chuyển ký số, Gmail OAuth sang Beta; MVP dùng IMAP mật khẩu ứng dụng nơi còn cho phép | trinm94, TinPT19 | Mở |
| R-18 | Chất lượng | Thiếu QA chuyên trách, lỗi lọt tới pilot | 3 | 2 | 6 | Lỗi do người dùng pilot báo > lỗi do đội tự tìm | Scenario OpenSpec là test chấp nhận; test chéo giữa các PIC; đề xuất bổ sung QA | BA, mentor | Mở |

## 2. Bản đồ nhiệt

| Khả năng \ Tác động | 1 Thấp | 2 Trung bình | 3 Cao |
|---|---|---|---|
| **3 Cao** | | R-12, R-15, R-18 | **R-01, R-03** |
| **2 Trung bình** | | R-11, R-13, R-16, R-17 | R-02, R-04, R-05, R-06, R-07, R-08, R-09, R-14 |
| **1 Thấp** | | | R-10 |

## 3. Hai rủi ro cần quyết định ngay

**R-01 (phạm vi):** BA đề xuất mentor cân nhắc chia pilot thành hai đợt. Đợt 1 gồm các app có upstream tốt nhất hoặc khác biệt rõ nhất với đối thủ: VietWord, VietCell, VietSlide, VietNotion, VietCalendar. Đợt 2 gồm VietPDF (sau khi có ký số), VietMail, VietBrowser.

**R-03 (Chromium):** Nếu không có kỹ sư build/release chuyên trách trước S2, đề xuất VietBrowser ở MVP chỉ phát hành nội bộ cho đội dự án, chưa đưa cho sinh viên. Một trình duyệt chậm vá là rủi ro bảo mật cho người dùng, lớn hơn lợi ích của việc có thêm một app trong pilot.

## 4. Lịch sử thay đổi

| Ngày | Thay đổi | Người |
|---|---|---|
| 07/12/2026 | Tạo sổ với 18 rủi ro | BA |
