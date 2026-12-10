# VietWord

Trình soạn thảo văn bản của bộ VietSoft (FPT): mở và lưu .docx tương thích Microsoft Word, có tính năng tiếng Việt (chính tả, tìm không dấu, sắp xếp theo chữ cái tiếng Việt, mẫu báo cáo FPT, mẫu NĐ 30) và sẵn sàng cho AI agent (agent-ready).

VietWord do đội VietSoft tự phát triển bằng Rust ([ADR-0013](docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md)).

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

## Chạy thử

Cần Rust 1.95 trở lên ([rustup.rs](https://rustup.rs)). Trên Windows:

```powershell
git clone https://github.com/Qaci-Vietsoft/VietWord.git
cd VietWord
git switch feat/app-shell
cargo run --release -p vw-app
```

Lần đầu biên dịch mất vài phút. Mở sẵn một tệp: `cargo run --release -p vw-app -- "D:\tai-lieu.docx"`. Tệp chạy được nằm ở `target\release\vietword.exe`.

Bản hiện tại có thẻ Tệp (mới, mở, lưu, lưu thành .docx, thoát có hỏi lưu), Trang chủ (hoàn tác, bộ nhớ tạm, sao định dạng, phông, cỡ, đậm, nghiêng, gạch chân, gạch ngang, chỉ số trên/dưới, màu chữ, tô sáng, xóa định dạng, danh sách, thụt lề, căn lề, giãn dòng, kiểu đoạn, tìm, thay thế, chọn tất cả) và Xem (thu phóng). Các thẻ khác đang làm.

## Quy trình

Spec-driven theo [OpenSpec](https://github.com/Fission-AI/OpenSpec) và **test-driven** (luật chi tiết trong [AGENTS.md](AGENTS.md)):

1. Mỗi thay đổi là một thư mục trong `openspec/changes/` gồm proposal, design, tasks và delta spec.
2. Mỗi Scenario trong `spec.md` thành một test, viết trước khi cài đặt (đỏ).
3. Viết mã ít nhất để test qua (xanh), rồi dọn mã khi test vẫn xanh.

```powershell
npm install -g @fission-ai/openspec@latest
openspec config set telemetry.enabled false
openspec list
openspec validate --all --strict
```
