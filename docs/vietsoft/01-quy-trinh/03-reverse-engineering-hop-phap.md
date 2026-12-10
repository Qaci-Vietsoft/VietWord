# 03. Học hỏi từ đối thủ và mã nguồn mở: reverse engineering hợp pháp

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-PRC-03 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Duyệt bắt buộc | Pháp chế FPT, Tech Lead |

> Mentor gợi ý "có thể áp dụng reverse engineering để học hỏi". Tài liệu này quy định **làm thế nào cho đúng luật và không làm bẩn mã nguồn của VietSoft**. ArtCraft cũng làm đúng cách này: "clean-room: built from public specifications and observation".

---

## 1. Ba mức học hỏi

| Mức | Làm gì | Được phép? | Ví dụ |
|---|---|---|---|
| **1. Quan sát hành vi (black-box)** | Dùng sản phẩm như người dùng, ghi lại đầu vào/đầu ra, đo hiệu năng, chụp luồng | Được | Nhập công thức vào Excel và ghi kết quả để làm bộ test cho VietCell; đo thời gian Google Docs đồng bộ khi mất mạng |
| **2. Đọc đặc tả và mã nguồn mở** | Đọc đặc tả công khai, đọc mã nguồn mở theo đúng license | Được, theo license | Đọc ECMA-376 để hiểu `w:rPr`; đọc mã WordCraft (MIT/Apache) và dùng lại |
| **3. Phân tích file nhị phân, giao thức** | Mở file do phần mềm đóng sinh ra để hiểu cấu trúc; bắt gói tin của chính tài khoản mình để hiểu giao thức | Có điều kiện, pháp chế duyệt từng trường hợp ⚖️ | Mở một .xlsx do Excel lưu để xem Excel ghi thuộc tính nào |
| **Cấm** | Dịch ngược (decompile/disassemble) phần mềm đóng; dùng mã bị rò rỉ; vượt qua cơ chế bảo vệ kỹ thuật; vi phạm điều khoản dịch vụ; sao chép icon, hình ảnh, âm thanh, văn bản hướng dẫn của đối thủ | Không | — |

## 2. Quy trình clean-room cho phần nhạy cảm

Áp dụng khi cần tái hiện **hành vi tương thích** của phần mềm đóng (ví dụ: cách Word ngắt dòng, cách Excel làm tròn).

```mermaid
flowchart LR
    A[Nhóm quan sát<br/>dirty room] -->|chỉ chuyển ĐẶC TẢ<br/>bằng lời, bảng, test| B[Tài liệu đặc tả hành vi<br/>+ bộ test đầu vào/đầu ra]
    B --> C[Nhóm cài đặt<br/>clean room]
    C --> D[Mã VietSoft]
    E[Pháp chế/Tech Lead] -.review.-> B
```

| Quy tắc | Giải thích |
|---|---|
| Tách người | Người quan sát và người cài đặt cho cùng một tính năng là hai người khác nhau |
| Chỉ chuyển đặc tả | Không chuyển ảnh chụp mã, không chuyển đoạn mã, chỉ chuyển mô tả hành vi và bộ test |
| Lưu vết | Đặc tả hành vi lưu trong repo, có tên người viết và nguồn quan sát |
| Bộ test là tài sản chính | Một bộ test "đầu vào → kết quả Excel cho ra" có giá trị lâu dài hơn mọi ghi chú |

## 3. Nguồn đặc tả công khai nên dùng

