# 02. Phân công và onboarding

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-TEAM-02 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Người viết | BA |
| Trạng thái | Draft, chờ mentor duyệt |

## 1. Sơ đồ đội

| Vai trò | Người | Phạm vi | Ghi chú |
|---|---|---|---|
| Mentor / người quyết định cuối | Mentor | Định hướng, duyệt Cổng 1 và 3 | |
| BA | (bạn) | Tầm nhìn, PRD, spec OpenSpec, truy vết, sổ rủi ro, điều phối Three Amigos | Sở hữu repo `vietsoft-specs` |
| PIC VietWord | LamTHH | Tự phát triển, tham khảo WordCraft (ADR-0013) | |
| PIC VietCell | HuyNV99 | Fork GridCraft | Đã có phân tích kỹ thuật chi tiết |
| PIC VietSlide | LongTG | Fork DeckCraft | |
| PIC VietPDF | trinm94 | Fork PdfCraft | Kiêm đầu mối CA (LG5) |
| PIC VietBrowser (duyệt web) | phucttm2 | Chromium fork, dữ liệu, bảo mật, Store | |
| PIC VietBrowser (AI) | KhoaHLD | Trợ lý AI trong trình duyệt | Kiêm đầu mối OWASP LLM cho cả nhóm |
| PIC VietMail | TinPT19 | Client thư, vận hành Stalwart lab | |
| PIC VietCalendar | HuyVD31 | Client lịch, âm lịch, đặt phòng | |
| PIC VietNotion | anhpt140 | Trang/khối, tìm kiếm, PII Shield | Thiết kế PII Shield dùng chung (ADR-0005) |

**Vai trò còn thiếu (đề xuất mentor bổ sung):**

| Vai trò | Vì sao cần | Có thể kiêm tạm |
|---|---|---|
| Tech Lead | Duyệt ADR, thống nhất kiến trúc giữa 8 app | Mentor |
| QA | Viết test theo scenario, chạy ma trận IME, corpus tương thích file | Mỗi PIC tự test chéo app của người khác |
| Security champion | Review threat model, theo dõi bản vá | KhoaHLD (AI), phucttm2 (trình duyệt) |
| Kỹ sư build/release trình duyệt | BRW-OPS-01..03 cần người trực | Chưa có người kiêm phù hợp: **rủi ro R-03** |
| UX designer | Thống nhất giao diện 8 app, thuật ngữ | BA lo bảng thuật ngữ; giao diện theo `craft-ui` |

## 2. Lộ trình onboarding (Sprint 0, 2 tuần)

| Ngày | Việc | Đầu ra |
|---|---|---|
| 1 | Đọc theo thứ tự: [README](../README.md) → [tầm nhìn](../00-dinh-huong/01-tam-nhin-san-pham.md) → [quy trình](../01-quy-trinh/01-quy-trinh-ba-po.md) → PRD app của mình | Ghi 3 câu hỏi gửi BA |
| 2 | Đọc [kiến trúc](../02-nen-tang-chung/01-kien-truc-tong-the.md), [NFR](../02-nen-tang-chung/02-yeu-cau-chung-nfr.md) (đặc biệt mục tiếng Việt), [threat model nền tảng](../02-nen-tang-chung/03-threat-model-nen-tang.md), ADR liên quan | Ghi chú các ADR ảnh hưởng tới app của mình |
| 3 | Cài công cụ: Git, Rust stable (rustup); OpenSpec 2.3+ qua npm (cần Node.js ≥ 22.20.0) hoặc bản standalone không cần Node (lệnh `openspec install`, xem [hướng dẫn](../01-quy-trinh/02-huong-dan-openspec.md) §3); tắt telemetry | `openspec --version` chạy được; `openspec validate --all` không lỗi |
| 4–5 | Build upstream (4 app office: repo ArtCraft tương ứng; Browser: Chromium; Mail/Calendar: Stalwart lab; Notion: chạy demo egui + Loro) | Ảnh chụp app chạy + ghi thời gian build |
| 6–8 | Việc S0 riêng theo thẻ việc ở mục 4 | Báo cáo theo template |
| 9 | Viết change OpenSpec đầu tiên (bài tập), tự chạy `openspec validate` | Pull request vào `vietsoft-specs` |
| 10 | Demo nội bộ 10 phút/người: upstream có gì, thiếu gì, đề xuất | Slide hoặc demo trực tiếp |

## 3. Lộ trình học kỹ năng

