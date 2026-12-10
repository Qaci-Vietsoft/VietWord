## REMOVED Requirements

### Requirement: Theo dõi thay đổi (WRD-F6.1)
**Reason**: Chuyển sang capability mới `vietword-collaboration`, vì sau các change đang mở, spec `vietword` sẽ vượt 40 requirement (quy tắc tách capability trong `01-quy-trinh/02-huong-dan-openspec.md` §4).
**Migration**: Requirement được thêm lại nguyên tên trong `vietword-collaboration`, giữ mọi scenario cũ và bổ sung scenario mới. Liên kết trong PRD và technical-design trỏ sang `openspec/specs/vietword-collaboration/spec.md`.

### Requirement: Bình luận và trả lời (WRD-F6.2)
**Reason**: Chuyển sang capability mới `vietword-collaboration` (cùng lý do với WRD-F6.1).
**Migration**: Requirement được thêm lại nguyên tên trong `vietword-collaboration`, giữ mọi scenario cũ và bổ sung scenario khứ hồi với Microsoft Word.

### Requirement: Lưu đám mây và chia sẻ link (WRD-F11.1, WRD-F11.2)
**Reason**: Chuyển sang capability mới `vietword-collaboration` (cùng lý do với WRD-F6.1); đồng thời bỏ scenario mở link trên bản web vì bản web đã dời sang GA theo ADR-0011.
**Migration**: Requirement được thêm lại nguyên tên trong `vietword-collaboration`. Scenario "Bạn cùng nhóm mở link trên trình duyệt" được thay bằng hai scenario: mở link khi đã cài VietWord, và bản xem trước chỉ đọc khi chưa cài.
