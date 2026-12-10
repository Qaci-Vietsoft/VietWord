# 02. Yêu cầu chung cho mọi app (phi chức năng và tiếng Việt)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-NFR-02 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Spec liên quan | `openspec/specs/platform-vietnamese-text/spec.md` |

Mọi PRD tham chiếu mã `PLT-NFR-xx` ở đây và chỉ viết thêm yêu cầu riêng của app.

---

## 1. Máy chuẩn để đo

Ngân sách hiệu năng đo trên **máy chuẩn**, đại diện cho laptop sinh viên phổ thông:

| Thành phần | Máy chuẩn | Máy tối thiểu (phải chạy được, có thể chậm hơn) |
|---|---|---|
| CPU | Intel Core i5 thế hệ 10 (ví dụ i5-1035G1) hoặc AMD Ryzen 5 3500U | Intel Core i3 thế hệ 8 |
| RAM | 8 GB | 4 GB |
| GPU | Đồ họa tích hợp (Intel UHD/Iris, Radeon Vega) | Không có driver DirectX 12 (chạy đường dự phòng OpenGL hoặc CPU) |
| Ổ đĩa | SSD | HDD |
| Màn hình | 1920×1080, scale 125% | 1366×768, scale 100% |
| Hệ điều hành | Windows 11 | Windows 10 22H2, Ubuntu 22.04, macOS 13 |
| Mạng (cho bản web) | 20 Mbps | 5 Mbps |

> Đề xuất: mượn 3 máy ở phòng lab FPT làm máy đo chuẩn cố định, ghi cấu hình vào repo.

## 2. Tiếng Việt (PLT-NFR-VI)

