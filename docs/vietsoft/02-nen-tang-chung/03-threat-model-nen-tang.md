# 03. Threat model nền tảng VietSoft (bản ngắn)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-SEC-03 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Phương pháp | STRIDE theo ranh giới tin cậy + OWASP Top 10 for LLM Applications (2025) cho phần AI |
| Người lập | BA (nháp) → Security champion hoàn thiện |

Threat model riêng của từng app nằm trong PRD tương ứng (mục "Threat model ngắn"). Tài liệu này chỉ phủ phần dùng chung.

---

## 1. Ranh giới tin cậy

```mermaid
flowchart LR
    U((Người dùng)) --> APP[App trên máy người dùng]
    F[/File từ bên ngoài<br/>email, Zalo, USB/] -->|TB1: nội dung không tin cậy| APP
    APP -->|TB2: Internet| GW[API Gateway]
    GW --> SVC[Dịch vụ Cloud]
    SVC --> DB[(Lưu trữ)]
    SVC -->|TB3| LLM[Mô hình AI]
    SVC -->|TB4| EXT[Dịch vụ bên ngoài<br/>CA, mail ngoài, AI nước ngoài]
    UP[Upstream mã nguồn<br/>ArtCraft, Chromium, crates] -->|TB5: chuỗi cung ứng| CI[CI/CD của FPT]
    CI -->|bản ký số| APP
```

| Ranh giới | Mô tả | Giả định |
|---|---|---|
| TB1 | File và nội dung do người khác tạo đi vào app | **Mọi file đều có thể độc hại** |
| TB2 | App nói chuyện với Cloud qua Internet | Mạng không tin cậy |
| TB3 | Dịch vụ gọi mô hình AI | Đầu ra mô hình không tin cậy; đầu vào có thể chứa prompt injection |
| TB4 | Dịch vụ gọi bên thứ ba | Bên thứ ba có thể lộ dữ liệu |
| TB5 | Mã nguồn upstream và dependency đi vào sản phẩm | Upstream có thể bị chiếm quyền |

## 2. Tài sản

| Tài sản | Mức nhạy cảm | Ghi chú |
|---|---|---|
| Nội dung tài liệu, thư, lịch của người dùng | Cao | Có thể chứa dữ liệu cá nhân, bí mật kinh doanh |
| Thông tin xác thực (token, mật khẩu ứng dụng, khóa PGP, chứng thư ký số) | Rất cao | Lộ là mất tài khoản hoặc bị giả mạo chữ ký |
| Dữ liệu cá nhân của học sinh, sinh viên | Rất cao | Luật BVDLCN, Luật Trẻ em |
| Khóa ký bản phát hành | Rất cao | Lộ là kẻ tấn công phát tán bản cập nhật độc hại cho mọi người dùng |
| Lịch sử duyệt web, mật khẩu đã lưu (VietBrowser) | Rất cao | |
| Nhật ký kiểm toán | Trung bình | Cần cho điều tra sự cố |

## 3. Bảng mối đe dọa chính

Khả năng (K) và Ảnh hưởng (A) chấm 1–3. Mức = K × A. Mức ≥ 6 là **Cao**.

