# 01. Quy trình BA/PO của VietSoft

| Thuộc tính | Giá trị |
|---|---|
| Mã tài liệu | VS-PRC-01 |
| Phiên bản | 0.1 |
| Ngày | 07/12/2026 |
| Áp dụng cho | Toàn bộ 8 app và nền tảng chung |

Tài liệu này trả lời ba câu hỏi: **ai làm gì**, **một tính năng đi qua những bước nào**, và **thế nào là "xong"**. Phần cuối là ghi chú cho thực tập sinh.

---

## 1. Vai trò và trách nhiệm (RACI)

| Hoạt động | Mentor/PO | BA | Tech Lead | PIC app (Dev) | QA | Security champion | UX | Pháp chế |
|---|---|---|---|---|---|---|---|---|
| Tầm nhìn, ưu tiên release | **A** | R | C | I | I | I | C | I |
| Nghiên cứu người dùng, đối thủ | C | **A/R** | I | R (teardown) | I | I | R | I |
| PRD | A | **R** | C | C | C | C | C | C |
| OpenSpec proposal + specs | A | **R** | C | R | C | C | I | I |
| design.md, ADR | I | C | **A** | R | I | C | I | I |
| tasks.md, ước lượng | I | C | A | **R** | C | I | I | I |
| Threat model | I | C | A | R | I | **R** | I | I |
| Thiết kế giao diện | C | C | I | C | I | I | **A/R** | I |
| Lập trình (kể cả dùng AI agent) | I | I | A | **R** | I | C | I | I |
| Kiểm thử theo scenario | I | C | I | C | **A/R** | C | I | I |
| Nghiệm thu tính năng | **A** | R | C | I | R | C | C | I |
| Yêu cầu tuân thủ pháp luật | I | R | I | I | I | C | I | **A** |

R = thực hiện, A = chịu trách nhiệm cuối cùng, C = được hỏi ý kiến, I = được thông báo.

> **Lưu ý cho BA:** ADR là quyết định kỹ thuật, người chốt là Tech Lead. BA được (và nên) soạn nháp ADR khi quyết định đó ảnh hưởng tới phạm vi sản phẩm, nhưng trạng thái luôn là "Đề xuất" cho tới khi Tech Lead duyệt. Bộ ADR trong `02-nen-tang-chung/adr/` đều ở trạng thái này.

## 2. Vòng đời một tính năng

```mermaid
flowchart LR
    A[1. Ý tưởng<br/>backlog] --> B[2. Discovery<br/>BA]
    B --> C[3. PRD<br/>BA]
    C --> D[4. OpenSpec change<br/>proposal + specs]
    D --> G1{Cổng 1<br/>Spec review}
    G1 -- đạt --> E[5. Thiết kế<br/>design.md, ADR,<br/>threat model]
    G1 -- chưa --> D
    E --> F[6. Tasks + ước lượng]
    F --> G2{Cổng 2<br/>Ready}
    G2 --> H[7. Build<br/>apply change]
    H --> I[8. Verify<br/>QA theo scenario]
    I --> G3{Cổng 3<br/>Done}
    G3 --> J[9. Release<br/>feature flag]
    J --> K[10. Archive<br/>cập nhật specs]
    K --> L[11. Đo lường<br/>sau 2-4 tuần]
    L -.-> A
```

