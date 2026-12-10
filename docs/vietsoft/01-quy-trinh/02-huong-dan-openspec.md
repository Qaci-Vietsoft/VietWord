# 02. Hướng dẫn OpenSpec cho VietSoft

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-PRC-02 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 (theo README OpenSpec trên GitHub cùng ngày) |
| Liên quan | [ADR-0010](../02-nen-tang-chung/adr/ADR-0010-spec-driven-openspec-store.md), thư mục [../openspec/](../../../openspec) |

---

## 1. OpenSpec là gì, vì sao mentor nhắc tới

**OpenSpec** (Fission-AI, license MIT) là một framework "spec-driven development": trước khi để AI coding agent viết mã, người và AI thống nhất **đặc tả** dưới dạng file Markdown trong thư mục `openspec/` của repo. Mỗi thay đổi có một thư mục riêng chứa lý do, yêu cầu, thiết kế và danh sách việc.

Lý do nó quan trọng với VietSoft:

- Đội đông thực tập sinh, dùng AI agent để viết mã (giống cách ArtCraft làm). Không có spec, AI làm theo prompt trong chat và kết quả khó đoán.
- 8 app dùng chung nền tảng (tài khoản, AI gateway, tiếng Việt). Cần **một nguồn sự thật** cho yêu cầu dùng chung.
- BA viết spec một lần, Dev, QA và AI agent đọc cùng một file. Tiêu chí chấp nhận chính là scenario trong spec.

## 2. Những điểm mới của OpenSpec 2.0

| Điểm | Nội dung |
|---|---|
| Skills thay cho lệnh `/opsx:*` của 1.x | Gọi trong AI assistant: `/openspec-explore`, `/openspec-propose`, `/openspec-apply-change`, `/openspec-archive-change` (Codex dùng `$` thay `/`) |
| Profile mở rộng | `openspec-new-change`, `openspec-continue-change`, `openspec-ff-change`, `openspec-verify-change`, `openspec-bulk-archive-change`, `openspec-onboard`. Bật bằng `openspec config profile`, áp dụng bằng `openspec update` |
| **Stores (beta)** | Lập kế hoạch trong **một repo riêng** có cùng cấu trúc `openspec/`, chia sẻ bằng `git push`. Hợp với tính năng trải nhiều repo và yêu cầu do một nhóm sở hữu, nhiều nhóm dùng |
| Cấu hình dự án | `openspec/config.yaml` với `schema: spec-driven`, mục `context` (bối cảnh, công nghệ, quy ước) và `rules` cho specs/tasks/design |
| Hỗ trợ công cụ | 30+ AI assistant (Claude Code, Codex, Cursor…) |
| Telemetry | Thu thập thống kê ẩn danh (tên lệnh, phiên bản). **VietSoft tắt** theo nguyên tắc riêng tư: `openspec config set telemetry.enabled false` hoặc biến môi trường `OPENSPEC_TELEMETRY=0` |

## 3. Cài đặt (Windows)

Chọn một trong hai cách. Cách dùng npm cần Node.js ≥ 22.20.0.

```powershell
npm install -g @fission-ai/openspec@latest
```

```powershell
openspec config set telemetry.enabled false
```

Khởi tạo trong repo của app:

```powershell
openspec init
```

> Script cài đặt một dòng (`irm https://openspec.dev/cli/install.ps1 | iex`) cũng có trong README, nhưng chạy script tải từ Internet cần đọc nội dung trước. Ưu tiên cài qua npm từ registry nội bộ của FPT nếu có.

## 4. Thiết kế "Spec Store" cho VietSoft

Đề xuất dùng mô hình Stores: một repo kế hoạch chung `vietsoft-specs` (chính là thư mục `openspec/` trong bộ tài liệu này), và mỗi repo app có thư mục `openspec/` riêng cho thay đổi chỉ thuộc app đó.