| Mã | Yêu cầu | Ưu tiên |
|---|---|---|
| PLT-NFR-VI-01 | Mọi ô nhập chữ SHALL nhận đúng tiếng Việt từ các bộ gõ trong ma trận mục 3: không lặp ký tự, không mất ký tự, con trỏ đúng vị trí | Must |
| PLT-NFR-VI-02 | Văn bản SHALL được chuẩn hóa về Unicode NFC khi lưu và khi so sánh; dữ liệu NFD nhập vào (tên file macOS, chữ sao chép từ một số PDF) được chuyển sang NFC | Must |
| PLT-NFR-VI-03 | Tìm kiếm SHALL không phân biệt dấu và hoa thường theo mặc định ("nguyen" tìm ra "Nguyễn", "duong" tìm ra "đường"); kết quả khớp đúng dấu được xếp trước | Must |
| PLT-NFR-VI-04 | Sắp xếp chữ SHALL theo thứ tự chữ cái tiếng Việt (a ă â b c d đ e ê g h i k l m n o ô ơ p q r s t u ư v x y) và thứ tự dấu theo quy tắc collation của CLDR cho locale `vi` | Must |
| PLT-NFR-VI-05 | Font mặc định của giao diện và tài liệu mới SHALL hiển thị đủ 134 ký tự có dấu tiếng Việt (chữ thường + hoa), không chồng dấu, không cắt dấu ở dòng trên cùng của ô/khung | Must |
| PLT-NFR-VI-06 | Khi tài liệu dùng font không có trên máy (ví dụ Times New Roman), hệ thống SHALL thay bằng font tương thích mét có đủ dấu tiếng Việt để bố cục trang không đổi, và thông báo cho người dùng | Must |
| PLT-NFR-VI-07 | Định dạng số, ngày, tiền tệ theo locale `vi-VN` (1.234.567,89; dd/mm/yyyy; ₫) là mặc định khi giao diện tiếng Việt; người dùng đổi được sang dấu chấm thập phân | Must |
| PLT-NFR-VI-08 | Khi mở văn bản thuần, CSV, hoặc tài liệu dùng font TCVN3 (.VnTime…) hay VNI (VNI-Times…), hệ thống SHALL phát hiện và đề xuất chuyển sang Unicode | Should (MVP cho Cell, Word) |
| PLT-NFR-VI-09 | Giao diện tiếng Việt có văn phong nhất quán theo [bảng thuật ngữ](#9-bảng-thuật-ngữ-giao-diện) | Must |
| PLT-NFR-VI-10 | Đếm từ theo quy ước của Word (đếm theo khoảng trắng, mỗi âm tiết là một "từ"), có tùy chọn hiển thị số âm tiết và số ký tự | Should |

## 3. Ma trận kiểm thử bộ gõ tiếng Việt

Đây là bài test bắt buộc cho mọi app có ô nhập chữ. Kết quả lưu ở `test-results/ime-matrix-<app>-<ngày>.md`.

### 3.1. Bộ gõ và nền tảng

| # | Nền tảng | Bộ gõ | Kiểu gõ | Bắt buộc ở MVP |
|---|---|---|---|---|
| I1 | Windows 10/11 | Unikey 4.6 (bảng mã Unicode dựng sẵn) | Telex, VNI | ✅ |
| I2 | Windows 10/11 | Unikey, bật "Luôn sử dụng clipboard cho Unicode" | Telex | ✅ |
| I3 | Windows 10/11 | EVKey | Telex | ✅ |
| I4 | Windows 10/11 | OpenKey | Telex | ◻ |
| I5 | Windows 10/11 | Bàn phím tiếng Việt có sẵn của Windows | Telex | ✅ |
| I6 | macOS | Bộ gõ tiếng Việt có sẵn | Telex, VNI, Simple Telex | ✅ |
| I7 | macOS | EVKey/OpenKey | Telex | ◻ |
| I8 | Linux (X11 và Wayland) | ibus-bamboo | Telex | ✅ |
| I9 | Linux | fcitx5-unikey / fcitx5-bamboo | Telex | ◻ |
| I10 | Web (Chrome, Edge, Firefox trên Windows) | I1, I3, I5 | Telex | ✅ |
| I11 | Android | Gboard, Laban Key | Telex, bàn phím thường | ✅ (bản web) |
| I12 | iOS/iPadOS | Bàn phím tiếng Việt có sẵn | Telex, VNI | ◻ |

### 3.2. Ca kiểm thử

| # | Ca | Đầu vào (Telex) | Kết quả mong đợi |
|---|---|---|---|
| C1 | Từ cơ bản | `Tieesng Vieejt` | "Tiếng Việt" |
| C2 | Chữ đ và dấu móc | `ddwowfng nguwowfi` | "đường người" |
| C3 | Âm tiết khó | `khuyrru`, `thuowr`, `quoocs`, `giaawjt giuix` | "khuỷu", "thuở", "quốc", "giặt giũ" |
| C4 | Chữ hoa | `DDAWJNG` | "ĐẶNG" |
| C5 | Gõ nhanh | Đoạn 200 ký tự ở ~80 từ/phút | Không mất, không lặp ký tự |
| C6 | Sửa dấu | Gõ `tieesng` rồi gõ `f` | Dấu đổi thành "tiềng" (hành vi chuẩn của bộ gõ) |
| C7 | Xóa lùi | Gõ "Việt", Backspace 1 lần | Còn "Việ" (hoặc theo bộ gõ), không xóa 2 ký tự |
| C8 | Thay thế vùng chọn | Bôi đen một từ rồi gõ | Từ cũ bị thay hoàn toàn |
| C9 | Vị trí đặc biệt | Đầu tài liệu, trong ô bảng, thanh công thức, ô tìm kiếm, bình luận, hộp thoại đổi tên | Như C1–C4 |
| C10 | Hoàn tác | Gõ 3 từ, Ctrl+Z | Hoàn tác theo từ, không theo từng ký tự trung gian của bộ gõ |
| C11 | Tự động sửa / gợi ý bật | Gõ C1 khi AutoCorrect và gợi ý đang bật | Không xung đột, không chèn ký tự lạ |
| C12 | Ô mật khẩu | Gõ khi bộ gõ bật | Hành vi theo chuẩn hệ điều hành, không lộ preedit |
| C13 | Kết quả là NFC | Kiểm tra mã ký tự của "ế" | U+1EBF (một code point) |
| C14 | Preedit hiển thị | macOS, Linux | Có gạch chân vùng đang soạn, vị trí ứng viên đúng cạnh con trỏ |

## 4. Hiệu năng (PLT-NFR-PERF)

| Mã | Chỉ tiêu (máy chuẩn) | Giá trị |
|---|---|---|
| PLT-NFR-01 | Khởi động lạnh đến lúc gõ được (desktop) | ≤ 2,0 giây |
| PLT-NFR-02 | Độ trễ gõ phím đến khi hiện chữ | p95 ≤ 16 ms, p99 ≤ 33 ms |
| PLT-NFR-03 | Cuộn, phóng to | ≥ 50 khung hình/giây |
| PLT-NFR-04 | Bộ nhớ khi mở tài liệu điển hình | ≤ 400 MB |
| PLT-NFR-05 | Bản web: tải lần đầu / có cache (20 Mbps) | ≤ 6 giây / ≤ 2 giây |
| PLT-NFR-06 | CPU khi để yên | ≤ 1% |
| PLT-NFR-07 | Trên máy tối thiểu | Mọi chỉ tiêu ≤ 2 lần máy chuẩn |

Chỉ tiêu riêng (mở file, tính toán…) nằm trong PRD từng app.

## 5. Độ tin cậy (PLT-NFR-REL)

| Mã | Yêu cầu | Giá trị |
|---|---|---|
| PLT-NFR-10 | Lưu tự động bản khôi phục | Mỗi 30 giây khi có thay đổi |
| PLT-NFR-11 | Sau khi app bị tắt đột ngột, mở lại SHALL đề xuất khôi phục | Mất tối đa 30 giây công việc |
| PLT-NFR-12 | Tỷ lệ phiên không crash | Pilot ≥ 99,5%, GA ≥ 99,8% |
| PLT-NFR-13 | File hỏng hoặc không hỗ trợ không được làm crash app; hiển thị lỗi tiếng Việt dễ hiểu, mở phần đọc được | Must |
| PLT-NFR-14 | Lưu file SHALL giữ nguyên phần app không hiểu (pass-through): macro, SmartArt, đối tượng nhúng lạ | Must |
| PLT-NFR-15 | Đồ họa: nếu DirectX 12/Vulkan không khởi tạo được, tự chuyển sang đường dự phòng và ghi log | Must |
| PLT-NFR-16 | Dịch vụ cloud: độ sẵn sàng | ≥ 99,5%/tháng (pilot), ≥ 99,9% (GA) |

## 6. Tương thích định dạng (PLT-NFR-COMPAT)

| Mã | Yêu cầu | Giá trị mục tiêu MVP |
|---|---|---|
| PLT-NFR-20 | Corpus docx tiếng Việt mở không lỗi hiển thị nghiêm trọng | ≥ 95% |
| PLT-NFR-21 | Corpus xlsx: giá trị công thức sau khi tính lại khớp với giá trị đã lưu | ≥ 98% số ô |
| PLT-NFR-22 | Corpus pptx mở không lỗi hiển thị nghiêm trọng | ≥ 90% |
| PLT-NFR-23 | Lưu rồi mở lại bằng Microsoft Office không báo lỗi "file bị hỏng" | 100% corpus |
| PLT-NFR-24 | Bộ chấm điểm corpus tự động chạy trong CI mỗi đêm, báo cáo xu hướng | Must |

Thang chấm từng file: 0 = không mở được; 1 = mở được nhưng sai nghiêm trọng; 2 = lệch nhỏ; 3 = như bản gốc.

## 7. Bảo mật nền tảng (PLT-NFR-SEC)

| Mã | Yêu cầu |
|---|---|
| PLT-NFR-30 | Mọi kết nối mạng dùng TLS 1.2+ (ưu tiên 1.3); không cho tắt kiểm tra chứng chỉ |
| PLT-NFR-31 | Token đăng nhập lưu trong kho khóa của hệ điều hành (Windows Credential Manager, macOS Keychain, Secret Service), không lưu dạng văn bản |
| PLT-NFR-32 | Bản cài đặt và bản cập nhật được ký số bằng khóa của FPT; app kiểm tra chữ ký trước khi cài cập nhật |
| PLT-NFR-33 | Mọi parser định dạng file (docx, xlsx, pptx, pdf, eml, ics, csv) có fuzz test chạy liên tục; giới hạn kích thước giải nén (chống zip bomb), không xử lý DTD/thực thể ngoài trong XML |
| PLT-NFR-34 | Mã `unsafe` trong Rust phải được review riêng và ghi lý do |
| PLT-NFR-35 | Dữ liệu cloud mã hóa khi lưu (AES-256 hoặc tương đương); khóa quản lý bằng KMS |
| PLT-NFR-36 | Dependency được quét lỗ hổng và license trong CI (`cargo deny`, `cargo audit`); có SBOM cho mỗi bản phát hành |

## 8. Quyền riêng tư, trợ năng, bản địa hóa, cập nhật

| Mã | Yêu cầu |
|---|---|
| PLT-NFR-40 | Telemetry và báo cáo crash tắt mặc định, bật khi người dùng đồng ý; không gửi nội dung tài liệu, đường dẫn file hay tên người dùng |
| PLT-NFR-41 | Trợ năng đạt WCAG 2.2 mức AA với các phần giao diện chính; dùng được hoàn toàn bằng bàn phím; screen reader (NVDA, Narrator, VoiceOver, Orca) đọc được nhãn nút và nội dung |
| PLT-NFR-42 | Giao diện hỗ trợ phóng to 200% không vỡ bố cục; có chế độ tương phản cao và chế độ tối |
| PLT-NFR-43 | Toàn bộ chuỗi giao diện tách ra file dịch (dùng hệ thống `craft-i18n`), tiếng Việt là mặc định, có tiếng Anh |
| PLT-NFR-44 | Cập nhật qua F-Launcher, phát hành theo tầng (1% → 10% → 100%), rollback được; có bộ cài offline cho phòng máy và tổ chức không có Internet |

## 9. Bảng thuật ngữ giao diện

Dùng thống nhất ở mọi app. Ưu tiên thuật ngữ người dùng Office tiếng Việt đã quen.

| Tiếng Anh | Dùng | Không dùng |
|---|---|---|
| File (menu) | Tệp | File |
| Save / Save As | Lưu / Lưu thành | Ghi |
| Undo / Redo | Hoàn tác / Làm lại | Quay lại |
| Insert | Chèn | Thêm vào |
| Format | Định dạng | |
| Review | Xem lại | Duyệt |
| Track changes | Theo dõi thay đổi | |
| Comment | Bình luận | Chú thích (dễ nhầm với footnote) |
| Footnote | Chú thích cuối trang | |
| Share | Chia sẻ | |
| Sign in | Đăng nhập | |
| Spreadsheet / Sheet | Bảng tính / Trang tính | |
| Cell | Ô | |
| Slide / Presentation | Trang chiếu (slide) / Bản trình chiếu | |
| Template | Mẫu | Khuôn |
| AI-generated | Do AI tạo | |
| Workspace | Không gian làm việc | |

## 10. Yêu cầu chung cho tính năng AI (PLT-NFR-AI)

| Mã | Yêu cầu |
|---|---|
| PLT-NFR-50 | Phản hồi AI dạng stream; ký tự đầu tiên ≤ 2 giây (p95) với mô hình mặc định |
| PLT-NFR-51 | PII Shield thêm ≤ 300 ms (p95) cho mỗi yêu cầu |
| PLT-NFR-52 | Mọi thay đổi tài liệu do AI thực hiện undo được bằng một lần Hoàn tác |
| PLT-NFR-53 | AI không tự thực hiện hành động không hoàn tác được (gửi mail, xóa, chia sẻ ra ngoài, thanh toán) khi chưa có xác nhận của người dùng |
| PLT-NFR-54 | Hạn mức sử dụng AI theo gói; khi hết hạn mức, thông báo rõ ràng và các tính năng không dùng AI vẫn hoạt động |
| PLT-NFR-55 | Tham chiếu yêu cầu pháp lý PLT-LEG-20…24 (gắn nhãn, minh bạch, nhật ký, phân loại rủi ro, bảo vệ trẻ em) |
