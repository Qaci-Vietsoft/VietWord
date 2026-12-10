# 01. Roadmap VietSoft (đề xuất)

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-RMP-01 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Trạng thái | Draft, chờ mentor và PO duyệt |

> Mốc thời gian dưới đây là **giả định làm việc** để các PIC lập kế hoạch sprint. Mốc pilot phụ thuộc câu hỏi Q2 (phạm vi pilot) trong [tầm nhìn sản phẩm](../00-dinh-huong/01-tam-nhin-san-pham.md) và lịch học kỳ của trường. Lịch nghỉ Tết theo phương án chính thức khi được công bố.
>
> **Cập nhật 07/12/2026:** định hướng desktop-first ([ADR-0011](../02-nen-tang-chung/adr/ADR-0011-desktop-first-windows-macos.md)) dời các mục bản web sang GA và có thể dời L2 của VietSlide sang Beta; AI ở MVP theo [ADR-0012](../02-nen-tang-chung/adr/ADR-0012-ai-byok-va-cong-mcp.md), nên mốc "AI Gateway + PII Shield" ở S4 đổi thành "`vs-ai-client` + cổng MCP". Bảng §4 chưa sửa, chờ PO duyệt hai ADR.

## 1. Các giai đoạn

| Giai đoạn | Thời gian (giả định) | Mục tiêu | Điều kiện ra (exit criteria) |
|---|---|---|---|
| **Sprint 0**: Onboarding và spike | 14/12 – 25/12/2026 | Mọi PIC build được upstream (VietWord: build workspace `vw-*` của mình), đọc xong tài liệu, chạy spike đầu tiên | Báo cáo A1–A5 của 4 app ArtCraft; Chromium build được; Stalwart lab gửi/nhận được thư; OpenSpec cài xong, telemetry tắt |
| **Giai đoạn 1**: MVP | 28/12/2026 – 26/03/2027 (S1–S6, nghỉ Tết giữa S3 và S4) | Tính năng Must của MVP trong từng PRD | Mọi requirement MVP có scenario pass; NFR tiếng Việt (IME, NFC, tìm không dấu) đạt; threat model từng app đã review |
| **Giai đoạn 2**: Hardening và dogfood | 29/03 – 23/04/2027 (S7–S8) | Nhóm dự án tự dùng bộ VietSoft hằng ngày | 0 lỗi Critical; crash-free ≥ 99% phiên; tài liệu hướng dẫn người dùng tiếng Việt |
| **Alpha pilot** | Học kỳ Summer 2027 (từ 05/2027) | 1–3 lớp/câu lạc bộ sinh viên FPT dùng thật | Đạt chỉ số pilot trong từng PRD; khảo sát hài lòng; DPIA đã duyệt |
| **Beta** | Học kỳ Fall 2027 (từ 09/2027) | Mở rộng sinh viên FPT; tính năng Beta (AI hỏi đáp, ký số, Store, đặt phòng…) | Hồ sơ phân loại rủi ro AI theo Luật AI; pentest bên ngoài; SLA vận hành |
| **GA** | Nửa đầu 2028 | Sinh viên rộng rãi, SME | Quyết định của PO dựa trên kết quả Beta |

## 2. Lịch sprint giai đoạn 1

| Sprint | Thời gian | Trọng tâm toàn dự án |
|---|---|---|
| S0 | 14/12 – 25/12/2026 | Onboarding, build upstream, spike nền tảng (SPK-PLT-01..03) |
| S1 | 28/12/2026 – 08/01/2027 | `vs-text-vi` bản đầu (normalize, fold, collate); spike từng app |
| S2 | 11/01 – 22/01 | Định danh (OIDC, ADR-0006); change đầu tiên của mỗi app qua Cổng 1 |
| S3 | 25/01 – 03/02 (ngắn) | Lưu cloud + chia sẻ cơ bản; IME test tự động trong CI |
| Nghỉ Tết | khoảng 04/02 – 14/02/2027 | Tết Đinh Mùi rơi vào 06/02/2027; theo lịch nghỉ chính thức |
| S4 | 15/02 – 26/02 | AI Gateway + PII Shield bản đầu; tính năng Must từng app |
| S5 | 01/03 – 12/03 | Tính năng Must từng app; tương thích file (bộ corpus) |
| S6 | 15/03 – 26/03 | Khóa tính năng MVP (feature freeze); sửa lỗi |
| S7 | 29/03 – 09/04 | Dogfood nội bộ; hiệu năng trên máy chuẩn |
| S8 | 12/04 – 23/04 | Sẵn sàng pilot: tài liệu, hỗ trợ, giám sát, DPIA |

## 3. Phụ thuộc và đường găng

