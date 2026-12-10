# 01. Kiến trúc tổng thể VietSoft (góc nhìn sản phẩm)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-ARC-01 |
| Phiên bản | 0.1 (đề xuất của BA để Tech Lead hoàn thiện) |
| Ngày | 07/12/2026 |
| Liên quan | Toàn bộ ADR trong [adr/](adr) |

> Tài liệu này mô tả kiến trúc ở mức đủ để BA, PIC và QA hiểu các khối chức năng và ranh giới trách nhiệm. Thiết kế chi tiết thuộc về Tech Lead.
>
> **Cập nhật 07/12/2026:** MVP chỉ làm app desktop Windows/macOS ([ADR-0011](adr/ADR-0011-desktop-first-windows-macos.md), [chia sẻ khi chỉ có desktop](04-desktop-first-va-chia-se.md)); AI dùng mô hình người dùng tự chọn và cổng MCP ([ADR-0012](adr/ADR-0012-ai-byok-va-cong-mcp.md)). Sơ đồ dưới đây vẫn là kiến trúc đích; các khối Cloud và AI Gateway không còn bắt buộc ở MVP.

---

## 1. Sơ đồ khối

```mermaid
flowchart TB
    subgraph Client["Ứng dụng phía người dùng"]
        direction LR
        D1["VietWord (Rust + egui, tự phát triển)<br/>VietCell / VietSlide / VietPDF (fork ArtCraft)<br/>Desktop + Web WASM"]
        D2["VietMail / VietCalendar / VietNotion<br/>(Rust + egui, xây mới trên craft-libs)<br/>Desktop + Web WASM"]
        D3["VietBrowser<br/>(Chromium fork)"]
        L["F-Launcher<br/>cài đặt, cập nhật"]
    end

    subgraph Shared["Thư viện dùng chung (crate vs-*)"]
        direction LR
        S1[vs-text-vi<br/>tiếng Việt]
        S2[vs-proof-vi<br/>chính tả]
        S3[vs-auth<br/>đăng nhập]
        S4[vs-sync<br/>đồng bộ, CRDT]
        S5[vs-ai-client<br/>trợ lý AI]
        S6[vs-ui<br/>giao diện chung]
    end

    subgraph Cloud["VietSoft Cloud (data center tại Việt Nam)"]
        direction LR
        G[API Gateway]
        IDP["Định danh<br/>F-Eco OIDC + SSO trường"]
        ST["Lưu trữ tài liệu<br/>object storage + phiên bản"]
        CO["Dịch vụ cộng tác<br/>relay CRDT, presence"]
        DS["Dịch vụ tài liệu<br/>chuyển đổi, preview, chỉ mục"]
        AI["AI Gateway<br/>PII Shield, định tuyến mô hình, RAG"]
        MS["Mail/Calendar server<br/>(Stalwart)"]
        NO["Thông báo<br/>trung tâm F-Eco"]
        AD["Quản trị tổ chức<br/>chính sách, nhật ký kiểm toán"]
        UP["Máy chủ cập nhật<br/>bản ký số"]
    end

    LLM["Mô hình AI host trong nước<br/>(mặc định)"]
    EXT["Dịch vụ ngoài<br/>(IMAP/SMTP bên ngoài, CA ký số,<br/>AI nước ngoài - tắt mặc định)"]

    D1 & D2 --> Shared
    Shared --> G
    D3 --> G
    L --> UP
    G --> IDP & ST & CO & DS & AI & MS & NO & AD
    AI --> LLM
    AI -.chỉ khi bật + qua PII Shield.-> EXT
    MS --> EXT
```

## 2. Các khối và trách nhiệm

