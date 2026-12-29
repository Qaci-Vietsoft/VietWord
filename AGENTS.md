# Luật cho người và AI coding agent làm việc trong repo VietWord

Bối cảnh sản phẩm và luật viết spec: [openspec/config.yaml](openspec/config.yaml). Quyết định nền tảng: [ADR-0013](docs/vietsoft/02-nen-tang-chung/adr/ADR-0013-vietword-tu-phat-trien-tham-khao-wordcraft.md).

## 1. Làm việc theo spec và test trước

1. Mỗi việc bắt đầu từ một task trong `openspec/changes/<change>/tasks.md`. Không làm tính năng không có trong spec; thiếu spec thì báo BA.
2. **Test-driven, theo thứ tự:**
   1. Viết test cho scenario (GIVEN/WHEN/THEN) của requirement. Tên test nói hành vi; comment trên test ghi mã requirement và tên scenario.
   2. Chạy test và thấy nó **đỏ** vì đúng lý do (chưa có hành vi), không phải vì lỗi biên dịch ở chỗ khác.
   3. Viết mã ít nhất để test **xanh**.
   4. Dọn mã khi mọi test vẫn xanh.
3. Test kiểm tra hành vi, so sánh quan hệ ("không đổi", "nằm trong", "ít hơn") thay vì con số tự chọn. Dữ liệu tiếng Việt có dấu, và cả chữ tổ hợp (NFD), cho mọi tính năng chữ.
4. Không xóa, nới lỏng hay `#[ignore]` một test để cho qua.
5. Test tích hợp của mỗi crate nằm trong một binary: `tests/it/main.rs`.

## 2. Học từ dự án khác, không chép

6. Được đọc mã nguồn mở license MIT, Apache-2.0, BSD (ví dụ WordCraft) để học kiến trúc, thuật toán, cách kiểm thử. Đọc xong thì đóng lại và tự viết theo spec của VietWord.
7. Không chép mã, chú thích, tên định danh, tài sản (icon, font, ảnh) của dự án khác. Không đọc mã GPL, LGPL, AGPL.
8. Không dùng tên sản phẩm hay thương hiệu của bên khác (Craft, WordCraft, Microsoft Word, Copilot…) trong tên crate, lệnh, giao diện. Mô tả bằng lời của mình.
9. Phụ thuộc mới phải có license MIT, Apache-2.0, BSD, ISC, Zlib, Unicode-3.0 hoặc tương đương được Tech Lead duyệt; ghi vào mục license trong `design.md` của change.

## 3. Kiến trúc

10. Crate `vw-*` riêng của VietWord, `vs-*` dùng chung các app VietSoft. Tầng (dưới không phụ thuộc trên):

    | Tầng | Crate |
    |---|---|
    | L0 | `vs-text-vi` |
    | L1 | `vw-doc` |
    | L2 | `vw-docx`, `vw-import`, `vw-layout`, `vw-pdf`, `vw-mailmerge` |
    | L3 | `vw-engine` |
    | L4 | `vw-agent` |
    | L5 | `vw-mcp`, `vw-cli` |
    | L6 | `vw-app` (eframe/egui, theo design system VietSoft: màu, phông Be Vietnam Pro, icon nét) |

11. Mọi thay đổi tài liệu đi qua lệnh của `vw-engine` (`Session::run`, `Session::run_batch`). Giao diện, phím tắt, CLI, MCP gọi cùng lệnh đó; không panel nào sửa mô hình tài liệu trực tiếp. Agent làm được mọi việc người làm được (AR-01).
12. Mọi khối có ID ổn định (`vw-doc`). Không dùng chỉ số hay vị trí trên màn hình làm định danh lâu dài (AR-02).
13. Thay đổi do agent gửi luôn mang `Origin::Agent` và được ghi là thay đổi được theo dõi (AR-05).
14. Không `unsafe` (workspace cấm). Mã không phải test không được panic; trả `Result`.
15. Chuỗi hiển thị cho người dùng viết tiếng Việt; mã, tên định danh, comment kỹ thuật viết tiếng Anh.

## 4. Kiểm tra trước khi commit

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Ghi trong mô tả PR check nào đã chạy, check nào chưa; không báo đạt cho check không chạy.

## 5. Git

16. Nhánh `main` chỉ nhận qua pull request. Nhánh làm việc: `feat/…`, `fix/…`, `docs/…`.
17. Không commit tệp nháp, thư mục `target/`, `.claude/`, khóa API hay dữ liệu thật của sinh viên.
