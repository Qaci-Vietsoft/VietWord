# Giao diện cổng AI của tổ chức cho ứng dụng VietSoft

Dành cho đội làm cổng AI (ADR-0005). Ứng dụng VietSoft trên máy (VietWord trước tiên) đã có sẵn phía client: thẻ "Tài khoản tổ chức", đăng nhập qua trình duyệt, tự chọn mô hình mặc định. Cổng chỉ cần làm đúng ba việc dưới đây là người dùng "đăng nhập là dùng Claude, OpenAI", giống phương án A của QACI Duo: khóa nằm trên server, máy chỉ giữ phiên.

Người quản lý máy trỏ ứng dụng tới cổng bằng chính sách: `GatewayName`, `GatewayUrl`, `GatewayLoginPage`, `GatewayModel` (xem [hướng dẫn dùng AI, mục 7](../03-ung-dung/vietword/huong-dan-ai.md)).

## 1. Trang đăng nhập

```
GET <GatewayLoginPage>?callback_url=http%3A%2F%2Flocalhost%3A<cổng>%2Fcallback
    &code_challenge=<base64url(sha256(verifier))>&code_challenge_method=S256
    &state=<chuỗi ngẫu nhiên>&key_label=VietWord
```

- Cho người dùng đăng nhập như bản web (ví dụ Microsoft Entra ID của tổ chức).
- Tạo mã dùng một lần, hết hạn sau 60 giây, gắn với người dùng và `code_challenge`.
- Chuyển hướng về `callback_url` kèm `code` và `state` nguyên vẹn: `http://localhost:<cổng>/callback?code=…&state=…`.
- Chỉ nhận `callback_url` dạng `http://localhost:<cổng bất kỳ>/callback` (RFC 8252, mục 7.3). Ứng dụng không dùng deep link.
- Người dùng từ chối thì chuyển về `callback_url` không có `code`.

## 2. Đổi mã lấy phiên

```
POST <GatewayUrl>/auth/keys
Content-Type: application/json

{"code": "…", "code_verifier": "…", "code_challenge_method": "S256"}
```

- Kiểm tra mã chưa dùng, chưa hết hạn, và `base64url(sha256(code_verifier))` khớp `code_challenge` (so sánh thời gian hằng).
- Trả `200 {"key": "<mã phiên>"}`. Mã phiên là bearer token của người dùng tại cổng, không phải khóa của Anthropic hay OpenAI.
- Sai thì trả `403`.

Ứng dụng cất mã phiên trong kho khóa của hệ điều hành (Credential Manager, Keychain).

## 3. Gọi mô hình, tương thích OpenAI

Mọi lời gọi có `Authorization: Bearer <mã phiên>`.

- `GET <GatewayUrl>/models`: `{"data": [{"id": "…", "context_length": 200000}]}`. Chỉ liệt kê mô hình người dùng này được dùng.
- `POST <GatewayUrl>/chat/completions`: như OpenAI Chat Completions, có `stream: true` (SSE, kết thúc bằng `data: [DONE]`).
- Phiên hết hạn hoặc bị thu hồi thì trả `401`; ứng dụng báo người dùng đăng nhập lại.
- Hết hạn mức thì trả `402` hoặc `429` kèm `{"error": {"message": "…tiếng Việt…"}}`; ứng dụng hiện nguyên thông điệp.

Phía sau cổng, gọi Claude bằng khóa API, Amazon Bedrock, Google Vertex AI hoặc Microsoft Foundry của tổ chức; gọi OpenAI bằng khóa hoặc Azure OpenAI. Không chuyển yêu cầu qua gói Claude Pro, Max hay ChatGPT của cá nhân (điều khoản của Anthropic và OpenAI).

## Thử nhanh

Ứng dụng đã có test đi trọn luồng với một cổng giả (`crates/vw-app/tests/it/window.rs`, test `signing_in_with_the_organizations_account_is_all_it_takes`). Cổng thật đạt khi: đặt bốn giá trị chính sách, mở VietWord, bấm "Tài khoản tổ chức", đăng nhập, và Trợ lý AI viết lại được một đoạn mà người dùng không bấm thêm gì.
