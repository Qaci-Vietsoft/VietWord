# vietword Specification

## Purpose
VietWord là trình soạn thảo văn bản của VietSoft, tự phát triển, tham khảo cách làm của WordCraft (ADR-0013). Spec này mô tả hành vi bắt buộc của bản MVP và Beta cho sinh viên (báo cáo, đồ án) và nhân viên văn phòng (văn bản hành chính). Yêu cầu tiếng Việt dùng chung nằm ở `platform-vietnamese-text`. PRD: `03-ung-dung/vietword/PRD.md`.

## Requirements

### Requirement: Mở và lưu docx giữ nguyên nội dung (WRD-F10.1)
Hệ thống SHALL mở và lưu tệp .docx làm định dạng mặc định, và SHALL giữ nguyên khi lưu các phần của tệp mà hệ thống không hiển thị được (macro, SmartArt, đối tượng nhúng, phần mở rộng không biết).

#### Scenario: Lưu tệp có macro
- **GIVEN** tệp .docm chứa macro VBA
- **WHEN** người dùng sửa một đoạn văn và lưu
- **THEN** macro vẫn còn nguyên trong tệp đã lưu
- **AND** macro không được thực thi
- **AND** thanh thông báo cho biết tệp có macro và macro đã bị vô hiệu hóa trong VietWord

#### Scenario: Mở lại bằng Microsoft Word
- **GIVEN** một tệp trong corpus đã được mở và lưu bằng VietWord
- **WHEN** tệp được mở bằng Microsoft Word
- **THEN** Word không báo lỗi tệp hỏng

#### Scenario: Tệp hỏng
- **GIVEN** tệp .docx bị cắt cụt giữa chừng
- **WHEN** người dùng mở tệp
- **THEN** ứng dụng không bị tắt đột ngột
- **AND** hiển thị phần nội dung đọc được kèm thông báo tiếng Việt "Tệp bị hỏng một phần, VietWord đã khôi phục được nội dung có thể đọc"

### Requirement: Thay thế font tương thích mét (WRD-F10.2)
Khi tài liệu dùng font không có trên máy, hệ thống SHALL hiển thị bằng font thay thế có cùng kích thước ký tự và đủ dấu tiếng Việt, SHALL giữ tên font gốc trong tệp, và SHALL cho người dùng biết font nào đang được thay.

#### Scenario: Văn bản Times New Roman trên Linux
- **GIVEN** tài liệu 10 trang dùng Times New Roman cỡ 13, máy không có font này
- **WHEN** người dùng mở tài liệu
- **THEN** tài liệu vẫn có 10 trang
- **AND** chữ có dấu tiếng Việt hiển thị đầy đủ
- **AND** khi lưu, tên font trong tệp vẫn là Times New Roman

#### Scenario: Không có font tương thích mét
- **GIVEN** tài liệu dùng font "VNI-Times" và không có font tương thích mét cho font này
- **WHEN** người dùng mở tài liệu
- **THEN** chữ hiển thị bằng font dự phòng đủ dấu
- **AND** thanh thông báo nêu bố cục có thể thay đổi và gợi ý chuyển mã VNI sang Unicode (WRD-F5.4)

### Requirement: Chính tả tiếng Việt (WRD-F5.1)
Hệ thống SHALL gạch chân từ sai chính tả tiếng Việt trong đoạn có ngôn ngữ tiếng Việt, SHALL đưa tối đa 5 gợi ý sửa theo thứ tự khả năng, và SHALL hoạt động khi không có mạng.

#### Scenario: Lỗi phụ âm đầu thường gặp
- **GIVEN** đoạn văn tiếng Việt chứa "sử lý số liệu" và "chuẩn đoán bệnh"
- **WHEN** kiểm tra chính tả chạy
- **THEN** "sử lý" được gạch chân với gợi ý đầu tiên "xử lý"
- **AND** "chuẩn đoán" được gạch chân với gợi ý đầu tiên "chẩn đoán"

