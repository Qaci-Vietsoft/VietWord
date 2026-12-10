# Kịch bản trình bày spec VietWord

> Thời lượng: khoảng 10 phút nói + 5 phút hỏi đáp.
> Chuẩn bị trước: mở sẵn VS Code ở thư mục `VietSoft-BA`, một terminal PowerShell, và các tệp ghi ở dòng **[Màn hình]**.
> Chữ thường là lời nói.

---

## 0. Mở đầu (30 giây)

Em xin trình bày phần spec của VietWord. Hiện spec VietWord có 16 requirement. Em đề xuất 7 change để phủ hết các dòng VietWord trong sheet phân công, bảng tính năng QACI và bảng đối chiếu menu Word, Google Docs. Nếu duyệt hết, VietWord sẽ có 71 requirement và 211 scenario, chia thành 3 phần: soạn thảo, cộng tác, AI.

Em đi qua 5 phần: VietWord xuất phát từ đâu, 7 change gồm những gì, ba ví dụ, những chỗ cần anh/chị chốt, và bước tiếp theo.

---

## 1. Xuất phát điểm (1 phút)

**[Màn hình]** Mở `00-dinh-huong/03-artcraft-va-chien-luoc-fork.md`, dòng VietWord trong bảng.

VietWord là bản fork của WordCraft. Theo số liệu WordCraft tự đo, nó đã có 512 trên 524 tính năng trong danh mục, tức 97,7%. Nhưng độ sâu tính năng chỉ khoảng 71%, và mức "dùng được cho công việc thật" khoảng 63%.

Nên rủi ro của VietWord không nằm ở chuyện thiếu nút. Nó nằm ở ba chỗ:

1. Chữ tiếng Việt: gõ, tìm, sắp xếp, đếm từ, chính tả.
2. Mở lại bằng Word có đúng không. Sinh viên nộp bài cho giảng viên, giảng viên kiểm tra số trang, mục lục, đánh số chương trên Word.
3. Các phần VietSoft làm thêm: cộng tác, AI.

Vì vậy, khi viết spec em đặt hai quy tắc:

- Tính năng nào ghi vào tệp thì có scenario "lưu xong mở bằng Word vẫn đúng".
- Tính năng nào động tới chữ thì có scenario dữ liệu tiếng Việt có dấu.

---

## 2. Bảy change VietWord (3 phút)

**[Màn hình]** Mở cây thư mục `openspec/changes/`, các thư mục bắt đầu bằng `vietword-`.

| Change | Nội dung chính | Số lượng |
|---|---|---|
| `vietword-add-core-authoring` | Định dạng chữ và đoạn, danh sách, tìm thay thế, kiểu, mục lục, bảng, hình, bố cục trang, đầu chân trang, tham chiếu chéo | 16 thêm, 1 sửa |
| `vietword-add-vietnamese-spellcheck` | Chính tả tiếng Việt chạy trên máy, nhận diện ngôn ngữ theo đoạn, từ điển cá nhân | 2 thêm, 1 sửa |
| `vietword-add-files-templates-mailmerge` | Trộn thư, mở lưu .doc .odt .rtf .md, PDF/A, thư viện mẫu | 4 thêm, 1 sửa |
| `vietword-add-collab-versioning` | Theo dõi thay đổi, bình luận, so sánh và gộp, lịch sử phiên bản, chia sẻ link, khóa theo đoạn | 3 thêm, 3 chuyển sang capability mới |
| `vietword-add-ai-plugin` | Trợ lý AI dùng mô hình người dùng chọn, tóm tắt, dàn ý, cổng MCP, gói tác vụ mẫu | 4 thêm, 1 chuyển sang capability mới. Có threat model |
| `vietword-add-page-design-fields` | Phủ nốt bảng QACI: công thức toán, watermark, cột, trường ngày kiểu Việt, chỉ mục, in, bảo vệ tài liệu | 13 thêm |
| `vietword-add-menu-gaps` | Phủ nốt bảng đối chiếu menu Word, Google Docs: đổi hoa thường có dấu, ký hiệu, chuyển chữ ↔ bảng, đánh số dòng, kiểu trích dẫn Việt Nam, trộn thư có lời chào, phong bì, nhãn, dịch và tra cứu bằng AI | 13 thêm |