| Khối | Trách nhiệm | Dùng bởi | Ghi chú |
|---|---|---|---|
| **App văn phòng** | Soạn thảo, tính toán, trình chiếu, PDF; đọc/ghi OOXML, PDF | Word, Cell, Slide, PDF | Cell, Slide, PDF fork ArtCraft ([ADR-0002](adr/ADR-0002-fork-artcraft-cho-office.md)); Word tự phát triển, chỉ tham khảo WordCraft ([ADR-0013](adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md)) |
| **App giao tiếp, tri thức** | Thư, lịch, trang/khối | Mail, Calendar, Notion | Xây mới bằng Rust + egui, dùng lại `craft-ui`, `craft-i18n` để đồng bộ giao diện với 4 app trên |
| **VietBrowser** | Duyệt web, chạy bản web của các app, Store | Browser | Chromium fork, xem [ADR-0008](adr/ADR-0008-trinh-duyet-chromium-fork.md) |
| **F-Launcher** | Cài đặt, cập nhật, quản lý phiên bản các app | Mọi app desktop | Tương tự `craft-launcher` của ArtCraft; cần làm rõ với nhóm F-Eco (câu hỏi Q1) |
| **vs-text-vi** | Chuẩn hóa NFC, gập dấu để tìm kiếm, thứ tự chữ cái tiếng Việt, tách họ/tên, đọc số thành chữ, chuyển mã TCVN3/VNI/Windows-1258, kiểm tra âm tiết hợp lệ | Mọi app | Xem [ADR-0007](adr/ADR-0007-xu-ly-tieng-viet.md). Ứng viên đóng góp ngược cho craft-libs |
| **vs-proof-vi** | Chính tả, gợi ý sửa, kiểm tra theo ngữ cảnh | Word, Slide, Mail, Notion | Cắm vào `craft-proof` ở các app dùng craft-libs; VietWord gọi qua `vw-engine` |
| **vs-auth** | Đăng nhập OIDC (PKCE), giữ token an toàn (keychain của hệ điều hành), chế độ offline | Mọi app | Xem [ADR-0006](adr/ADR-0006-dinh-danh-f-eco-oidc.md) |
| **vs-sync** | Lưu đám mây, đồng bộ offline, phiên bản, cộng tác CRDT | Mọi app có tài liệu | Xem [ADR-0004](adr/ADR-0004-crdt-loro-cho-cong-tac.md) |
| **vs-ai-client** | Gọi AI Gateway; điều khiển app qua lớp lệnh (command layer) có sẵn; hiển thị nhãn "do AI tạo" | Mọi app có AI | Xem [ADR-0005](adr/ADR-0005-ai-gateway-pii-shield.md) |
| **Định danh** | Tài khoản F-Eco, SSO với trường (SAML/OIDC), liên kết Google/Microsoft, MFA | Mọi app | Tài khoản trường là kênh chính cho sinh viên |
| **Lưu trữ tài liệu** | Lưu file, phiên bản, thùng rác, chia sẻ, quyền | Mọi app | Mã hóa khi lưu; khóa theo tổ chức (tùy chọn khách hàng giữ khóa) |
| **Dịch vụ cộng tác** | Chuyển tiếp cập nhật CRDT, presence (ai đang xem, con trỏ), khóa đối tượng | Word, Cell, Slide, Notion | Không giải mã nội dung khi có thể |
| **Dịch vụ tài liệu** | Chuyển đổi định dạng, ảnh thu nhỏ, trích văn bản để tìm kiếm, OCR | Mọi app | Chạy trong sandbox, giới hạn tài nguyên |
| **AI Gateway** | Xác thực, hạn mức, PII Shield, định tuyến mô hình, RAG có lọc quyền, ghi nhật ký | Mọi app | Mặc định chỉ gọi mô hình trong nước |
| **Mail/Calendar server** | SMTP, IMAP, JMAP, CalDAV, CardDAV, lọc spam | Mail, Calendar | Stalwart, xem [ADR-0009](adr/ADR-0009-backend-mail-lich-stalwart.md) |
| **Quản trị tổ chức** | Người dùng, nhóm, chính sách chia sẻ, chính sách AI, nhật ký kiểm toán, xuất dữ liệu | Admin (persona P5) | Cần cho bán hàng B2B và trường học |

## 3. Ba chế độ triển khai

| Chế độ | Mô tả | Đối tượng |
|---|---|---|
| **Desktop độc lập** | App chạy không cần tài khoản, lưu file cục bộ, mọi chức năng soạn thảo dùng được | Mọi người; điều kiện của trục tự chủ T3 |
| **SaaS VietSoft Cloud** | Tài khoản, đồng bộ, cộng tác, AI, mail/lịch, chạy tại data center ở Việt Nam | Sinh viên, SME |
| **On-premise** | Gói triển khai toàn bộ Cloud trong hạ tầng của khách hàng (Kubernetes) | Cơ quan, doanh nghiệp lớn |

## 4. Thang cộng tác L0–L3