| Bước | Đầu vào | Đầu ra | Người làm | Tiêu chí để sang bước sau |
|---|---|---|---|---|
| 1. Ý tưởng | Phản hồi người dùng, khảo sát, đối thủ, yêu cầu pháp lý | Một dòng trong backlog có mã ID | Bất kỳ ai | Có mô tả vấn đề 1–2 câu |
| 2. Discovery | Dòng backlog | Ghi chú phỏng vấn, teardown đối thủ, dữ liệu | BA (+PIC) | Trả lời được: ai gặp vấn đề, bao nhiêu người, giải pháp hiện tại của họ |
| 3. PRD | Kết quả discovery | Mục tương ứng trong PRD của app | BA | Có persona, user story, phạm vi, chỉ số |
| 4. OpenSpec change | PRD | `openspec/changes/<id>/proposal.md` + `specs/` | BA soạn, PIC góp ý | Mọi requirement có ít nhất 1 scenario; `openspec validate` qua |
| Cổng 1 | | Biên bản review | PO, BA, Tech Lead, QA | Không còn câu hỏi mở loại "chặn" |
| 5. Thiết kế | Specs đã duyệt | `design.md`, ADR (nếu có), mục threat model | PIC, Tech Lead, Security champion | Rủi ro bảo mật mức Cao có biện pháp |
| 6. Tasks | design.md | `tasks.md` có ước lượng | PIC | Mỗi task ≤ 2 ngày công |
| Cổng 2 | | | PIC, Tech Lead | Đạt Definition of Ready |
| 7. Build | tasks.md | Mã + test | PIC (có thể dùng AI agent) | CI xanh |
| 8. Verify | Scenario trong specs | Báo cáo test | QA | Mọi scenario Must đạt |
| Cổng 3 | | | PO, QA | Đạt Definition of Done |
| 9. Release | Build đã duyệt | Bản phát hành, release note tiếng Việt | Tech Lead | Bật feature flag theo nhóm người dùng |
| 10. Archive | Change đã phát hành | `openspec/specs/` được cập nhật | BA | Specs phản ánh đúng hành vi đang chạy |
| 11. Đo lường | Dữ liệu sử dụng (đã đồng ý) | Báo cáo chỉ số | BA | Quyết định giữ, cải tiến, hay gỡ |

## 3. Definition of Ready (DoR)

Một change được đưa vào sprint khi đạt **tất cả**:

- [ ] Có mã ID và liên kết tới dòng trong bảng feature breakdown của PRD
- [ ] `proposal.md` nêu rõ **vì sao** (vấn đề, persona, chỉ số) và **phạm vi không làm**
- [ ] Mỗi requirement dùng SHALL/MUST, đo được, có ít nhất 1 scenario thành công và 1 scenario lỗi/biên
- [ ] Có yêu cầu tiếng Việt liên quan (gõ, hiển thị, sắp xếp, tìm kiếm) nếu tính năng có nhập/hiển thị chữ
- [ ] Đã đánh dấu nguồn: "có sẵn từ upstream", "cần Việt hóa", hay "xây mới" (VietWord: "bản tham khảo đã làm", vì VietWord tự viết theo ADR-0013)
- [ ] Đã xét bảo mật: có hoặc không cần mục threat model (ghi rõ lý do nếu không)
- [ ] Đã xét pháp lý: có tham chiếu `PLT-LEG-xx` nếu đụng dữ liệu cá nhân, AI, chữ ký số
- [ ] Phụ thuộc đã được giải quyết hoặc có kế hoạch
- [ ] Tasks đã ước lượng, không task nào > 2 ngày công
- [ ] Thiết kế giao diện (nếu có) đã được UX duyệt

## 4. Definition of Done (DoD)

- [ ] Mọi scenario Must trong specs đạt, có test tự động tương ứng (unit, integration hoặc UI)
- [ ] Không phát sinh lỗi mức Critical/High; lỗi Medium có ticket
- [ ] Chạy đạt bộ corpus tiếng Việt liên quan (không giảm điểm so với bản trước)
- [ ] Chạy đạt ma trận bộ gõ tiếng Việt nếu tính năng có ô nhập chữ
- [ ] Đạt ngân sách hiệu năng của app (xem [yêu cầu chung](../02-nen-tang-chung/02-yeu-cau-chung-nfr.md))
- [ ] Chuỗi giao diện đã có tiếng Việt và tiếng Anh; không cắt chữ ở độ phân giải 1366×768
- [ ] Trợ năng: dùng được bằng bàn phím; nhãn cho screen reader
- [ ] Không thêm dependency có license chưa duyệt (`cargo deny` qua)
- [ ] Tài liệu người dùng và release note tiếng Việt
- [ ] Change đã archive, specs được cập nhật

## 5. Ưu tiên hóa

### 5.1. MoSCoW cho phạm vi release

| Mức | Ý nghĩa ở VietSoft |
|---|---|
| **Must** | Thiếu thì persona chính không dùng thay được công cụ cũ, hoặc vi phạm pháp luật |
| **Should** | Quan trọng, nhưng có cách làm tạm |
| **Could** | Làm nếu còn thời gian; tạo điểm cộng |
| **Won't (lần này)** | Đã cân nhắc và để lại; ghi rõ release dự kiến |

### 5.2. RICE để xếp thứ tự backlog

`Điểm RICE = (Reach × Impact × Confidence) / Effort`

