# openspec/ của VietWord

Theo [ADR-0010](../docs/vietsoft/02-nen-tang-chung/adr/ADR-0010-spec-driven-openspec-store.md), mỗi repo app giữ `openspec/` cho change của app. Khi Spec Store `vietsoft-specs` chưa có repo riêng, các spec nền tảng mà VietWord phụ thuộc (`platform-*`) được chép vào đây. Nguồn gốc là bộ tài liệu BA; khi sửa spec nền tảng, sửa ở bộ BA trước rồi chép lại.

## Spec hiện hành

| Capability | Nội dung |
|---|---|
| [vietword](specs/vietword/spec.md) | Hành vi mục tiêu MVP/Beta của VietWord |
| [platform-vietnamese-text](specs/platform-vietnamese-text/spec.md) | Xử lý chữ tiếng Việt dùng chung (`vs-text-vi`) |
| [platform-identity](specs/platform-identity/spec.md) | Đăng nhập, liên kết tài khoản |
| [platform-ai-gateway](specs/platform-ai-gateway/spec.md) | AI Gateway, PII Shield, gắn nhãn AI |

## Change đang đề xuất

| Change | Nội dung | Thứ tự archive |
|---|---|---|
| [vietword-add-core-authoring](changes/vietword-add-core-authoring/proposal.md) | Soạn thảo, kiểu, mục lục, bảng, hình, bố cục trang | |
| [vietword-add-vietnamese-spellcheck](changes/vietword-add-vietnamese-spellcheck/proposal.md) | Chính tả tiếng Việt (change mẫu) | |
| [vietword-add-collab-versioning](changes/vietword-add-collab-versioning/proposal.md) | Theo dõi thay đổi, bình luận, so sánh phiên bản, chia sẻ | |
| [vietword-add-files-templates-mailmerge](changes/vietword-add-files-templates-mailmerge/proposal.md) | Tệp, mẫu, trộn thư | |
| [vietword-add-page-design-fields](changes/vietword-add-page-design-fields/proposal.md) | Công thức, watermark, cột, trường ngày | |
| [platform-update-ai-byok-mcp](changes/platform-update-ai-byok-mcp/proposal.md) | AI BYOK, cổng MCP chung | 1 |
| [vietword-add-ai-plugin](changes/vietword-add-ai-plugin/proposal.md) | Trợ lý AI, cổng MCP của VietWord | 2 |
| [vietword-add-menu-gaps](changes/vietword-add-menu-gaps/proposal.md) | Phần còn thiếu so với menu Word/Docs | 3 |
| [vietword-add-agent-ready-core](changes/vietword-add-agent-ready-core/proposal.md) | **Agent-ready**: ID ổn định, đọc gọn, tìm, kiểm tra dạng dữ liệu, lô nguyên tử, nội dung không tin cậy | 3 |
| [vietword-fix-tester-files](changes/vietword-fix-tester-files/proposal.md) | Sửa lỗi Tester báo ở thẻ Tệp: mở .doc và PDF, xuất PDF, in, tệp gần đây | |
| [platform-add-desktop-distribution-sharing](changes/platform-add-desktop-distribution-sharing/proposal.md) | Cài qua Store, cập nhật, chia sẻ S0–S3 | |

Một vài link trong change nền tảng và trong `docs/vietsoft/04-ke-hoach/` trỏ tới tài liệu của 7 app khác. Các tài liệu đó nằm ở bộ BA đầy đủ, không chép vào repo này.