Cộng tác thời gian thực trên tài liệu OOXML là phần khó nhất của cả bộ sản phẩm. Đề xuất đi theo bậc thang để sinh viên có giá trị sớm:

| Bậc | Tên | Người dùng thấy gì | Độ khó | Đề xuất áp dụng |
|---|---|---|---|---|
| **L0** | Lưu và chia sẻ | Lưu lên cloud, chia sẻ link xem/sửa, phiên bản | Thấp | MVP mọi app |
| **L1** | Cộng tác không đồng thời | Bình luận, @nhắc tên, đề xuất sửa (track changes), thông báo | Trung bình | MVP Word, Slide, Notion |
| **L2** | Cùng có mặt | Thấy ai đang mở, con trỏ, **khóa theo đối tượng** (một slide, một đoạn, một vùng ô) để hai người không sửa cùng chỗ | Trung bình–cao | MVP Slide (khóa theo slide), Beta Word/Cell |
| **L3** | Cùng sửa thời gian thực | Sửa cùng đoạn, gộp tự động bằng CRDT | Cao | MVP Notion (vì xây mới từ đầu trên CRDT); Beta/GA cho Word, Cell, Slide |

Lý do: VietNotion xây mới nên có thể đặt CRDT làm mô hình dữ liệu gốc từ đầu. Bốn app fork ArtCraft có mô hình tài liệu riêng, đưa CRDT vào cần thiết kế kỹ; L2 (khóa theo đối tượng) cho phần lớn giá trị với chi phí thấp hơn nhiều.

## 5. Luồng dữ liệu chính

### 5.1. Lưu và đồng bộ

1. Người dùng sửa tài liệu. App ghi cục bộ ngay (không chờ mạng).
2. `vs-sync` đẩy thay đổi lên Lưu trữ khi có mạng; xung đột được xử lý theo bậc cộng tác của app.
3. Dịch vụ tài liệu trích văn bản để tìm kiếm (đã gập dấu) và tạo ảnh thu nhỏ.

### 5.2. Gọi AI

1. Người dùng chọn "Tóm tắt" trong app. `vs-ai-client` gửi yêu cầu kèm ngữ cảnh tối thiểu.
2. AI Gateway kiểm tra quyền và chính sách tổ chức (AI có được bật không, dữ liệu được ra nước ngoài không).
3. PII Shield thay dữ liệu cá nhân (CCCD, SĐT, email, tên…) bằng placeholder nhất quán trong phiên.
4. Gọi mô hình trong nước. Kết quả đi ngược qua PII Shield để khôi phục placeholder.
5. App chèn kết quả với nhãn "do AI tạo" (PLT-LEG-20). Hành động thay đổi tài liệu đi qua lớp lệnh nên undo được.

### 5.3. Agent điều khiển app

Cùng hướng với ArtCraft (VietWord tự cài đặt trong `vw-engine`): mọi thao tác là một lệnh có ID. Trợ lý AI không truy cập trực tiếp mô hình tài liệu mà **gọi lệnh**, nhờ đó:

- Mọi thay đổi do AI làm đều undo được và ghi vào lịch sử.
- Có thể giới hạn danh sách lệnh AI được gọi (ví dụ không cho AI gửi mail, xóa file khi chưa được xác nhận).
- Kiểm thử tự động dùng cùng lớp lệnh.

## 6. Môi trường

| Môi trường | Mục đích | Dữ liệu |
|---|---|---|
| dev | Phát triển, mỗi PIC | Dữ liệu giả |
| staging | Tích hợp, QA, demo | Dữ liệu giả + corpus ẩn danh |
| pilot | Sinh viên pilot | Dữ liệu thật, có DPIA, có đồng ý |
| production | Phát hành chung | Dữ liệu thật |

## 7. Câu hỏi mở cho Tech Lead

| # | Câu hỏi |
|---|---|
| A1 | Hạ tầng Cloud: FPT Cloud (khu vực nào), Kubernetes được quản lý hay tự dựng? |
| A2 | Mô hình AI mặc định: dịch vụ FPT AI hay tự host mô hình mã nguồn mở? Ngân sách GPU? |
| A3 | Ngôn ngữ backend: Rust (đồng bộ với client, dùng chung crate) hay Go/Java theo năng lực đội? |
| A4 | Ba app Mail/Calendar/Notion có dùng chung một khung app (shell) egui không, hay mỗi app một repo? |