```text
vietsoft-specs/                      ← Spec Store dùng chung (BA sở hữu)
└── openspec/
    ├── config.yaml                  ← bối cảnh VietSoft + luật viết spec
    ├── specs/                       ← hành vi ĐANG chạy (nguồn sự thật)
    │   ├── platform-vietnamese-text/spec.md
    │   ├── platform-identity/spec.md
    │   ├── platform-ai-gateway/spec.md
    │   ├── vietword/spec.md
    │   ├── vietcell/spec.md
    │   ├── vietslide/spec.md
    │   ├── vietpdf/spec.md
    │   ├── vietbrowser/spec.md
    │   ├── vietmail/spec.md
    │   ├── vietcalendar/spec.md
    │   └── vietnotion/spec.md
    └── changes/                     ← thay đổi ĐANG đề xuất
        ├── vietword-add-vietnamese-spellcheck/
        │   ├── proposal.md          ← vì sao, phạm vi, ảnh hưởng
        │   ├── design.md            ← cách làm kỹ thuật
        │   ├── tasks.md             ← checklist triển khai
        │   └── specs/vietword/spec.md   ← delta: ADDED/MODIFIED/REMOVED
        └── archive/                 ← change đã xong, có tiền tố ngày
```

**Quy ước đặt tên capability:**

| Loại | Mẫu tên | Ví dụ |
|---|---|---|
| Nền tảng dùng chung | `platform-<miền>` | `platform-vietnamese-text`, `platform-identity`, `platform-ai-gateway`, `platform-sync` |
| App | `<app>` (khi spec còn nhỏ) | `vietcell` |
| App, khi spec lớn | `<app>-<miền>` | `vietcell-csv`, `vietcell-sort-filter` |

Khi một `spec.md` vượt khoảng 40 requirement, tách thành nhiều capability theo epic.

## 5. Quy tắc viết spec của VietSoft

Các quy tắc này đã được ghi vào `openspec/config.yaml` để AI agent tự tuân theo.

1. **Viết theo hành vi người dùng thấy được.** Requirement mô tả kết quả, không mô tả cài đặt. Cài đặt để trong `design.md`.
2. **Dùng SHALL/MUST** cho bắt buộc, SHOULD cho khuyến nghị. Giữ từ khóa tiếng Anh để công cụ nhận diện, phần còn lại viết tiếng Việt.
3. **Mỗi requirement có ít nhất 2 scenario:** một trường hợp thành công, một trường hợp lỗi hoặc biên.
4. **Scenario dùng GIVEN / WHEN / THEN / AND**, in đậm từ khóa, mỗi bước một dòng gạch đầu dòng.
5. **Gắn mã tính năng** trong ngoặc ở tiêu đề requirement, ví dụ `(CEL-F3.4)`, để truy vết về PRD.
6. **Bắt buộc có scenario tiếng Việt** cho mọi tính năng nhập, hiển thị, tìm kiếm, sắp xếp chữ.
7. **Số liệu cụ thể** cho hiệu năng và giới hạn ("≤ 2 giây", "tối đa 10.000 mục").
8. **Không viết requirement phủ định về cài đặt** ("không dùng thư viện X"). Nếu là ràng buộc kỹ thuật, đưa vào ADR.

### Định dạng chuẩn

```markdown
# vietcell Specification

## Purpose
Mô tả ngắn gọn capability này phục vụ ai, làm gì.

## Requirements

### Requirement: Nhập CSV với bảng mã tiếng Việt cũ (CEL-F8.2)
Hệ thống SHALL cho người dùng chọn bảng mã khi nhập CSV, gồm UTF-8, UTF-16,
Windows-1258, TCVN3 và VNI, và SHALL tự đề xuất bảng mã khả dĩ nhất.

#### Scenario: File kế toán cũ mã TCVN3
- **GIVEN** file CSV lưu bằng TCVN3 chứa "NguyÔn V¨n TÌo"
- **WHEN** người dùng mở file
- **THEN** hộp thoại nhập đề xuất bảng mã TCVN3
- **AND** ô xem trước hiển thị "Nguyễn Văn Tèo"

#### Scenario: Người dùng chọn sai bảng mã
- **GIVEN** file UTF-8 có BOM
- **WHEN** người dùng chọn Windows-1258
- **THEN** hệ thống cảnh báo file có BOM UTF-8 và gợi ý đổi lại
```

