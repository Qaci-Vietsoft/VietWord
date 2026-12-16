# Design: platform-update-ai-byok-mcp

## Context

ADR-0005 dựng mọi AI quanh một AI Gateway của VietSoft. ADR-0012 đổi sang plug-in: người dùng tự mang mô hình. Upstream WordCraft và GridCraft đã có máy chủ MCP và lớp lệnh có ID ([VS-DIR-05 §4](../../../docs/vietsoft/00-dinh-huong/05-ai-native-va-agent-ready.md#4-tin-tốt-upstream-đã-agent-ready)). Kiến trúc chi tiết ở [VS-AI-05](../../../docs/vietsoft/02-nen-tang-chung/05-ai-ket-noi-mo-hinh.md).

## Goals / Non-Goals

**Goals:** một thư viện AI cho 8 app; một cổng MCP cho 8 app; tổ chức tắt được AI; không có dữ liệu nào rời máy khi người dùng chưa đồng ý.

**Non-Goals:** vận hành Gateway; plug-in chạy mã.

## Decisions

### D1. Hai bộ chuyển đổi là đủ
Anthropic Messages API và OpenAI-compatible Chat Completions phủ Claude, OpenAI, Gemini (qua lớp tương thích), OpenRouter, Ollama, LM Studio, vLLM. Không viết bộ chuyển đổi riêng cho từng hãng.

### D2. Thứ tự áp dụng chính sách
Chính sách tổ chức (registry/GPO, configuration profile, hoặc Gateway) → lựa chọn của người dùng → năng lực tác vụ. Chính sách tổ chức luôn thắng.

### D3. PII trên máy
Lớp regex Rust trong `vs-ai-client` (CCCD 12 số, SĐT di động Việt Nam 10 số và dạng +84, email, MST 10/13 số, số tài khoản 8–19 số có ngữ cảnh). Placeholder có mã ngẫu nhiên theo phiên, giống quy tắc PLT-SEC-08. Lớp nhận diện họ tên vẫn ở Gateway khi có.

### D4. Ước tính token
Dùng bộ đếm token gần đúng theo từng họ mô hình; sai số chấp nhận ±15%. Bảng giá nhập tay trong tệp cấu hình có ngày cập nhật.

### D5. Cổng MCP
- `vs-mcp` là một tiến trình nhỏ, nói stdio với agent, nói với từng app qua kênh loopback có mã truy cập mà upstream đã có.
- Tên công cụ đổi về `<app>.<đối tượng>.<hành động>` bằng bảng ánh xạ, không sửa tên lệnh trong upstream.
- Mã lỗi chung: `app_not_running`, `outside_agent_folder`, `needs_user_confirmation`, `rate_limited`, `invalid_id`.
- Lệnh nhạy cảm gắn cờ trong bảng ánh xạ; cổng trả `needs_user_confirmation` và app tự hiện hộp thoại.

### D6. Vị trí mã

| Thành phần | Nơi |
|---|---|
| `vs-ai-client` | crate mới, repo nền tảng |
| `vs-mcp` | crate và tệp chạy mới, repo nền tảng |
| Bảng trợ lý AI | `vs-ui` |
| Tài liệu cho agent | `docs/agent/<app>.vi.md`, `.en.md` trong từng repo app |

### D7. Ollama dùng giao thức riêng

D1 tính phủ Ollama bằng OpenAI-compatible. Địa chỉ đó cắt bớt văn bản dài mà không báo, vì không nhận độ dài ngữ cảnh theo từng yêu cầu. `vs-ai-client` vì vậy có thêm bộ chuyển đổi thứ ba cho `/api/chat` của Ollama.

## License của phụ thuộc mới

| Phụ thuộc | License | Ghi chú |
|---|---|---|
| `ureq` 3.6, dùng `native-tls` | MIT OR Apache-2.0 | HTTP tới nhà cung cấp, chứng chỉ của hệ điều hành. Thay `reqwest` vì không cần async. Trên Linux kéo theo `openssl` (Apache-2.0) |
| `keyring` 4.2 | MIT OR Apache-2.0 | Windows Credential Manager, macOS Keychain, Secret Service |
| `sha2` 0.11 | MIT OR Apache-2.0 | Mã PKCE (SHA-256) cho kết nối một chạm; đã có sẵn trong cây phụ thuộc |
| `getrandom` 0.4 | MIT OR Apache-2.0 | Mã ngẫu nhiên cho PKCE và `state`; workspace đã dùng ở `vw-mcp` |
| `windows-registry` 0.101 | MIT OR Apache-2.0 | Đọc chính sách tổ chức trên Windows |
| `proptest` (chỉ để test) | MIT OR Apache-2.0 | Test che dữ liệu cá nhân |

Không dùng `regex` (che PII bằng mã tự viết, xét theo chữ số chứ không theo cách viết) và `rmcp` (cổng MCP cần ít phương thức, tự viết trong `vw-mcp`).

## Hiệu năng trên máy chuẩn (i5 thế hệ 10, 8 GB RAM)

| Chỉ số | Ngưỡng |
|---|---|
| Che PII trên máy với 10.000 ký tự | ≤ 20 ms |
| Ước tính token cho 50.000 ký tự | ≤ 50 ms |
| Độ trễ cổng MCP thêm vào mỗi lệnh | ≤ 30 ms (p95) |
| RAM của `vs-mcp` khi chạy nền | ≤ 40 MB |

Đo ngày 14/12/2026 trên máy của dev (Core Ultra 7 155H), chưa phải máy chuẩn: che PII 10.000 ký tự p95 5,3–8,5 ms; ước tính token cho 50.000 ký tự p95 dưới 0,1 ms. Độ trễ cổng và RAM chưa đo.

## Risks / Trade-offs

- Chuẩn OpenAI-compatible mỗi nơi lệch một chút (tool call, stream). Chấp nhận, viết test cho Ollama, LM Studio, OpenRouter.
- Gom MCP thành một tiến trình thêm một điểm hỏng. Đổi lại agent chỉ cần một mục kết nối.

## Migration Plan

Change này archive trước `vietword-add-ai-plugin`. Các requirement Gateway cũ giữ nguyên, áp dụng khi tổ chức dùng Gateway.

## Open Questions

- AIP-Q2 (pháp chế): ai là bên chuyển dữ liệu khi người dùng dùng khóa của mình.
- Đổi tên `platform-ai-gateway` thành `platform-ai` khi archive?