| ID | STRIDE | Ranh giới | Kịch bản | K | A | Mức | Biện pháp | Chủ |
|---|---|---|---|---|---|---|---|---|
| PLT-SEC-01 | T, E | TB1 | File docx/xlsx/pptx/pdf độc hại khai thác lỗi parser (zip bomb, XML entity, ảnh dị dạng) | 3 | 3 | **9** | Rust an toàn bộ nhớ; fuzzing liên tục mọi parser; giới hạn kích thước giải nén và số phần tử; không xử lý DTD; giải mã ảnh trong giới hạn tài nguyên | PIC app + Security |
| PLT-SEC-02 | E | TB1 | Tài liệu chứa nội dung thực thi: macro VBA, JavaScript trong PDF, DDE, liên kết `file://`, chế độ Python trong ô | 2 | 3 | **6** | Không chạy macro; JavaScript PDF chạy trong sandbox có giới hạn (PdfCraft đã có giới hạn ngân sách), tắt được; hỏi trước khi mở liên kết ngoài; Python trong ô tắt mặc định | PIC Cell, PDF |
| PLT-SEC-03 | T | TB1 | Xuất CSV chứa công thức bị chèn (CSV injection: ô bắt đầu bằng `=`, `+`, `-`, `@`) | 2 | 2 | 4 | Cảnh báo/thoát ký tự khi xuất CSV từ dữ liệu không tin cậy | PIC Cell |
| PLT-SEC-04 | S, I | TB2 | Đánh cắp token đăng nhập trên máy | 2 | 3 | **6** | Token trong kho khóa hệ điều hành; refresh token xoay vòng; thu hồi phiên từ trang tài khoản | Nền tảng |
| PLT-SEC-05 | I | TB2 | Link chia sẻ bị lộ, người lạ đọc được tài liệu | 3 | 2 | **6** | Mặc định chia sẻ trong tổ chức; link công khai có hạn, có mật khẩu tùy chọn; tổ chức có thể cấm link công khai; nhật ký truy cập | Nền tảng |
| PLT-SEC-06 | E | TB2 | Lỗi phân quyền (IDOR) cho phép đọc tài liệu người khác qua API | 2 | 3 | **6** | Kiểm tra quyền ở mọi API theo tài nguyên; test phân quyền tự động; pentest trước pilot | Backend |
| PLT-SEC-07 | I | TB3 | Prompt injection: tài liệu, trang web, email chứa lệnh ẩn khiến trợ lý AI lộ dữ liệu hoặc làm hành động ngoài ý muốn (LLM01) | 3 | 3 | **9** | Coi nội dung là dữ liệu, tách khỏi chỉ dẫn hệ thống; AI chỉ gọi được danh sách lệnh cho phép; xác nhận trước hành động không hoàn tác; không cho AI tự gửi dữ liệu ra ngoài | KhoaHLD + anhpt140 |
| PLT-SEC-08 | I | TB3, TB4 | Dữ liệu cá nhân gửi tới mô hình hoặc dịch vụ nước ngoài (LLM02) | 2 | 3 | **6** | PII Shield; mặc định chỉ mô hình trong nước; chính sách tổ chức; nhật ký | Nền tảng AI |
| PLT-SEC-09 | I | TB3 | RAG trả về đoạn tài liệu mà người hỏi không có quyền xem (LLM08) | 2 | 3 | **6** | Lọc theo ACL **trước** khi truy hồi (đúng thiết kế của VietNotion); test với tài khoản thiếu quyền | anhpt140 |
| PLT-SEC-10 | T | TB3 | Đầu ra AI chứa mã/HTML/công thức độc hại được chèn vào tài liệu (LLM05) | 2 | 2 | 4 | Chèn đầu ra qua lớp lệnh với kiểu dữ liệu rõ ràng; làm sạch HTML; không tự chạy công thức lấy dữ liệu ngoài | PIC app |
| PLT-SEC-11 | D | TB3 | Lạm dụng AI làm cạn hạn mức/GPU (LLM10) | 2 | 2 | 4 | Hạn mức theo người dùng và tổ chức; giới hạn độ dài ngữ cảnh; phát hiện bất thường | Nền tảng AI |
| PLT-SEC-12 | T, E | TB5 | Commit độc hại trong upstream (ArtCraft, crate phụ thuộc, Chromium) đi vào bản phát hành | 1 | 3 | 3 | Pin theo commit; review diff upstream mỗi lần merge; `cargo vet`, `cargo deny`; build tái lập; SBOM | Tech Lead |
| PLT-SEC-13 | T | TB5 | Lộ khóa ký bản phát hành hoặc chiếm máy chủ cập nhật | 1 | 3 | 3 | Khóa trong HSM; ký trên máy build riêng; app kiểm tra chữ ký; tách khóa theo kênh (beta/stable) | DevOps |
| PLT-SEC-14 | R | TB2 | Người dùng/quản trị chối bỏ đã xóa hoặc chia sẻ tài liệu | 2 | 2 | 4 | Nhật ký kiểm toán không sửa được, lưu theo thời hạn chính sách | Nền tảng |
| PLT-SEC-15 | I | — | Telemetry/crash report vô tình chứa nội dung tài liệu hoặc dữ liệu cá nhân | 2 | 2 | 4 | Opt-in; lọc dữ liệu tại máy trước khi gửi; review mẫu crash report | Nền tảng |
| PLT-SEC-16 | S | TB2 | Trang giả mạo đăng nhập VietSoft/F-Eco (phishing) | 3 | 2 | **6** | MFA; passkey; VietBrowser và VietMail cảnh báo tên miền giả; truyền thông cho sinh viên | Nền tảng + Browser + Mail |

## 4. Rủi ro AI theo OWASP LLM Top 10 (2025): đối chiếu nhanh

| OWASP | Có liên quan? | Xử lý ở |
|---|---|---|
| LLM01 Prompt Injection | Rất cao (Browser agent, Mail tóm tắt, Notion hỏi đáp) | PLT-SEC-07 |
| LLM02 Sensitive Information Disclosure | Cao | PLT-SEC-08 |
| LLM03 Supply Chain (mô hình, dataset) | Trung bình | Chỉ dùng mô hình từ nguồn đã duyệt, kiểm tra checksum |
| LLM04 Data and Model Poisoning | Thấp (không huấn luyện trên dữ liệu người dùng) | PLT-LEG-09 |
| LLM05 Improper Output Handling | Trung bình | PLT-SEC-10 |
| LLM06 Excessive Agency | Cao (Browser agent, AI điều khiển app) | Danh sách lệnh cho phép, xác nhận người dùng (PLT-NFR-53) |
| LLM07 System Prompt Leakage | Thấp | Không đặt bí mật trong system prompt |
| LLM08 Vector and Embedding Weaknesses | Trung bình | PLT-SEC-09 |
| LLM09 Misinformation | Trung bình | Trích dẫn nguồn khi tóm tắt/hỏi đáp; nhãn "do AI tạo" |
| LLM10 Unbounded Consumption | Trung bình | PLT-SEC-11 |

## 5. Hoạt động bảo mật theo giai đoạn

| Giai đoạn | Hoạt động |
|---|---|
| Sprint 0 | Bật `cargo deny`, `cargo audit`, SBOM trong CI; chọn Security champion cho mỗi nhóm app |
| Trước pilot nội bộ | Fuzzing parser chạy liên tục; review phân quyền API; threat model từng app được duyệt |
| Trước pilot sinh viên | Pentest bên ngoài cho Cloud và VietBrowser; DPIA hoàn tất; quy trình xử lý sự cố |
| GA | Chương trình báo lỗi bảo mật (security.txt, kênh tiếp nhận); cam kết thời gian vá |