| Thành phần | Cách chấm |
|---|---|
| Reach | Số người dùng bị ảnh hưởng mỗi học kỳ (ước lượng) |
| Impact | 3 = thay đổi hành vi lớn, 2 = cao, 1 = trung bình, 0,5 = thấp, 0,25 = rất thấp |
| Confidence | 100% có dữ liệu, 80% có bằng chứng gián tiếp, 50% phỏng đoán |
| Effort | Người-tuần |

**Ví dụ:** Hàm đọc số thành chữ (VietCell). Reach 2.000 (kế toán, sinh viên kinh tế), Impact 2, Confidence 80%, Effort 1 → RICE = 3.200. Pivot table nâng cao: Reach 500, Impact 1, Confidence 50%, Effort 4 → RICE = 62,5. Kết luận: làm đọc số trước.

### 5.3. Kano để tìm điểm tạo khác biệt

| Loại | Ví dụ VietSoft |
|---|---|
| Cơ bản (thiếu thì bực, có thì bình thường) | Mở docx không vỡ, gõ tiếng Việt không lỗi, lưu tự động |
| Hiệu suất (càng tốt càng hài lòng) | Tốc độ mở file, chất lượng chính tả, độ chính xác OCR |
| Hấp dẫn (không mong đợi nhưng thích) | Mẫu NĐ 30 tự kiểm thể thức, sắp xếp theo tên một cú bấm, âm lịch lặp giỗ |

## 6. Quy ước mã định danh

| Loại | Mẫu | Ví dụ |
|---|---|---|
| Mã app | 3 chữ | WRD (Word), CEL (Cell), SLD (Slide), PDF, BRW (Browser), MAL (Mail), CAL (Calendar), NTN (Notion), PLT (nền tảng) |
| Epic | `<APP>-E<n>` | `CEL-E3` (Sắp xếp, lọc) |
| Tính năng | `<APP>-F<epic>.<n>` | `CEL-F3.4` (Sắp xếp theo tên người Việt) |
| Requirement trong spec | Tên requirement trong `spec.md` + mã tính năng trong ngoặc | `### Requirement: Sắp xếp theo tên người Việt (CEL-F3.4)` |
| Yêu cầu phi chức năng | `<APP>-NFR-<nn>` | `PLT-NFR-05` |
| Bảo mật | `<APP>-SEC-<nn>` | `PDF-SEC-03` |
| Pháp lý | `PLT-LEG-<nn>` | `PLT-LEG-20` |
| ADR | `ADR-<4 số>` | `ADR-0004` |
| OpenSpec change | kebab-case, bắt đầu bằng app | `vietcell-add-vietnamese-name-sort` |

## 7. Nghi thức làm việc (sprint 2 tuần)

| Nghi thức | Khi nào | Thời lượng | Chủ trì | Đầu ra |
|---|---|---|---|---|
| Sprint planning | Thứ Hai đầu sprint | 90 phút | PO | Mục tiêu sprint, danh sách change |
| Daily | Mỗi ngày 9:00 | 15 phút | Luân phiên | Vướng mắc |
| Spec review (Three Amigos: BA + Dev + QA) | Thứ Ba và thứ Năm | 45 phút | BA | Change qua Cổng 1 |
| Upstream sync review | Thứ Hai | 30 phút | PIC 4 app văn phòng | PR merge upstream được duyệt |
| Demo | Thứ Sáu cuối sprint | 60 phút | PO | Phản hồi, nghiệm thu |
| Retro | Sau demo | 45 phút | Luân phiên | 1–3 hành động cải tiến |

## 8. Cách viết yêu cầu tốt

### 8.1. User story

Mẫu: **Là** `<persona>`, **tôi muốn** `<hành động>`, **để** `<giá trị>`.

| Tệ | Tốt |
|---|---|
| "Là người dùng, tôi muốn sắp xếp dữ liệu" | "Là giáo vụ khoa, tôi muốn sắp xếp danh sách sinh viên theo tên rồi đến họ đệm, để in danh sách thi đúng thứ tự như phòng đào tạo" |
| "Hệ thống phải nhanh" | "Mở file docx 50 trang có 20 hình trong ≤ 2 giây trên máy chuẩn (xem PLT-NFR-01)" |
| "Hỗ trợ tiếng Việt tốt" | "Gõ Telex bằng Unikey 4.x ở chế độ Unicode dựng sẵn cho ra đúng ký tự NFC, không lặp ký tự, trong ô soạn thảo và ô tìm kiếm" |