#### Scenario: Âm tiết không tồn tại
- **GIVEN** người dùng gõ "nghành"
- **WHEN** kiểm tra chính tả chạy
- **THEN** "nghành" được gạch chân với gợi ý "ngành"

#### Scenario: Tên riêng và thuật ngữ
- **GIVEN** đoạn văn chứa "Rust", "egui" và "Nguyễn Văn Tèo"
- **WHEN** người dùng chọn "Thêm vào từ điển" cho "egui"
- **THEN** "egui" không bị gạch chân nữa trong mọi tài liệu của người dùng đó
- **AND** tên riêng viết hoa đúng quy tắc âm tiết không bị gạch chân

#### Scenario: Không có mạng
- **GIVEN** máy không có kết nối mạng
- **WHEN** người dùng gõ "sử lý"
- **THEN** từ vẫn được gạch chân và có gợi ý

#### Scenario: Đoạn tiếng Anh xen kẽ
- **GIVEN** tài liệu có một đoạn tiếng Anh giữa các đoạn tiếng Việt
- **WHEN** kiểm tra chính tả chạy
- **THEN** đoạn tiếng Anh được kiểm tra bằng từ điển tiếng Anh, không bị gạch chân toàn bộ

### Requirement: Chuyển mã TCVN3 và VNI sang Unicode (WRD-F5.4)
Khi mở tài liệu có chữ dùng font TCVN3 (họ .Vn…) hoặc VNI (họ VNI-…), hệ thống SHALL đề xuất chuyển sang Unicode, và khi người dùng đồng ý SHALL chuyển cả nội dung chữ lẫn tên font sang font Unicode tương đương, có thể hoàn tác.

#### Scenario: Công văn cũ font .VnTime
- **GIVEN** tệp .doc có đoạn văn font ".VnTime" mà khi hiển thị bằng font thường ra "Céng hoµ x· héi chñ nghÜa ViÖt Nam"
- **WHEN** người dùng mở tệp
- **THEN** thanh thông báo hỏi "Tài liệu dùng bảng mã TCVN3. Chuyển sang Unicode?"
- **WHEN** người dùng chọn Chuyển
- **THEN** đoạn văn hiển thị "Cộng hoà xã hội chủ nghĩa Việt Nam" bằng font Unicode tương đương (giữ kiểu bỏ dấu của bản gốc)
- **AND** một lần Hoàn tác đưa tài liệu về trạng thái trước khi chuyển

#### Scenario: Tài liệu trộn nhiều bảng mã
- **GIVEN** tài liệu có cả đoạn Unicode và đoạn VNI
- **WHEN** người dùng chọn Chuyển
- **THEN** chỉ các đoạn VNI được chuyển, đoạn Unicode giữ nguyên

### Requirement: Mục lục tự động (WRD-F2.2)
Hệ thống SHALL tạo mục lục từ các đoạn dùng kiểu Tiêu đề, có số trang và dấu chấm dẫn, và SHALL cập nhật mục lục bằng một lệnh.

#### Scenario: Thêm chương mới
- **GIVEN** báo cáo có mục lục với 3 chương
- **WHEN** người dùng thêm "Chương 4" dùng kiểu Tiêu đề 1 và chọn Cập nhật mục lục
- **THEN** mục lục có 4 chương với số trang đúng

#### Scenario: Tài liệu chưa có tiêu đề
- **GIVEN** tài liệu không có đoạn nào dùng kiểu Tiêu đề
- **WHEN** người dùng chèn mục lục
- **THEN** hệ thống chèn mục lục trống kèm hướng dẫn "Áp dụng kiểu Tiêu đề 1–3 cho các đề mục để tạo mục lục"

### Requirement: Đánh số trang theo phần (WRD-F4.3)
Hệ thống SHALL cho phép mỗi section có kiểu số trang và số bắt đầu riêng, và SHALL cho phép trang đầu của section không hiển thị số trang.

#### Scenario: Báo cáo có phần mở đầu số La Mã
- **GIVEN** báo cáo tạo từ mẫu FPT
- **WHEN** người dùng xem phần mở đầu và Chương 1
- **THEN** phần mở đầu đánh số i, ii, iii
- **AND** Chương 1 bắt đầu từ trang 1 số Ả Rập
- **AND** trang bìa không có số trang