| Chủ đề | Ai cần | Tài liệu | Mức đạt sau S1 |
|---|---|---|---|
| Rust cơ bản | Tất cả trừ phucttm2 (C++) | The Rust Programming Language (sách chính thức), chương 1–10, 13, 15–16 | Đọc hiểu và sửa được crate của upstream |
| egui/eframe | Office + Mail/Calendar/Notion | Demo egui chính thức; mã `craft-ui` của ArtCraft | Tự làm một màn hình nhỏ |
| OOXML | LamTHH, HuyNV99, LongTG | ECMA-376 Phần 1 (chỉ phần của app mình); [hướng dẫn RE hợp pháp](../01-quy-trinh/03-reverse-engineering-hop-phap.md) | Giải nén và đọc được XML của file mẫu |
| PDF | trinm94 | ISO 32000-2 (phần annotation, chữ ký), tài liệu PAdES | Giải thích được cấu trúc chữ ký PDF |
| Chromium | phucttm2 | Tài liệu build và kiến trúc đa tiến trình của Chromium; brave-core | Build và thêm một patch đơn giản |
| JMAP, iCalendar | TinPT19, HuyVD31 | RFC 8620, 8621, 5545, 5546 | Gọi được API JMAP của Stalwart lab |
| Unicode tiếng Việt, IME | Tất cả | [NFR mục 2–3](../02-nen-tang-chung/02-yeu-cau-chung-nfr.md); [ADR-0007](../02-nen-tang-chung/adr/ADR-0007-xu-ly-tieng-viet.md) | Giải thích được NFC/NFD, chạy ma trận IME |
| Bảo mật | Tất cả | STRIDE; OWASP LLM Top 10 2025; [template threat model](../01-quy-trinh/templates/threat-model-template.md) | Tự viết threat model ngắn cho change của mình |
| OpenSpec | Tất cả | [Hướng dẫn OpenSpec](../01-quy-trinh/02-huong-dan-openspec.md) | Viết change qua Cổng 1 không cần sửa lớn |
| Làm việc với AI agent | Tất cả | `AGENTS.md`/`CLAUDE.md` của ArtCraft; quy định về mã do AI sinh trong [hướng dẫn RE](../01-quy-trinh/03-reverse-engineering-hop-phap.md) | Biết khi nào **không** được dùng mã do AI sinh (đóng góp Stalwart) |

## 4. Thẻ việc Sprint 0 – S2 theo người

Mỗi thẻ có: mục tiêu, việc, đầu ra, DoD, người review. Chi tiết sprint sau nằm ở mục "Phân công" cuối mỗi PRD.

### LamTHH (VietWord)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Nắm workspace `vw-*` và cách làm test trước; học cách WordCraft làm (không chép mã) |
| Việc | Đọc `AGENTS.md` của repo VietWord và [ADR-0013](../02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md); đọc WordCraft để học; VI-3 (thu thập 50 file TCVN3/VNI); VI-4 (nguồn từ điển license mở); đọc change mẫu `vietword-add-vietnamese-spellcheck` và bổ sung `design.md` |
| Đầu ra | Ghi chép điều học được từ bản tham khảo; bộ file mẫu; bảng nguồn từ điển; design.md |
| DoD | Báo cáo trả lời có/không cho từng tính năng trong bảng phân công; design.md qua review của Tech Lead |
| Review | BA (báo cáo), Tech Lead (design) |

### HuyNV99 (VietCell)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Biến 5 cảnh báo ⚠ trong phân tích của mình thành change có test |
| Việc | A1–A5 với GridCraft; VI-1 và VI-2 (bộ test tên người, đọc số thành chữ); viết test tái hiện cho CEL-F2.8 (công thức sâu) và CEL-F3.6 (sắp xếp chênh lệch nhỏ) |
| Đầu ra | Báo cáo; 2 bộ test; 2 test tái hiện lỗi |
| DoD | Test tái hiện chạy đỏ trên upstream, có issue/ghi chú gửi upstream nếu là lỗi chung |
| Review | BA, Tech Lead |

### LongTG (VietSlide)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Thống nhất kế hoạch kỹ thuật với DeckCraft thay vì viết lại |
| Việc | A1–A5 với DeckCraft; so sánh kế hoạch cũ (ffmpeg-next) với `craft-video` ([SLD-PRD §4](../03-ung-dung/vietslide/PRD.md)); lập `fonts-vi.md` (font đủ dấu, license phân phối được) |
| Đầu ra | Báo cáo; bảng so sánh; danh mục font |
| DoD | Mỗi font có license và kết quả test 134 ký tự |
| Review | BA, pháp chế (license font) |

### trinm94 (VietPDF)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Xác định PdfCraft có gì cho OCR, ký số; mở kênh với CA |
| Việc | A1–A5 với PdfCraft; LG5 (danh sách CA, middleware, API ký từ xa); chuẩn bị SPK-PDF-01 (mượn 1 USB token thật) |
| Đầu ra | Báo cáo; bảng CA |
| DoD | ≥ 4 CA có đầu mối kỹ thuật |
| Review | BA, mentor |

### phucttm2 (VietBrowser: duyệt web)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Build được Chromium, hiểu mô hình lớp patch |
| Việc | Build Chromium stable; đọc brave-core và ungoogled-chromium; lập bảng dịch vụ Google trong bản build (giữ/gỡ/thay) |
| Đầu ra | Hướng dẫn build; bảng dịch vụ |
| DoD | Người khác build lại được theo hướng dẫn; mỗi dịch vụ có đề xuất |
| Review | Tech Lead |

