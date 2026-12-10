# Kịch bản trình bày spec OpenSpec với mentor

> Thời lượng: khoảng 12 phút nói + 5–10 phút hỏi đáp.
> Chuẩn bị trước: mở sẵn VS Code ở thư mục `VietSoft-BA`, một terminal PowerShell, và các tệp ghi ở cột "Mở trên màn hình".
> Chữ thường là lời nói. Dòng bắt đầu bằng **[Màn hình]** là việc thao tác.

---

## 0. Mở đầu (30 giây)

Em xin trình bày phần spec cho bộ VietSoft. Hôm trước mình đã có bảng tính năng theo format QACI: 218 dòng cho 8 app và phần nền tảng chung. Hôm nay em chuyển bảng đó thành spec theo chuẩn OpenSpec, để QA có tiêu chí nghiệm thu, còn dev và AI agent có căn cứ để triển khai.

Em đi qua 6 phần: cách tổ chức, đã làm được gì, một ví dụ cụ thể, hai change nền tảng, những chỗ cần anh/chị quyết, và bước tiếp theo.

---

## 1. Từ bảng tính năng đến spec (1 phút)

**[Màn hình]** Mở `03-ung-dung/02-tinh-nang-format-qaci.xlsx`.

Bảng QACI trả lời câu hỏi "làm gì". Nhưng một dòng như "Định dạng có điều kiện" chưa đủ để QA kiểm tra: làm tới đâu là xong, trường hợp lỗi thì sao, chữ tiếng Việt thì sao.

Spec trả lời câu hỏi "làm đúng nghĩa là thế nào". Mỗi tính năng thành một requirement viết bằng SHALL, kèm ít nhất hai scenario dạng GIVEN, WHEN, THEN: một trường hợp chạy đúng, một trường hợp lỗi hoặc biên.

---

## 2. OpenSpec tổ chức thế nào (1 phút 30)

**[Màn hình]** Mở cây thư mục `openspec/`.

Có hai thư mục chính:

- `specs/` là hành vi đã chốt của từng app. Hiện có 11 spec, 113 requirement.
- `changes/` là các thay đổi đang đề xuất. Mỗi change là một thư mục gồm 4 tệp:
  - `proposal.md`: vì sao làm, làm gì, persona, rủi ro, cái gì ngoài phạm vi.
  - `specs/`: phần requirement thêm hoặc sửa.
  - `design.md`: quyết định kỹ thuật, license, ngưỡng hiệu năng trên máy chuẩn i5, 8 GB.
  - `tasks.md`: danh sách việc, mỗi việc dưới 1 ngày công.

**[Màn hình]** Mở `changes/vietcell-add-core-features/` và lướt qua 4 tệp.

Khi một change được duyệt và làm xong thì "archive": phần requirement của change được gộp vào `specs/`. Spec luôn là nguồn sự thật duy nhất.

---

## 3. Đã làm được gì (1 phút 30)

**[Màn hình]** Mở `openspec/README.md`, cuộn tới mục "Change sinh từ bảng tính năng QACI".

Em tạo 10 change mới:

- 7 change cho 7 app: Cell, Slide, PDF, Browser, Mail, Calendar, Notion.
- 1 change bổ sung cho VietWord, phủ nốt 14 dòng mà 5 change VietWord trước chưa có.
- 2 change nền tảng: một cho desktop và chia sẻ, một cho AI và cổng MCP.

Tổng cộng 141 requirement, 309 scenario. Nếu archive hết thì spec đi từ 113 lên 282 requirement.

Phạm vi: em chỉ đưa vào các dòng MVP và Beta. Dòng GA và "Không làm" ghi rõ ở mục "Ngoài phạm vi" của từng proposal, để sau này thành change riêng.

**[Màn hình]** Chạy lệnh kiểm tra trong terminal:

```powershell
openspec validate --all --strict
```

Kết quả 26 trên 26 mục đạt. Em cũng đã chạy thử archive toàn bộ trên một bản sao, các spec sau khi gộp đều đạt.

> Nếu máy chưa cài OpenSpec: chạy `npm install -g @fission-ai/openspec@latest` trước, hoặc chụp sẵn ảnh kết quả để chiếu.