#### Scenario: Tài liệu Word có nhiều section
- **GIVEN** tệp .docx tạo bằng Microsoft Word có 3 section với kiểu số trang và số bắt đầu khác nhau
- **WHEN** người dùng mở, sửa một đoạn và lưu
- **THEN** số trang của từng section giống như khi mở bằng Microsoft Word

### Requirement: Chú thích cuối trang (WRD-F7.1)
Hệ thống SHALL chèn chú thích cuối trang được đánh số tự động liên tục trong tài liệu, và SHALL đánh số lại khi chú thích được thêm, xóa hoặc di chuyển.

#### Scenario: Xóa chú thích ở giữa
- **GIVEN** tài liệu có chú thích 1, 2, 3
- **WHEN** người dùng xóa điểm tham chiếu của chú thích 2
- **THEN** chú thích 3 trở thành chú thích 2

#### Scenario: Di chuyển đoạn có chú thích
- **GIVEN** tài liệu có chú thích 1, 2, 3
- **WHEN** người dùng cắt đoạn chứa chú thích 3 và dán lên trước chú thích 1
- **THEN** chú thích vừa di chuyển trở thành 1, hai chú thích còn lại thành 2 và 3, nội dung mỗi chú thích không đổi

### Requirement: Trích dẫn và tài liệu tham khảo (WRD-F7.2)
Hệ thống SHALL cho phép tạo nguồn tài liệu, chèn trích dẫn trong văn bản, và sinh danh mục tài liệu tham khảo theo kiểu APA 7 hoặc IEEE; đổi kiểu SHALL cập nhật toàn bộ trích dẫn và danh mục. Hệ thống SHALL NOT tự tạo nguồn tài liệu bằng AI mà không có dữ liệu nguồn do người dùng cung cấp.

#### Scenario: Đổi từ APA sang IEEE
- **GIVEN** báo cáo có 12 trích dẫn kiểu APA "(Nguyễn, 2024)" và danh mục tài liệu tham khảo
- **WHEN** người dùng đổi kiểu trích dẫn sang IEEE
- **THEN** các trích dẫn trở thành "[1]" … "[12]" theo thứ tự xuất hiện
- **AND** danh mục được sắp xếp và định dạng lại theo IEEE

#### Scenario: Tên tác giả tiếng Việt
- **GIVEN** nguồn có tác giả "Nguyễn Văn An"
- **WHEN** trích dẫn kiểu APA được sinh
- **THEN** trích dẫn trong văn bản hiển thị đúng theo cấu hình tên tác giả Việt Nam của kiểu trích dẫn (mặc định giữ nguyên họ tên đầy đủ, ví dụ "(Nguyễn Văn An, 2024)")
- **AND** người dùng có thể đổi sang hiển thị theo họ "(Nguyễn, 2024)" trong cài đặt kiểu

#### Scenario: Nhập từ BibTeX
- **GIVEN** tệp .bib có 20 mục
- **WHEN** người dùng nhập tệp
- **THEN** 20 nguồn xuất hiện trong danh sách nguồn, mục lỗi được báo riêng

### Requirement: Theo dõi thay đổi (WRD-F6.1)
Khi chế độ theo dõi thay đổi bật, hệ thống SHALL ghi lại mọi thao tác chèn, xóa, đổi định dạng kèm tên người sửa và thời gian, và SHALL cho phép chấp nhận hoặc từ chối từng thay đổi hoặc tất cả.

#### Scenario: Giảng viên sửa, sinh viên chấp nhận
- **GIVEN** giảng viên bật theo dõi thay đổi, xóa một câu và chèn một câu, rồi lưu .docx
- **WHEN** sinh viên mở tệp bằng VietWord và chọn Chấp nhận tất cả
- **THEN** văn bản phản ánh đúng các sửa đổi và không còn đánh dấu thay đổi

