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
cargo run --release -p vw-app
```

Trên Ubuntu cần thêm `sudo apt install build-essential pkg-config libssl-dev`.

Lần đầu biên dịch mất vài phút. Mở sẵn một tệp: `cargo run --release -p vw-app -- "D:\tai-lieu.docx"`. Tệp chạy được nằm ở `target\release\vietword.exe`.

Các thẻ của bản hiện tại:

| Thẻ | Làm được |
|---|---|
| Tệp | Mới, mở .docx, .doc (1997 đến 2003) và PDF có chữ, tệp gần đây, lưu, lưu thành .docx hoặc .pdf, xuất PDF, in có xem trước (Ctrl+P), thoát có hỏi lưu |
| Trang chủ | Hoàn tác, bộ nhớ tạm, sao định dạng, phông, cỡ, đậm, nghiêng, gạch chân, gạch ngang, chỉ số trên/dưới, màu chữ, tô sáng, xóa định dạng, danh sách, thụt lề, căn lề, giãn dòng, kiểu đoạn, tìm, thay thế, chọn tất cả |
| Chèn | Ngắt trang (Ctrl+Enter), bảng (lưới chọn hoặc hộp thoại; Tab sang ô sau), ảnh PNG/JPEG và đổi bề rộng, liên kết (Ctrl+K, Ctrl+bấm để mở), ký hiệu, ngày giờ, đầu trang, chân trang, số trang |
| Bố cục | Lề (mẫu NĐ 30, Thường, Hẹp, Rộng, tùy chỉnh), hướng dọc/ngang, khổ giấy A3/A4/A5/Letter/Legal, giãn đoạn trước/sau, thụt lề; khi con trỏ trong bảng: chèn, xóa hàng và cột, xóa bảng |
| Tham chiếu | Mục lục từ Đề mục 1–3 có số trang và cập nhật, chú thích cuối trang (Ctrl+Alt+F), chú thích hình và bảng tự đánh số |
| Xem lại | Đếm từ, bình luận (Ctrl+Alt+M) và ngăn bình luận, theo dõi thay đổi (Ctrl+Shift+E) với tên tác giả, chấp nhận hoặc từ chối ở đoạn hay cả tài liệu |
| Xem | Ngăn điều hướng theo đề mục, ký tự ẩn, ngăn bình luận, thu phóng, vừa một trang, vừa bề rộng |
| AI | Viết lại theo 4 giọng văn, tóm tắt, lập dàn ý, hỏi trợ lý, tác vụ mẫu; kết nối mô hình trên máy (Ollama, LM Studio) hoặc khóa API của mình; cho ứng dụng AI bên ngoài làm việc qua MCP, có duyệt và hoàn tác |

Mọi thứ trong tài liệu được lưu vào .docx và đọc lại được. Chưa có: ô gộp, bảng lồng, chữ bao quanh ảnh, kéo để đổi cỡ ảnh, hướng trang và đầu trang riêng cho từng phần, tham chiếu chéo, kiểm tra chính tả, mật khẩu cho tệp.

### AI và agent

AI tắt sẵn. Cách kết nối, dữ liệu nào được gửi đi và cách duyệt thay đổi của agent: [huong-dan-ai.md](docs/vietsoft/03-ung-dung/vietword/huong-dan-ai.md).

Ứng dụng AI bên ngoài nối tới VietWord qua tệp chạy `vietsoft-mcp`, phải nằm cùng thư mục với `vietword.exe`:

```powershell
cargo build --release --workspace
```

Không cần cửa sổ: `vietsoft-mcp --root "D:\bao-cao"` cho agent làm việc trên các tệp .docx trong một thư mục.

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