### KhoaHLD (VietBrowser: AI)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Thiết kế an toàn cho trợ lý AI trước khi viết tính năng |
| Việc | Tóm tắt OWASP LLM Top 10 2025 và các công bố về prompt injection trên trình duyệt AI; LG2 cùng BA và anhpt140 (đọc Luật AI); bắt đầu bộ test prompt injection |
| Đầu ra | Ghi chú 2 trang; bộ ≥ 30 trang độc hại mẫu |
| DoD | Trình bày cho cả nhóm; bộ test chạy được trong CI |
| Review | BA, Security champion |

### TinPT19 (VietMail)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Có máy chủ thư lab và biết rủi ro lớn nhất của client |
| Việc | Dựng Stalwart lab (tên miền thử, SPF/DKIM/DMARC); teardown Thunderbird Android; chuẩn bị 200 thư HTML mẫu cho SPK-MAL-01 |
| Đầu ra | Máy chủ lab; teardown; bộ thư mẫu |
| DoD | Thư từ lab vào hộp thư đến Gmail; bộ thư mẫu đã xóa thông tin cá nhân |
| Review | Tech Lead |

### HuyVD31 (VietCalendar)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Chốt cách làm âm lịch và đặt phòng trước khi code giao diện |
| Việc | Đọc RFC lịch; thử CalDAV + Scheduling trên Stalwart lab (dùng chung với TinPT19); lập bảng tham chiếu âm lịch 1900–2100 từ nguồn công khai; trả lời 7 điểm ⚠ trong [CAL-PRD §4](../03-ung-dung/vietcalendar/PRD.md) |
| Đầu ra | Ghi chú; bảng tham chiếu; phản hồi 7 điểm |
| DoD | Mỗi điểm ⚠ có hướng xử lý được Tech Lead đồng ý |
| Review | BA, Tech Lead |

### anhpt140 (VietNotion)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Xác nhận nền tảng dữ liệu (Loro) và tách luồng sản phẩm với luồng đánh giá |
| Việc | SPK-NTN-01; kiểm tra license mô hình embedding và Presidio; phản hồi 8 điểm ⚠ trong [NTN-PRD §4](../03-ung-dung/vietnotion/PRD.md); thống nhất PII Shield dùng chung với KhoaHLD |
| Đầu ra | Báo cáo spike; bảng license; phản hồi ⚠ |
| DoD | Kết luận Loro đạt/không đạt NFR; mô hình nào dùng được |
| Review | Tech Lead, BA |

### BA (bạn)

| Mục | Nội dung |
|---|---|
| Mục tiêu | Mọi PIC có đầu vào rõ ràng; câu hỏi mở được trả lời trước khi chặn tiến độ |
| Việc | Gửi bộ tài liệu cho mentor; đặt lịch trả lời Q1–Q6 và câu hỏi mở của từng PRD; LG1 (gửi danh sách ⚖️ cho pháp chế); khởi tạo repo `vietsoft-specs` với thư mục `openspec/` này; điều phối Three Amigos từ S1; khảo sát nhanh 20 sinh viên FPT (M1 trong [phân tích thị trường](../00-dinh-huong/02-phan-tich-thi-truong.md)) |
| Đầu ra | Biên bản trả lời câu hỏi; repo specs; kết quả khảo sát |
| DoD | Không câu hỏi "chặn" nào quá 1 sprint chưa có người trả lời |
| Review | Mentor |

## 5. Nhịp làm việc và báo cáo

| Hoạt động | Khi nào | Ai | Đầu ra |
|---|---|---|---|
| Standup | Hằng ngày, 15 phút (hoặc viết trong kênh chat trước 10:00) | Tất cả | Hôm qua, hôm nay, vướng mắc |
| Three Amigos | Thứ Ba, thứ Năm | BA + PIC + QA | Change qua Cổng 1 |
| Sprint review + demo | Thứ Sáu cuối sprint | Tất cả + mentor | Demo theo scenario |
| Retro | Sau review | Tất cả | 1–3 cải tiến cho sprint sau |
| Báo cáo tuần cho mentor | Thứ Sáu | BA | Theo mẫu dưới |

**Mẫu báo cáo tuần (BA gửi mentor):**

```text
Tuần: …    Sprint: …
1. Đã xong (theo change/requirement ID)
2. Kế hoạch tuần tới
3. Vướng mắc cần mentor quyết (kèm hạn)
4. Rủi ro mới hoặc thay đổi mức (ID trong sổ rủi ro)
5. Chỉ số: số change qua Cổng 1 / Cổng 3; lỗi Critical đang mở
```

## 6. Quy tắc phối hợp

1. Không bắt đầu code tính năng khi change chưa qua Cổng 1 (trừ spike, có nhãn `spike`).
2. Câu hỏi về yêu cầu hỏi BA trong kênh chung, không hỏi riêng, để mọi người cùng thấy câu trả lời.
3. Thay đổi ảnh hưởng nhiều app (ví dụ `vs-text-vi`, định danh) phải có change `platform-*` riêng.
4. Review pull request trong 1 ngày làm việc.
5. Mọi tài liệu ghi handle (ví dụ HuyNV99), không ghi email cá nhân.