#### Scenario: Tương thích Word
- **GIVEN** tệp .docx có track changes tạo bởi Microsoft Word
- **WHEN** mở bằng VietWord
- **THEN** từng thay đổi hiển thị đúng tên người sửa và thời gian

### Requirement: Bình luận và trả lời (WRD-F6.2)
Hệ thống SHALL cho phép thêm bình luận vào vùng chọn, trả lời bình luận, đánh dấu đã giải quyết, và khi tài liệu nằm trên cloud SHALL gửi thông báo cho người được @nhắc tên.

#### Scenario: Nhắc tên bạn cùng nhóm
- **GIVEN** tài liệu được chia sẻ quyền bình luận cho 4 thành viên nhóm
- **WHEN** trưởng nhóm viết bình luận "@Minh kiểm tra lại số liệu"
- **THEN** Minh nhận thông báo kèm liên kết mở đúng vị trí bình luận

#### Scenario: Bình luận khi offline
- **GIVEN** người dùng mất mạng
- **WHEN** người dùng thêm bình luận
- **THEN** bình luận được lưu cục bộ và được đồng bộ khi có mạng trở lại

### Requirement: Mẫu báo cáo FPT (WRD-F9.1)
Hệ thống SHALL cung cấp mẫu báo cáo/đồ án của FPT gồm bìa, phụ bìa, lời cam đoan, lời cảm ơn, mục lục, danh mục hình, danh mục bảng, các chương, tài liệu tham khảo, phụ lục, với styles, lề và đánh số trang đã cấu hình sẵn.

#### Scenario: Tạo báo cáo từ mẫu
- **GIVEN** người dùng ở màn hình Tệp › Mới
- **WHEN** người dùng chọn "Báo cáo đồ án FPT" và nhập tên đề tài, tên sinh viên, mã sinh viên
- **THEN** tài liệu mới có bìa điền sẵn thông tin vừa nhập
- **AND** mục lục, danh mục hình, danh mục bảng cập nhật được ngay khi thêm nội dung

#### Scenario: Mẫu được cập nhật
- **GIVEN** mẫu "Báo cáo đồ án FPT" được cập nhật lề trang mới
- **WHEN** người dùng mở một báo cáo đã tạo từ mẫu cũ
- **THEN** báo cáo cũ giữ nguyên định dạng
- **AND** hệ thống chỉ gợi ý "Áp dụng mẫu mới", không tự đổi

### Requirement: Mẫu văn bản hành chính và kiểm tra thể thức (WRD-F9.2)
Hệ thống SHALL cung cấp mẫu văn bản hành chính theo Nghị định 30/2020/NĐ-CP và SHALL có lệnh "Kiểm tra thể thức" liệt kê các điểm không đúng quy định, mỗi điểm có nút chuyển tới vị trí lỗi và giải thích quy định tương ứng. Bộ quy tắc kiểm tra SHALL được BA đối chiếu với Phụ lục của Nghị định trước khi phát hành.

#### Scenario: Lề trái không đúng
- **GIVEN** công văn tạo từ mẫu, người dùng đổi lề trái thành 20 mm
- **WHEN** người dùng chạy Kiểm tra thể thức
- **THEN** danh sách lỗi có mục "Lề trái 20 mm, quy định 30–35 mm"

#### Scenario: Văn bản đúng thể thức
- **GIVEN** công văn tạo từ mẫu, chưa sửa định dạng
- **WHEN** người dùng chạy Kiểm tra thể thức
- **THEN** kết quả "Không phát hiện lỗi thể thức"

### Requirement: Trường đọc số thành chữ trong trộn thư (WRD-F8.2)
Hệ thống SHALL cho phép định dạng một trường trộn thư dạng số thành chữ tiếng Việt, dùng chung quy tắc đọc số của `platform-vietnamese-text`.

#### Scenario: Giấy báo học phí
- **GIVEN** nguồn dữ liệu có cột SoTien với giá trị 12500000
- **WHEN** người dùng trộn thư với trường SoTien định dạng "bằng chữ, đơn vị đồng"
- **THEN** văn bản kết quả có "Mười hai triệu năm trăm nghìn đồng"