Có hai điểm về cách tổ chức:

- **Tách capability.** Nếu để chung một chỗ, `vietword` sẽ vượt 40 requirement, khó đọc. Nên em tách phần cộng tác sang `vietword-collaboration` và phần AI sang `vietword-ai`. Sau khi archive: `vietword` 58 requirement, `vietword-collaboration` 6, `vietword-ai` 7. `vietword` vẫn vượt ngưỡng 40, em đề xuất sau Cổng 1 tách tiếp phần trộn thư và mẫu thành capability riêng.
- **Phạm vi.** Em chỉ đưa vào dòng MVP và Beta. Dòng GA (nhúng bảng VietCell có liên kết, cùng sửa thời gian thực L3) và dòng "Không làm" (macro VBA) ghi ở mục "Ngoài phạm vi" của proposal.

**[Màn hình]** Chạy kiểm tra:

```powershell
openspec validate --all --strict
```

Cả 7 change đều đạt. Em cũng đã chạy thử archive cả 7 trên một bản sao, spec sau khi gộp vẫn đạt.

---

## 3. Ba ví dụ (3 phút)

### 3.1. Tìm không dấu và chữ "giống mà khác"

**[Màn hình]** Mở `changes/vietword-add-core-authoring/specs/vietword/spec.md`, mục "Tìm và thay thế không phân biệt dấu (WRD-F1.4)".

Sinh viên hay gõ "nghien cuu" để tìm "nghiên cứu". Spec bắt VietWord tìm không dấu theo mặc định.

Còn một trường hợp khó thấy hơn: chữ chép từ PDF hoặc từ máy Mac thường ở dạng tổ hợp (NFD). Nhìn giống hệt chữ gõ bằng Unikey (NFC) nhưng mã khác nhau. Word coi là hai chữ khác nhau nên tìm không ra. Spec bắt VietWord coi là một. Cũng quy tắc đó, khi so sánh hai phiên bản thì không được báo khác biệt giả giữa NFC và NFD.

### 3.2. Gõ Unikey khi đang bật theo dõi thay đổi

**[Màn hình]** Mở `changes/vietword-add-collab-versioning/specs/vietword-collaboration/spec.md`, scenario "Gõ Unikey khi bật theo dõi thay đổi".

Unikey gõ dấu bằng cách gửi phím xóa lùi rồi gửi lại chữ có dấu. Nếu đang bật theo dõi thay đổi mà xử lý không khéo, mỗi chữ có dấu sẽ để lại một vết xóa, cả trang đỏ lòm. Spec ghi rõ: xóa lùi đúng chữ mình vừa gõ thì phải xóa hẳn, không để lại dấu xóa, giống Word. Lỗi kiểu này chỉ người Việt gặp, nên phải viết thành scenario thì QA mới kiểm.

### 3.3. Chính tả tiếng Việt chạy trên máy

**[Màn hình]** Mở `changes/vietword-add-vietnamese-spellcheck/specs/vietword/spec.md`.

Chính tả dùng crate `vs-proof-vi`, có hai tầng:

- Tầng 1 kiểm âm tiết có hợp lệ không, theo cấu trúc phụ âm đầu, vần, thanh.
- Tầng 2 dùng từ điển từ ghép và các cặp lỗi hay gặp: s/x, tr/ch, d/gi/r, l/n, hỏi/ngã.

Có scenario bắt buộc "không có nội dung rời khỏi máy" và "không có mạng vẫn chạy". Tầng 3, tức bắt lỗi "đúng âm tiết nhưng sai từ" như "dành" và "giành", em để change riêng vì cần mô hình ngữ cảnh.

---

## 4. Desktop-first và AI ảnh hưởng tới VietWord (1 phút)

Hai quyết định mới (ADR-0011, ADR-0012) làm em phải sửa spec VietWord:

- **Chia sẻ link.** Spec cũ có scenario "bạn cùng nhóm mở link trên trình duyệt", tức bản web. Bản web dời sang GA nên em bỏ scenario đó. Thay vào là: máy đã cài thì bấm link mở thẳng VietWord; máy chưa cài thì thấy bản xem trước chỉ đọc kèm nút tải từ Store.
- **AI.** AI tắt mặc định. Người dùng tự đưa khóa API hoặc chạy mô hình trên máy. Không có nút đăng nhập Claude, vì chính sách Anthropic không cho. Mọi chỗ AI sửa hiện dạng theo dõi thay đổi, tác giả "AI (tên mô hình)", để giảng viên biết đoạn nào do AI viết. Có cổng MCP để Claude Desktop hay Cursor điều khiển VietWord, tắt mặc định, chỉ nhận kết nối trên máy.