### Delta trong một change

Trong `changes/<id>/specs/<capability>/spec.md` chỉ ghi phần thay đổi:

```markdown
## ADDED Requirements
### Requirement: ...

## MODIFIED Requirements
### Requirement: <tên đúng như trong specs hiện hành>
(nội dung đầy đủ sau khi sửa)

## REMOVED Requirements
### Requirement: ...
**Reason**: ...
**Migration**: ...

## RENAMED Requirements
- FROM: `### Requirement: Tên cũ`
- TO: `### Requirement: Tên mới`
```

## 6. Luồng làm việc hằng ngày

| Bước | Ai | Lệnh / skill | Kết quả |
|---|---|---|---|
| Khám phá | BA, PIC | `/openspec-explore` | Trao đổi với AI về phương án, chưa tạo file |
| Đề xuất | BA | `/openspec-propose vietcell-add-vietnamese-name-sort` | Tạo `changes/<id>/` với proposal, specs, design, tasks |
| Hoàn thiện | BA + PIC | Sửa trực tiếp file | BA chịu trách nhiệm proposal + specs; PIC chịu trách nhiệm design + tasks |
| Kiểm tra | BA | `openspec validate <id>` (xem `openspec --help` để biết cờ của bản đang cài) | Không lỗi định dạng |
| Review | Three Amigos | Pull request vào `vietsoft-specs` | Cổng 1 đạt |
| Triển khai | PIC (+AI agent) | `/openspec-apply-change` trong repo app | Mã + test theo tasks.md |
| Xác minh | QA | `/openspec-verify-change` (profile mở rộng) + test thủ công theo scenario | Báo cáo verify |
| Lưu trữ | BA | `/openspec-archive-change` | Specs được cập nhật, change chuyển vào `archive/` |

> **Mẹo cho người dùng AI agent:** README OpenSpec khuyên dọn context trước khi triển khai. Thực tế: mở phiên AI mới cho bước apply, chỉ đưa vào `proposal.md`, `design.md`, `tasks.md` và specs liên quan.

## 7. Ví dụ hoàn chỉnh

Xem change mẫu: [../openspec/changes/vietword-add-vietnamese-spellcheck/](../../../openspec/changes/vietword-add-vietnamese-spellcheck). Đây là bài tập đầu tiên đề xuất cho PIC VietWord (LamTHH): đọc hiểu, góp ý, rồi viết change thứ hai theo đúng khuôn.

## 8. Câu hỏi thường gặp

**Spec có thay PRD không?** Không. PRD trả lời "vì sao, cho ai, ưu tiên gì" ở mức sản phẩm. Spec trả lời "hệ thống phải làm gì, kiểm tra bằng scenario nào" ở mức tính năng. PRD trỏ tới spec, không chép lại.

**Ai được sửa `openspec/specs/`?** Chỉ qua archive một change đã phát hành. Không sửa tay.

**AI agent viết spec được không?** Được, `/openspec-propose` sinh bản nháp. BA phải đọc và chịu trách nhiệm từng dòng trước khi qua Cổng 1.

**Spec viết tiếng Việt hay tiếng Anh?** Tiếng Việt cho nội dung, giữ từ khóa SHALL/MUST/GIVEN/WHEN/THEN và tiêu đề `### Requirement:`, `#### Scenario:` bằng tiếng Anh để công cụ phân tích được.

## Nguồn

- https://github.com/Fission-AI/OpenSpec (README, thư mục `openspec/` và `openspec/config.yaml` của chính dự án; truy cập 07/12/2026)
- https://openspec.dev/docs (Quickstart, CLI, Stores)