#### Scenario: Ô trống
- **GIVEN** một dòng dữ liệu có SoTien trống
- **WHEN** trộn thư
- **THEN** trường hiển thị trống và báo cáo trộn thư liệt kê dòng đó

### Requirement: Xuất PDF (WRD-F10.3)
Hệ thống SHALL xuất PDF có chữ chọn và tìm được (kể cả chữ tiếng Việt có dấu), có bookmark theo cấu trúc tiêu đề và giữ liên kết.

#### Scenario: Tìm chữ có dấu trong PDF đã xuất
- **GIVEN** báo cáo có cụm "phương pháp nghiên cứu"
- **WHEN** xuất PDF và mở bằng một trình đọc PDF khác
- **THEN** tìm "phương pháp" ra kết quả
- **AND** sao chép đoạn văn ra cho chữ Unicode đúng, không vỡ dấu

#### Scenario: Bookmark và liên kết mục lục
- **GIVEN** báo cáo có 5 chương, mỗi chương có mục con, và mục lục tự động
- **WHEN** xuất PDF
- **THEN** PDF có bookmark cho 5 chương và các mục con
- **AND** bấm một dòng trong mục lục chuyển tới đúng trang

### Requirement: Lưu đám mây và chia sẻ link (WRD-F11.1, WRD-F11.2)
Khi người dùng đã đăng nhập, hệ thống SHALL lưu tài liệu lên cloud và đồng bộ tự động, và SHALL cho phép tạo link chia sẻ với quyền Xem, Bình luận hoặc Sửa, trong phạm vi Người được mời, Trong tổ chức, hoặc Ai có link (nếu tổ chức cho phép).

#### Scenario: Bạn cùng nhóm mở link trên trình duyệt
- **GIVEN** sinh viên A chia sẻ link quyền Bình luận trong phạm vi tổ chức FPT
- **WHEN** sinh viên B (đã đăng nhập tài khoản trường) mở link trên trình duyệt chưa cài VietWord
- **THEN** tài liệu mở trong bản web và B bình luận được

#### Scenario: Người ngoài tổ chức mở link nội bộ
- **GIVEN** link có phạm vi Trong tổ chức
- **WHEN** người dùng không thuộc tổ chức mở link
- **THEN** hệ thống từ chối truy cập và cho phép gửi yêu cầu cấp quyền tới chủ tài liệu

#### Scenario: Xung đột khi offline
- **GIVEN** cùng một tài liệu được sửa offline trên hai máy
- **WHEN** cả hai máy có mạng trở lại
- **THEN** không phiên bản nào bị mất; hệ thống giữ cả hai và yêu cầu người dùng chọn hoặc gộp

### Requirement: AI viết lại có gắn nhãn (WRD-F12.1)
Hệ thống SHALL cho phép viết lại vùng chọn theo văn phong (học thuật, hành chính, ngắn gọn, thân mật), SHALL hiển thị bản đề xuất để người dùng chấp nhận hoặc bỏ, và SHALL gắn nhãn "do AI tạo" cho nội dung đã chấp nhận theo PLT-LEG-20.

#### Scenario: Viết lại văn phong học thuật
- **GIVEN** người dùng bôi đen một đoạn 120 từ
- **WHEN** người dùng chọn AI › Viết lại › Học thuật
- **THEN** bản đề xuất hiển thị cạnh đoạn gốc, chưa thay vào tài liệu
- **WHEN** người dùng chọn Chấp nhận
- **THEN** đoạn được thay, có dấu hiệu "do AI tạo" trong giao diện và trong siêu dữ liệu tệp
- **AND** một lần Hoàn tác khôi phục đoạn gốc

#### Scenario: Tổ chức tắt AI
- **GIVEN** quản trị tổ chức đã tắt tính năng AI
- **WHEN** người dùng mở menu AI
- **THEN** các lệnh AI bị ẩn hoặc vô hiệu hóa kèm giải thích "Tổ chức của bạn đã tắt tính năng AI"