```mermaid
flowchart LR
    T[vs-text-vi<br/>normalize, fold, collate, legacy] --> W[VietWord]
    T --> C[VietCell]
    T --> S[VietSlide]
    T --> P[VietPDF]
    T --> N[VietNotion]
    T --> M[VietMail]
    T --> K[VietCalendar]
    ID[Định danh OIDC<br/>ADR-0006] --> CL[Cloud lưu trữ + chia sẻ]
    CL --> W & C & S & P & N
    ID --> M & K & B[VietBrowser Store SSO]
    AI[AI Gateway + PII Shield<br/>ADR-0005] --> W & C & S & P & N & M & B
    ST[Stalwart lab<br/>ADR-0009] --> M & K
    CR[Hạ tầng build Chromium<br/>ADR-0008] --> B
    LO[Loro spike<br/>SPK-NTN-01] --> N
    LO --> S
```

**Đường găng (critical path):** `vs-text-vi` → định danh → cloud lưu trữ/chia sẻ. Nếu định danh chậm, mọi tính năng chia sẻ, cộng tác của 5 app chậm theo. Cần chốt câu hỏi Q1 (API F-Eco) **trước S2**.

**Hạng mục có thời gian chờ dài, phải bắt đầu ngay:**

| Hạng mục | Vì sao lâu | Bắt đầu |
|---|---|---|
| Xác nhận pháp lý các mục ⚖️ (LG1) | Cần phòng pháp chế | S0 |
| Hạ tầng build Chromium | Mua/cấp máy, cache build | S0 |
| Liên hệ CA cho ký số (LG5) | Đối tác bên ngoài | S0 |
| Xác minh OAuth Gmail cho VietMail (MAL-R1) | Quy trình của Google | S2 |
| Feed lịch học từ phòng đào tạo (CQ1) | Đơn vị khác trong trường | S1 |
| Mô hình AI host trong nước (Q3: FPT Cloud/AI Factory) | Hạ tầng, hợp đồng | S0 |

## 4. Phạm vi MVP theo ứng dụng (tóm tắt)

| App | PIC | MVP (Must) | Để sang Beta | PRD |
|---|---|---|---|---|
| VietWord | LamTHH | docx giữ nguyên, font tương thích, chính tả tiếng Việt, TCVN3/VNI, mục lục, đánh số trang theo section, chú thích, trích dẫn, track changes, bình luận, mẫu FPT, PDF, lưu cloud | Mẫu NĐ 30 + kiểm tra thể thức, AI viết lại, mail merge nâng cao | [PRD](../03-ung-dung/vietword/PRD.md) |
| VietCell | HuyNV99 | xlsx, công thức ≥ 98% khớp Excel, CSV bảng mã, định dạng vi-VN, VNWORDS, sắp xếp tên Việt, CF, pivot | AI công thức, Python | [PRD](../03-ung-dung/vietcell/PRD.md) |
| VietSlide | LongTG | pptx, theme font đủ dấu, presenter view, mẫu FPT, xuất PDF, khóa theo slide (L2) | AI tạo slide, điều khiển bằng điện thoại | [PRD](../03-ung-dung/vietslide/PRD.md) |
| VietPDF | trinm94 | Xem, tìm không dấu, chú thích chuẩn, tổ chức trang, form, bảo mật cơ bản, AI tóm tắt/hỏi đáp | Ký số, xác thực chữ ký, OCR, che thông tin | [PRD](../03-ung-dung/vietpdf/PRD.md) |
| VietBrowser | phucttm2, KhoaHLD | Duyệt web, dữ liệu + đồng bộ mã hóa, chặn quảng cáo, chống lừa đảo, cập nhật, tóm tắt trang | Store, dịch trang, agent thử nghiệm | [PRD](../03-ung-dung/vietbrowser/PRD.md) |
| VietMail | TinPT19 | Nhiều tài khoản, hội thoại, nhãn/bộ lọc, tìm không dấu, hẹn giờ/hoàn tác, mẫu sinh viên, cảnh báo lừa đảo | S/MIME, PGP, hộp thư chung, AI | [PRD](../03-ung-dung/vietmail/PRD.md) |
| VietCalendar | HuyVD31 | Lịch, lặp, lời mời, âm lịch, lặp theo ngày âm, ngày lễ từ xa, danh bạ | Rảnh bận, đặt phòng, trang đặt lịch hẹn, nhập lịch học | [PRD](../03-ung-dung/vietcalendar/PRD.md) |
| VietNotion | anhpt140 | Trang/khối, CSDL (bảng, Kanban), cộng tác L3, phân quyền, tìm kiếm tiếng Việt, nhập Notion, AI viết | Hỏi đáp toàn không gian, tự động hóa, API, xuất bản web | [PRD](../03-ung-dung/vietnotion/PRD.md) |

## 5. Cách roadmap được cập nhật

- BA cập nhật sau mỗi sprint review; thay đổi mốc giai đoạn phải được PO duyệt.
- Mỗi tính năng chỉ được xếp vào sprint khi change OpenSpec của nó qua Cổng 1 ([quy trình](../01-quy-trinh/01-quy-trinh-ba-po.md)).
- Rủi ro ảnh hưởng mốc được ghi vào [sổ rủi ro](03-risk-register.md).
