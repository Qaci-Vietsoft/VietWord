# VietWord

Trình soạn thảo văn bản của bộ VietSoft (FPT): mở và lưu .docx tương thích Microsoft Word, có tính năng tiếng Việt (chính tả, tìm không dấu, sắp xếp theo chữ cái tiếng Việt, mẫu báo cáo FPT, mẫu NĐ 30) và sẵn sàng cho AI agent (agent-ready).

VietWord do đội VietSoft tự phát triển bằng Rust ([ADR-0013](docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md)). Đội có đọc các trình soạn thảo mã nguồn mở license MIT/Apache để học cách làm, nhưng không chép mã và không dùng tên của dự án khác.

## Đọc gì trước

| Bạn là | Đọc |
|---|---|
| Dev mới | [ADR-0013](docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md) → [PRD](docs/vietsoft/03-ung-dung/vietword/PRD.md) → [spec](openspec/specs/vietword/spec.md) → change đang làm trong [openspec/changes/](openspec/changes/) |
| AI coding agent | [openspec/config.yaml](openspec/config.yaml) (bối cảnh, luật viết) → `tasks.md` của change được giao |
| QA | Các `spec.md`: mỗi Scenario là một test chấp nhận |

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| [openspec/](openspec/) | Spec OpenSpec của VietWord và các spec nền tảng nó phụ thuộc. Xem [openspec/README.md](openspec/README.md) |
| [docs/vietsoft/](docs/vietsoft/) | Tài liệu BA/PO: định hướng, quy trình, kiến trúc, ADR, PRD, kế hoạch |

## Quy trình

Spec-driven theo [OpenSpec](https://github.com/Fission-AI/OpenSpec) và **test-driven**:

1. Mỗi thay đổi là một thư mục trong `openspec/changes/` gồm proposal, design, tasks và delta spec.
2. Mỗi Scenario trong `spec.md` thành một test, viết trước khi cài đặt (đỏ).
3. Viết mã ít nhất để test qua (xanh), rồi dọn mã khi test vẫn xanh.

```powershell
npm install -g @fission-ai/openspec@latest
openspec config set telemetry.enabled false
openspec list
openspec validate --all --strict
```