Change AI của VietWord phụ thuộc change nền tảng `platform-update-ai-byok-mcp`. Change nền tảng phải archive trước.

---

## 5. Cần anh/chị chốt và bước tiếp theo (1 phút 30)

Các số liệu sau em đánh dấu "cần chốt ở Cổng 1":

- Tìm trong tài liệu 300 trang ra kết quả đầu tiên ≤ 1 giây.
- Trộn 200 bản ghi ≤ 60 giây.
- Thu hồi link có hiệu lực ≤ 60 giây.
- Tự tạo phiên bản mỗi 10 phút, giữ 30 ngày.
- So sánh 80 trang ≤ 10 giây.
- Tối thiểu 200 bước hoàn tác.

Ngoài ra:

- Khoảng 21 mã tính năng mới (WRD-F1.5, F1.7, F2.7, F8.5, F10.6…) cần thêm vào PRD VietWord.
- Pháp chế cần trả lời: khi người dùng tự dùng khóa API của mình thì ai là bên chuyển dữ liệu ra nước ngoài.

Hai hạn chế em nói trước:

- `tasks.md` của change `vietword-add-page-design-fields` là bản nháp em sinh từ danh sách scenario, chưa ước lượng công. Các change khác cũng cần anh LamTHH review lại phần design và tasks.
- Spec là hành vi mục tiêu, chưa phải hành vi đang chạy. Bước đầu tiên trong tasks là chạy thử từng scenario trên WordCraft hiện tại để biết cái nào đạt sẵn.

Bước tiếp theo: LamTHH review design và tasks, chốt các số liệu trên, rồi đưa 7 change qua Cổng 1.

Em xin hết, mời anh/chị góp ý.

---

## Hỏi đáp dự kiến

**Hỏi: WordCraft đã có 97,7% tính năng thì viết spec để làm gì?**
Đáp: 97,7% là có nút. Độ sâu chỉ khoảng 71%. Spec cho biết "làm đúng" nghĩa là gì: đúng với tiếng Việt, đúng khi mở bằng Word. Bước đầu tiên trong tasks là chạy từng scenario trên WordCraft, cái nào đạt sẵn thì đánh dấu xong luôn, không làm lại.

**Hỏi: Sao tách thành 3 capability?**
Đáp: Hướng dẫn OpenSpec của dự án đặt ngưỡng 40 requirement cho một capability. Gộp hết thì `vietword` hơn 70. Tách theo phần ai sở hữu: soạn thảo, cộng tác (cần máy chủ), AI (cần threat model riêng).

**Hỏi: Cộng tác thời gian thực như Google Docs có không?**
Đáp: MVP có theo dõi thay đổi, bình luận, so sánh và gộp, đều chạy không cần máy chủ. Beta có link chia sẻ và khóa theo đoạn (L2). Cùng sửa một đoạn thời gian thực (L3) để GA, chờ ADR.

**Hỏi: Mở bằng Word mà lệch số trang thì sao?**
Đáp: Đó là rủi ro lớn nhất, ghi là WRD-R1. Kiểm bằng bộ tài liệu thật (corpus): QA mở bằng Word và ghi kết quả tham chiếu, VietWord phải khớp. Ưu tiên phông tương thích mét để chữ chiếm cùng bề rộng.

**Hỏi: Gói tác vụ AI có phải plug-in chạy code không?**
Đáp: Không. Gói chỉ chứa chữ (câu lệnh mẫu, mô tả). Gói có mã hoặc tệp nhị phân bị từ chối. Plug-in chạy code của bên thứ ba không làm ở MVP vì rủi ro bảo mật.

**Hỏi: Khi nào xong?**
Đáp: Chưa ước lượng được vì tasks chưa qua PIC. Sau khi chạy thử scenario trên WordCraft, em và anh LamTHH sẽ biết phần nào đạt sẵn và tổng hợp lại theo đợt MVP, Beta.