---

## 4. Một ví dụ cụ thể (2 phút)

**[Màn hình]** Mở `changes/vietcell-add-core-features/specs/vietcell/spec.md`, tìm "Làm sạch dữ liệu".

Em lấy một ví dụ cho thấy vì sao cần spec. Dòng trong bảng chỉ ghi "Xóa trùng lặp". Trong spec em viết thêm một scenario: cùng một tên "Lê Văn Hùng", một bản gõ trên Windows, một bản dán từ máy Mac. Nhìn giống hệt nhau nhưng mã Unicode khác nhau (NFC và NFD). Excel coi đó là hai tên khác nhau. Spec bắt VietCell phải coi là một.

Đây là kiểu lỗi chỉ người Việt gặp, nên em rải các scenario như vậy ở mọi chỗ chữ tiếng Việt đi qua: sắp xếp theo thứ tự ă, â, đ; tìm không dấu; tách họ tên kiểu "Tôn Nữ"; ngày dd/mm/yyyy; tiêu đề thư có dấu gửi sang Outlook.

Ngoài ra, requirement nào lưu tệp đều có scenario "lưu xong mở lại bằng Word, Excel hoặc PowerPoint vẫn đúng", vì sinh viên nộp bài cho giảng viên dùng Office.

**[Màn hình, nếu còn thời gian]** Mở `changes/vietslide-add-core-features/specs/vietslide/spec.md`, mục "Chèn slide từ tệp khác".

Một điểm nữa: khi chưa có máy chủ thì nhóm sinh viên làm chung bằng cách mỗi người làm một tệp rồi gộp lại. Nên "Chèn slide từ tệp khác" em để ở MVP, coi nó là cách cộng tác tạm thời.

---

## 5. Hai change nền tảng (2 phút)

### 5.1. Desktop và chia sẻ

**[Màn hình]** Mở `changes/platform-add-desktop-distribution-sharing/proposal.md`.

Theo hướng mới là làm desktop cho Windows và macOS trước, phát qua Store của viện. Change này quy định:

- Bộ cài phải ký mã, bản macOS phải notarize và chạy cả chip Apple lẫn Intel. Gói cập nhật phải kiểm chữ ký.
- App soạn thảo dùng được khi không đăng nhập và không có mạng.
- Chia sẻ chia thành 4 bậc: gửi tệp, gửi tệp kèm bình luận, lưu vào thư mục OneDrive hoặc Drive, rồi link VietSoft. Bậc nào chưa có thì nút Chia sẻ ghi rõ lý do thay vì ẩn đi.
- Link VietSoft mở thẳng app qua `vietsoft://`. Máy chưa cài thì thấy trang xem trước kèm nút tải từ Store.

Ý chính: desktop vẫn làm được kiểu chia sẻ như Google Docs, nhưng bậc cuối cần máy chủ, nên em để từ Beta.

### 5.2. AI và cổng MCP

**[Màn hình]** Mở `changes/platform-update-ai-byok-mcp/proposal.md`.

Spec cũ bắt mọi lời gọi AI đi qua AI Gateway của mình. Theo ADR-0012, em sửa lại:

- AI tắt mặc định. Người dùng tự đưa khóa API, dùng mô hình chạy trên máy như Ollama, hoặc dùng Gateway nếu trường có.
- Không làm nút "Đăng nhập bằng Claude", vì chính sách của Anthropic không cho app bên thứ ba dùng gói Claude Free/Pro/Max của người dùng.
- Che CCCD, số điện thoại, email ngay trên máy trước khi gửi ra ngoài. Trường tắt được AI trong kỳ thi.
- Một cổng MCP tên "VietSoft" cho cả 8 app, để Claude Desktop hay Cursor điều khiển được app. Thay đổi của agent hiện dạng đề xuất, hoàn tác được. Gửi thư, chia sẻ, ký số thì người dùng phải tự bấm xác nhận trong app.

Change này phải archive trước change AI của VietWord, vì change kia dựa vào nó.

---

## 6. Những chỗ cần anh/chị quyết (1 phút 30)

**[Màn hình]** Quay lại `openspec/README.md`, mục "Việc cần làm trước Cổng 1".

