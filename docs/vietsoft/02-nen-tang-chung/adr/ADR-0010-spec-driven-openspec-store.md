# ADR-0010: Phát triển theo đặc tả với OpenSpec, dùng một Spec Store chung

| Thuộc tính | Giá trị |
|---|---|
| Trạng thái | **Đề xuất** |
| Ngày | 07/12/2026 |
| Phạm vi | Quy trình của cả dự án |
| Hướng dẫn | [../../01-quy-trinh/02-huong-dan-openspec.md](../../01-quy-trinh/02-huong-dan-openspec.md) |

## 1. Bối cảnh

Đội dùng AI coding agent để viết mã (giống ArtCraft). Yêu cầu nằm rải rác trong bảng tính, chat, tài liệu. 8 app dùng chung nền tảng. Mentor gợi ý tìm hiểu OpenSpec.

## 2. Phương án

| Phương án | Ưu | Nhược |
|---|---|---|
| **A. OpenSpec 2.0 + Stores** | Nhẹ, Markdown thuần, hỗ trợ 30+ AI tool, có mô hình store cho yêu cầu dùng chung nhiều repo; MIT | Stores còn beta |
| B. GitHub Spec Kit | Kỹ lưỡng | Nặng, nhiều cổng cứng (theo so sánh của chính OpenSpec) |
| C. Jira/Confluence + prompt thủ công | Quen thuộc | AI agent không đọc trực tiếp; yêu cầu lệch khỏi mã |

## 3. Quyết định

**A.** Cụ thể:

- Repo `vietsoft-specs` là Spec Store, BA sở hữu. Thư mục [../../openspec/](../../../../openspec) trong bộ tài liệu này là bản khởi tạo.
- Mỗi repo app có `openspec/` riêng cho change chỉ thuộc app; requirement dùng chung nằm trong store.
- `openspec/config.yaml` chứa bối cảnh VietSoft và luật viết spec (tiếng Việt, scenario tiếng Việt bắt buộc, mã truy vết).
- Tắt telemetry của OpenSpec trên mọi máy.
- Jira (hoặc công cụ quản lý công việc của FPT) vẫn dùng để theo dõi tiến độ; mỗi ticket trỏ tới change OpenSpec.

## 4. Hệ quả

- BA viết tiêu chí chấp nhận ở dạng scenario, AI agent và QA dùng chung.
- Cần 1 buổi đào tạo 2 giờ cho toàn đội (BA chủ trì) trong Sprint 0.
- Rủi ro: tính năng Stores thay đổi khi còn beta. Giảm thiểu: cấu trúc `openspec/` chuẩn vẫn dùng được trong từng repo nếu bỏ Stores.