### 8.2. Tiêu chí chấp nhận

VietSoft viết tiêu chí chấp nhận **trực tiếp ở dạng scenario của OpenSpec** để AI agent và QA dùng chung:

```markdown
### Requirement: Sắp xếp theo tên người Việt (CEL-F3.4)
Hệ thống SHALL sắp xếp một cột họ tên theo thứ tự: tên (từ cuối), rồi họ đệm, rồi họ,
dùng thứ tự chữ cái tiếng Việt.

#### Scenario: Danh sách có tên trùng
- **GIVEN** cột A chứa "Trần Văn An", "Nguyễn Thị An", "Lê Bảo Anh"
- **WHEN** người dùng chọn Dữ liệu › Sắp xếp theo tên người Việt
- **THEN** thứ tự là "Nguyễn Thị An", "Trần Văn An", "Lê Bảo Anh"
```

### 8.3. Checklist chất lượng requirement

- [ ] Không có từ mơ hồ: "nhanh", "thân thiện", "dễ dùng", "tốt", "v.v."
- [ ] Mỗi requirement mô tả **một** hành vi
- [ ] Viết theo hành vi người dùng thấy được, không viết cách cài đặt (cách cài đặt để trong `design.md`)
- [ ] Có số liệu khi nói về hiệu năng, giới hạn, thời gian
- [ ] Có trường hợp lỗi: file hỏng, mất mạng, không đủ quyền, dữ liệu rỗng, dữ liệu rất lớn
- [ ] Có trường hợp tiếng Việt: chữ có dấu, chữ không dấu, NFD/NFC, tên dài
- [ ] QA đọc xong viết được test mà không phải hỏi lại

## 9. Ma trận truy vết

Mỗi PRD duy trì bảng truy vết sau (có thể sinh tự động từ OpenSpec về sau):

| Tính năng | Requirement (spec) | Scenario | Test case | Release | Trạng thái |
|---|---|---|---|---|---|
| CEL-F3.4 | Sắp xếp theo tên người Việt | Danh sách có tên trùng | `cel_sort_vn_name_01` | MVP | Đang làm |

## 10. Kiểm soát thay đổi

- Thay đổi phạm vi **trong sprint**: PIC báo BA, BA cập nhật change, PO duyệt nếu ảnh hưởng mục tiêu sprint.
- Thay đổi **requirement đã phát hành**: tạo change mới với `## MODIFIED Requirements`, không sửa trực tiếp `openspec/specs/`.
- Thay đổi ADR đã duyệt: tạo ADR mới với trạng thái "Thay thế ADR-xxxx".

## 11. Ghi chú mentor cho thực tập sinh

Những lỗi BA mới vào nghề hay mắc, và cách tránh:

1. **Viết giải pháp thay vì vấn đề.** "Thêm nút AI" là giải pháp. Vấn đề là "sinh viên mất 2 giờ làm slide từ báo cáo". Bắt đầu từ vấn đề thì sẽ thấy nhiều giải pháp hơn.
2. **Sao chép Office 100%.** Mục tiêu là người dùng làm xong việc, không phải có đủ nút. Dùng tầng "Essentials" trong cách đo của ArtCraft để chọn 20% tính năng phục vụ 80% nhu cầu.
3. **Quên trường hợp lỗi.** Mỗi requirement cần ít nhất một scenario "khi có gì đó sai".
4. **Quên tiếng Việt.** Mỗi ô nhập chữ là một chỗ có thể lỗi bộ gõ. Mỗi danh sách là một chỗ có thể sắp xếp sai thứ tự chữ cái.
5. **Hứa với khách hàng điều chưa có trong spec.** Mọi cam kết phải truy vết được về một requirement.
6. **Không hỏi "đo bằng gì?".** Mỗi tính năng phải trả lời được: sau khi phát hành, nhìn chỉ số nào để biết nó thành công.
7. **Viết tài liệu một lần rồi bỏ.** Spec là tài liệu sống. Archive change xong mà specs không khớp hành vi thật thì spec vô dụng với AI agent.
8. **Ngại hỏi.** Câu hỏi mở cứ ghi vào mục "Câu hỏi mở" kèm người cần trả lời và hạn. Câu hỏi không có chủ thì không ai trả lời.