Có 4 việc em không tự quyết được:

1. **Engine VietBrowser.** ADR chọn fork Chromium, sheet của PIC ghi WebView2 + Tauri. WebView2 chỉ có trên Windows, sang macOS sẽ là WebKit, tức hai nền tảng chạy hai engine khác nhau. Em viết requirement không gắn engine, và trong design có bảng so sánh hai phương án theo từng requirement. Em nghiêng về giữ Chromium.
2. **Công nghệ VietNotion.** ADR chọn egui + Loro, PIC chọn React + PostgreSQL + Yjs. Cũng có bảng so sánh trong design. Phần này em chưa đề xuất bên nào.
3. **Số liệu.** Các ngưỡng như 1 triệu hàng cuộn mượt, giữ 30 bản lịch sử, đồng bộ trong 5 phút đều đánh dấu "cần chốt ở Cổng 1".
4. **Mã tính năng mới.** Khoảng 30 mã chưa có trong PRD, ví dụ CEL-F1.5 cho bảo vệ trang tính. PIC cần thêm vào PRD.

---

## 7. Hạn chế và bước tiếp theo (30 giây)

Em nói trước hai hạn chế:

- `tasks.md` của 10 change mới là bản nháp. Em sinh tự động từ danh sách scenario rồi thêm các task cài đặt. Chưa ai ước lượng công, nên PIC cần chia lại.
- Spec mô tả hành vi mục tiêu, chưa phải hành vi đang chạy.

Bước tiếp theo: gửi từng change cho PIC review phần design và tasks, chốt 4 điểm ở trên, rồi đưa qua Cổng 1.

Em xin hết, mời anh/chị góp ý.

---

## Hỏi đáp dự kiến

**Hỏi: Sao không viết spec cho cả dòng GA?**
Đáp: GA còn xa, yêu cầu có thể đổi. Viết bây giờ dễ phải viết lại. Em ghi chúng ở "Ngoài phạm vi" để không bị quên.

**Hỏi: 141 requirement có do AI viết không? Có tin được không?**
Đáp: Em dùng AI hỗ trợ soạn, sau đó tự đối chiếu từng requirement với PRD và cột Technical của bảng QACI. Công cụ OpenSpec kiểm tra định dạng. Còn độ đúng kỹ thuật thì cần PIC review design, đó là bước tiếp theo.

**Hỏi: Scenario dùng để làm gì?**
Đáp: Mỗi scenario là một test case. QA chạy để nghiệm thu, dev viết test tự động theo nó. AI agent cũng đọc scenario để biết làm đến đâu là đủ.

**Hỏi: Tại sao chọn OpenSpec mà không viết user story?**
Đáp: Đã ghi ở ADR-0010. Tóm lại: spec nằm trong repo cùng mã, có công cụ kiểm tra, có cơ chế change và archive nên biết spec thay đổi lúc nào, vì sao. AI agent đọc được trực tiếp.

**Hỏi: Desktop thì làm cộng tác thời gian thực kiểu Google Docs được không?**
Đáp: Được, nhưng cần máy chủ. 6 trên 8 app ra MVP được không cần máy chủ (gửi tệp, bình luận trong tệp, gộp slide). VietNotion cần máy chủ ngay từ MVP. Chi tiết ở `02-nen-tang-chung/04-desktop-first-va-chia-se.md`.

**Hỏi: Người dùng không có khóa API thì có dùng AI được không?**
Đáp: Được, nếu cài Ollama hoặc LM Studio để chạy mô hình miễn phí trên máy. Không có thì các tính năng AI bị ẩn, mọi chức năng khác vẫn chạy bình thường.

**Hỏi: Store của viện có hỗ trợ macOS và tự cập nhật không?**
Đáp: Em chưa có câu trả lời, đang ghi là câu hỏi DQ1 và DQ3. Nếu Store không hỗ trợ tự cập nhật thì app tự cập nhật bằng gói có chữ ký. Spec đã tính cả hai trường hợp.

**Hỏi: Bao lâu thì làm xong ngần này?**
Đáp: Em chưa ước lượng được vì tasks chưa qua PIC. Sau khi PIC review em sẽ tổng hợp lại theo đợt MVP, Beta.
