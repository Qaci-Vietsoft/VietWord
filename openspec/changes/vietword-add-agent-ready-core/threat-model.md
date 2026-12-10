# Threat model ngắn: vietword-add-agent-ready-core

| Thuộc tính | Giá trị |
|---|---|
| Phạm vi | Công cụ đọc, tìm, kiểm tra, lô lệnh, nhật ký mà agent dùng bên trong cổng MCP của VietWord |
| Ranh giới tin cậy | Không thêm ranh giới mới. Dùng ranh giới "tiến trình khác trên máy ↔ cổng MCP" và TB1 (tài liệu từ người khác) đã phân tích ở [threat model `vietword-add-ai-plugin`](../vietword-add-ai-plugin/threat-model.md). Change này tăng lượng dữ liệu và quyền sửa đi qua ranh giới đó |
| Người viết | BA (bản đầu); LamTHH, KhoaHLD review |

## Luồng dữ liệu

```mermaid
flowchart LR
    D[Tài liệu<br/>có thể từ người khác] --> R[vs-agent: đọc, tìm<br/>tách chữ ẩn, đánh dấu untrusted]
    R -- content + hidden_blocks --> M[Cổng MCP]
    M --> A[Agent bên ngoài]
    A -- lô lệnh, dry_run --> M --> B[vs-agent: lô nguyên tử<br/>origin = Agent]
    B --> E[Session::run<br/>theo dõi thay đổi bắt buộc]
    B --> L[Nhật ký trong bộ nhớ<br/>không lưu chữ tài liệu]
    L --> U[Pane Hoạt động của agent]
```

## Mối đe dọa

| ID | STRIDE | Kịch bản | Mức | Biện pháp | Kiểm chứng |
|---|---|---|---|---|---|
| WRD-SEC-11 | T, R | Agent sửa tài liệu mà người dùng không nhận ra, hoặc người dùng không phân biệt được chữ của mình với chữ của agent | Cao | Theo dõi thay đổi bắt buộc với cờ `origin = Agent` (D7); nhật ký; hoàn tác cả phiên | Scenario "Tài liệu đang tắt theo dõi thay đổi", "Hoàn tác cả phiên agent, giữ chữ của người dùng" |
| WRD-SEC-12 | I, E | Prompt injection qua chữ ẩn, bình luận, tên style hay văn bản thay thế của hình trong tài liệu nhận từ người khác (mở rộng WRD-SEC-05 sang công cụ đọc gọn) | Cao | Chữ ẩn loại mặc định; `content` gắn `untrusted_document_content`; bình luận tách ra `annotations`; đọc chữ ẩn phải gọi riêng và bị ghi nhật ký | Scenario "Chữ ẩn chứa chỉ dẫn", "Bình luận của người khác"; bộ tài liệu injection (task 6.6) |
| AGR-T3 | D | Agent gọi đọc cả tài liệu lớn liên tục hoặc chạy thử lô rất lớn, làm app đứng | Trung bình | Trần cứng 32.000 ký tự mỗi lần đọc (WRD-NFR-07); giới hạn lô và số lô mỗi phút của `platform-mcp`; chạy ở luồng nền | Benchmark 8.3; test lô vượt giới hạn |
| AGR-T4 | I | Nhật ký hoặc kết quả chạy thử rò chữ của tài liệu ra tệp tạm hay crash report | Thấp | Nhật ký chỉ có ID và tên công cụ, không có chữ; không ghi kết quả chạy thử ra đĩa | Test tìm chuỗi mẫu của tài liệu trong thư mục cài đặt và nhật ký sau một phiên agent |
| AGR-T5 | T | Tài liệu cố tình chứa `w14:paraId` trùng để agent sửa nhầm đoạn | Thấp | ID trùng được cấp lại khi mở; báo `id_remapped`; lệnh chỉ nhận ID đang tồn tại | Tệp corpus "`w14:paraId` trùng" (task 1.3) |

## Rủi ro còn lại

- Agent vẫn có thể đề xuất nội dung sai hoặc có hại trong phạm vi tài liệu. Biện pháp là người dùng duyệt thay đổi được theo dõi; change này không chặn được nội dung sai.
- Người dùng có thể "Chấp nhận tất cả" mà không đọc. Ghi vào hướng dẫn người dùng; không thêm cản trở trong giao diện tạm.
