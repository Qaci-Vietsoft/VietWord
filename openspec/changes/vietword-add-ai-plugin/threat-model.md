# Threat model ngắn: vietword-add-ai-plugin

| Thuộc tính | Giá trị |
|---|---|
| Phạm vi | Bảng trợ lý AI của VietWord, gom ngữ cảnh gửi tới mô hình, cổng MCP, gói tác vụ mẫu |
| Ranh giới tin cậy | TB1 (tài liệu do người khác tạo được đưa vào AI); TB3 (app ↔ mô hình AI: nhà cung cấp ngoài máy hoặc mô hình trên máy); ranh giới mới: tiến trình khác trên cùng máy ↔ cổng MCP ([VS-SEC-03](../../../docs/vietsoft/02-nen-tang-chung/03-threat-model-nen-tang.md)) |
| Người viết | BA (bản đầu); LamTHH, KhoaHLD review |

## Luồng dữ liệu

```mermaid
flowchart LR
    D[Tài liệu<br/>có thể từ người khác] -- TB1 --> G[Gom ngữ cảnh<br/>đánh dấu chữ ẩn]
    G --> C[vs-ai-client<br/>đồng ý, PII Shield, chính sách]
    C -- TB3 --> P1[Nhà cung cấp ngoài máy<br/>khóa của người dùng]
    C --> P2[Mô hình trên máy<br/>Ollama, LM Studio]
    C --> E[Lớp lệnh VietWord<br/>track changes, hoàn tác, nhãn AI]
    A[Agent bên ngoài<br/>Claude Desktop, Cursor...] -- MCP: loopback + mã truy cập --> M[Cổng MCP] --> E
    M --> X{Lệnh nhạy cảm?}
    X -- có --> U[Hộp thoại xác nhận của VietWord]
    K[Gói tác vụ .zip] --> V[Kiểm tra: chỉ .toml và .md] --> C
```

## Mối đe dọa

| ID | STRIDE | Kịch bản | Mức | Biện pháp | Kiểm chứng |
|---|---|---|---|---|---|
| AIP-T1 | I, E | Prompt injection qua chữ ẩn, bình luận, thay đổi được theo dõi trong tài liệu nhận từ người khác, khiến AI viết sai hoặc agent làm việc ngoài ý muốn (PLT-SEC-07, WRD-SEC-05) | Cao | Nội dung tài liệu bọc là dữ liệu không tin cậy; chữ ẩn bị loại và cảnh báo; lệnh nhạy cảm chỉ được xác nhận trong giao diện VietWord, không xác nhận qua agent | Scenario "Chữ ẩn chứa chỉ dẫn", "Tài liệu chứa chỉ dẫn đòi chia sẻ"; bộ tài liệu injection trong CI (task 6.1) |
| AIP-T2 | S, E | Chương trình khác trên máy, hoặc trang web dùng DNS rebinding hay yêu cầu tới localhost, gọi cổng MCP để đọc hoặc sửa tài liệu | Cao | Cổng tắt mặc định; chỉ loopback; mã truy cập bắt buộc; từ chối yêu cầu có `Origin` của trình duyệt, kiểm tra `Host`; ưu tiên stdio; bảng agent đang kết nối | Scenario "Cổng tắt mặc định và chỉ nhận kết nối trên máy"; test từ trang web và từ máy khác trong LAN (task 6.2) |
| AIP-T3 | I | Khóa API bị lộ qua tệp cài đặt, nhật ký, crash report, hoặc bị dán vào tài liệu (AI-R2) | Trung bình | Khóa trong Windows Credential Manager hoặc macOS Keychain (AI-F02); không ghi khóa vào nhật ký; cảnh báo khi tài liệu sắp chia sẻ có chuỗi giống khóa API | Test tìm chuỗi khóa trong thư mục cài đặt và nhật ký sau khi nhập khóa (task 6.3) |
| AIP-T4 | I | Dữ liệu cá nhân trong tài liệu (danh sách lớp, CCCD, bảng điểm) gửi tới nhà cung cấp nước ngoài (PLT-SEC-08, PLT-LEG-05) | Cao | AI tắt mặc định; hỏi đồng ý lần đầu, nêu quốc gia xử lý; PII Shield lớp regex trên máy bật mặc định với nhà cung cấp ngoài máy; tổ chức giới hạn nhà cung cấp (AI-F12) | Scenario "Lần đầu gửi ra ngoài máy", "Che dữ liệu cá nhân trước khi gửi"; pháp chế trả lời AIP-Q2 |
| AIP-T5 | T | Kết quả AI chứa trường tải dữ liệu từ xa (`INCLUDEPICTURE`), siêu liên kết độc hoặc mã được chèn vào tài liệu (PLT-SEC-10) | Trung bình | Chèn qua lệnh có kiểu rõ ràng; lệnh của AI và agent không tạo được trường lấy dữ liệu từ xa; liên kết hiển thị địa chỉ thật | Test lệnh chèn trường từ agent bị từ chối (task 6.4) |
| AIP-T6 | T | Gói tác vụ chứa mã, tệp nhị phân, đường dẫn thoát thư mục (`..`), hoặc câu lệnh lừa (ví dụ yêu cầu AI chèn liên kết lừa đảo) | Trung bình | Chỉ nhận `.toml`, `.md`; ≤ 1 MB; kiểm tra đường dẫn trước khi giải nén; người dùng xem và sửa toàn bộ câu lệnh trước khi gửi; gói tổ chức có thể ký số | Scenario "Gói chứa mã"; test gói có `..` và đường dẫn tuyệt đối (task 5.3) |
| AIP-T7 | D | Agent chạy vòng lặp dài làm tốn tiền token của người dùng (AI-R5) | Trung bình | Trần chi phí theo ngày (AI-F04, nền tảng); giới hạn số lệnh mỗi lô và số lô mỗi phút của cổng MCP | Test giới hạn lô (task 4.6) |
| AIP-T8 | R | Không rõ đoạn nào do AI viết khi giảng viên kiểm tra liêm chính học thuật (AI-R4) | Thấp | Nhãn "do AI tạo" (PLT-LEG-20); tác giả thay đổi "AI (<tên mô hình>)"; nhật ký AI trên máy (AI-F13) | Scenario "Theo dõi thay đổi đang bật" |

## Kết luận

Ba mục mức Cao đều đã có biện pháp:

- **AIP-T1, AIP-T2:** kiểm chứng nằm trong `tasks.md`.
- **AIP-T4:** còn chờ pháp chế trả lời AIP-Q2. Cho tới khi có trả lời, bản pilot cho tổ chức chỉ bật mô hình trên máy theo mặc định (AI-F12).

Change đủ điều kiện qua Cổng 1 về mặt bảo mật khi AIP-Q3 có câu trả lời, hoặc khi các biện pháp của AIP-T2 được đưa vào task.