| Lĩnh vực | Nguồn | App |
|---|---|---|
| OOXML | ECMA-376 (5 phần), ISO/IEC 29500; tài liệu Microsoft Open Specifications ([MS-DOCX], [MS-XLSX], [MS-PPTX], [MS-OI29500], [MS-OFFCRYPTO], [MS-CFB], [MS-XLS]) | Word, Cell, Slide |
| Công thức Excel | ECMA-376 Phần 1 §18.17; tài liệu hàm công khai của Microsoft; OpenFormula (ODF) | Cell |
| PDF | ISO 32000-2 (đã có bản miễn phí do PDF Association tài trợ); PDF/A ISO 19005; ETSI PAdES | PDF |
| Email | RFC 5322, 2045–2049, 9051, 8620/8621, 7208 (SPF), 6376 (DKIM), 7489 (DMARC) | Mail |
| Lịch | RFC 5545, 5546, 6047, 4791, 6638, 7529, 8984 | Calendar |
| Web | WHATWG HTML, CSS specs, Chromium design docs | Browser |
| Âm lịch | Thuật toán thiên văn công khai (Jean Meeus, *Astronomical Algorithms*); các bài viết của Hồ Ngọc Đức về âm lịch Việt Nam (kiểm tra license nếu dùng mã mẫu) | Calendar |

## 4. Bộ corpus kiểm thử

| Nguồn | Ghi chú |
|---|---|
| File do chính đội tạo bằng Office/Google (tài khoản hợp lệ) | Được dùng; ghi rõ phần mềm và phiên bản tạo ra |
| Tài liệu thật của FPT (bài tập, đồ án, biểu mẫu) | Chỉ dùng khi đã xin phép và **ẩn danh hóa** (xóa tên, mã sinh viên, điểm) |
| Bộ test của dự án mã nguồn mở (pdf.js, Apache POI, LibreOffice) | Kiểm tra license từng bộ trước khi đưa vào repo |
| Văn bản pháp luật, văn bản hành chính công khai | Nguồn tốt cho mẫu NĐ 30, tài liệu PDF ký số |

## 5. Ma trận license khi dùng mã nguồn mở

| License | Dùng trong client desktop/web | Dùng trên server | Điều kiện chính |
|---|---|---|---|
| MIT, BSD-2/3, Apache-2.0, ISC, Zlib | Được | Được | Giữ thông báo bản quyền, NOTICE (Apache), không dùng thương hiệu |
| MPL-2.0 | Được | Được | Công bố mã nguồn của **file** đã sửa |
| LGPL | Cẩn thận (liên kết động, cho phép thay thư viện) | Được | Pháp chế duyệt; Rust thường liên kết tĩnh nên khó đáp ứng |
| GPL-2.0/3.0 | **Không** trừ khi VietSoft mở mã toàn bộ app theo GPL | Được nếu không phân phối | Lan truyền license |
| AGPL-3.0 | **Không** | Được nếu chấp nhận công bố mã đã sửa cho người dùng qua mạng | Áp dụng cho Stalwart (đã có bản thương mại SELv2 thay thế) |
| SSPL, BSL, "source-available" | Không | Không, trừ khi pháp chế duyệt | Không phải mã nguồn mở |
| OFL (font) | Được | Được | Không bán font riêng lẻ; đổi tên nếu sửa font |
| CC BY / CC0 (dữ liệu, hình) | Được | Được | Ghi nguồn với CC BY |

Công cụ bắt buộc trong CI: `cargo deny check licenses` với danh sách cho phép ở trên; với JS/TS dùng công cụ tương đương.

## 6. Mã do AI sinh

- AI có thể sinh mã giống hệt mã có license hạn chế. Bật bộ lọc trùng khớp mã công khai (nếu công cụ AI hỗ trợ) và review như mã của người.
- Lưu ý khi đóng góp ngược: một số dự án **không nhận mã do LLM sinh**. Ví dụ: README của Stalwart ghi rõ "LLM-generated code is not accepted". Đọc `CONTRIBUTING.md` trước khi gửi PR upstream.

## 7. Mẫu teardown đối thủ

Mỗi PIC dùng [templates/competitive-teardown-template.md](templates/competitive-teardown-template.md) để phân tích 1 đối thủ trong Sprint 0. Kết quả teardown là **đặc tả hành vi + danh sách ý tưởng**, không phải ảnh chụp giao diện để sao chép.
