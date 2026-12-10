## ADDED Requirements

### Requirement: Đổi chữ hoa thường, xóa định dạng và hiện ký tự ẩn (WRD-F1.7)
Hệ thống SHALL đổi vùng chọn sang chữ thường, CHỮ HOA, Viết hoa chữ đầu câu, Viết Hoa Mỗi Từ (mỗi âm tiết) và đảo hoa thường, giữ đúng dấu thanh và dấu mũ của chữ tiếng Việt kể cả khi chữ gốc ở dạng NFD, và kết quả SHALL được lưu ở dạng NFC; hệ thống SHALL có lệnh xóa định dạng trực tiếp của ký tự (giữ chữ, liên kết và kiểu đoạn); hệ thống SHALL có nút hiện ký tự ẩn (dấu đoạn ¶, dấu cách, tab, dấu cách không ngắt, ngắt trang, ngắt phần), và ký tự ẩn SHALL NOT xuất hiện khi in hoặc xuất PDF.

#### Scenario: Viết hoa tên người có dấu
- **GIVEN** đoạn "nguyễn thị ánh tuyết, đặng văn ơn"
- **WHEN** người dùng chọn đoạn và chọn CHỮ HOA
- **THEN** đoạn thành "NGUYỄN THỊ ÁNH TUYẾT, ĐẶNG VĂN ƠN"
- **WHEN** người dùng chọn Viết Hoa Mỗi Từ
- **THEN** đoạn thành "Nguyễn Thị Ánh Tuyết, Đặng Văn Ơn"

#### Scenario: Chữ NFD dán từ PDF
- **GIVEN** chữ "trường đại học" ở dạng tổ hợp (NFD) dán từ PDF mà không qua chuẩn hóa
- **WHEN** người dùng chọn CHỮ HOA
- **THEN** kết quả hiển thị "TRƯỜNG ĐẠI HỌC" không rời dấu
- **AND** tìm "TRƯỜNG" gõ bằng bộ gõ tìm thấy cụm vừa đổi

#### Scenario: Xóa định dạng chữ dán từ web
- **GIVEN** một câu có phông lạ, cỡ 15, màu đỏ và một liên kết bên trong, nằm trong đoạn kiểu "Tiêu đề 2"
- **WHEN** người dùng chọn câu và bấm Xóa định dạng
- **THEN** câu dùng phông, cỡ và màu của kiểu "Tiêu đề 2"
- **AND** liên kết vẫn bấm được và đoạn vẫn là "Tiêu đề 2"

#### Scenario: Tìm dấu cách thừa bằng ký tự ẩn
- **GIVEN** tài liệu có hai dấu cách liền nhau giữa "báo" và "cáo"
- **WHEN** người dùng bật hiện ký tự ẩn
- **THEN** hai dấu chấm giữa dòng hiện giữa "báo" và "cáo", cuối mỗi đoạn có ¶
- **AND** khi xuất PDF lúc ký tự ẩn đang bật, PDF không có ¶ hay dấu chấm giữa dòng

### Requirement: Ký hiệu, ký tự đặc biệt và đường kẻ ngang (WRD-F1.8)
Hệ thống SHALL có hộp chèn ký hiệu tìm được theo tên tiếng Việt và tiếng Anh, có nhóm ký hiệu dùng gần đây và nhóm thường dùng (°, ±, ×, ÷, ≤, ≥, ≠, →, ∑, €, ₫, §, ©), gán được phím tắt cho ký hiệu; khi phông hiện tại không có ký hiệu, hệ thống SHALL hiển thị bằng phông dự phòng và nhúng phông đó khi xuất PDF; hệ thống SHALL chèn đường kẻ ngang bằng lệnh và khi người dùng gõ `---` rồi Enter ở đầu đoạn, và một lần Hoàn tác SHALL trả lại chữ `---`.

#### Scenario: Tìm ký hiệu bằng tiếng Việt
- **WHEN** người dùng mở hộp ký hiệu và gõ "do"
- **THEN** danh sách có "°" (độ) trong kết quả
- **WHEN** người dùng chèn "°" rồi mở lại hộp ký hiệu
- **THEN** "°" nằm đầu nhóm dùng gần đây

#### Scenario: Ký hiệu đồng khi phông thiếu
- **GIVEN** đoạn dùng một phông không có ký tự "₫"
- **WHEN** người dùng chèn "₫" sau "150.000"
- **THEN** "₫" hiển thị đúng, không thành ô vuông
- **AND** PDF xuất ra hiển thị "₫" trên máy không cài phông dự phòng

#### Scenario: Gõ nhanh đường kẻ ngang
- **WHEN** người dùng gõ `---` ở đầu một đoạn trống rồi nhấn Enter
- **THEN** một đường kẻ ngang hết chiều rộng vùng chữ thay cho `---`
- **AND** một lần Ctrl+Z trả lại chữ `---`
- **AND** sau khi lưu .docx và mở bằng Microsoft Word, đường kẻ vẫn hiện ở cùng vị trí

### Requirement: Chuyển chữ thành bảng và bảng thành chữ (WRD-F3.7)
Hệ thống SHALL chuyển các đoạn đang chọn thành bảng theo ký tự phân cách tab, dấu chấm phẩy, dấu phẩy, đoạn hoặc ký tự người dùng nhập, tự đề xuất số cột; khi chọn dấu phẩy mà dữ liệu có số thập phân kiểu Việt Nam (ví dụ "1.234,5"), hệ thống SHALL cảnh báo số sẽ bị tách và đề xuất tab hoặc dấu chấm phẩy; hệ thống SHALL chuyển bảng thành chữ với ký tự phân cách người dùng chọn, giữ nội dung của ô gộp đúng một lần.

#### Scenario: Danh sách sinh viên dán từ email
- **GIVEN** 4 đoạn dạng "MSSV;Họ tên;Lớp" với dòng đầu là tiêu đề
- **WHEN** người dùng chọn 4 đoạn và chọn Chuyển thành bảng
- **THEN** hộp thoại đề xuất phân cách "dấu chấm phẩy" và 3 cột
- **WHEN** người dùng xác nhận
- **THEN** bảng 4 hàng 3 cột, hàng đầu là "MSSV", "Họ tên", "Lớp"

#### Scenario: Dấu phẩy thập phân
- **GIVEN** đoạn "Điểm TB, 7,5" và đoạn "Học phí, 12.500.000"
- **WHEN** người dùng chọn phân cách "dấu phẩy"
- **THEN** VietWord cảnh báo "Dữ liệu có số dùng dấu phẩy thập phân, số sẽ bị tách thành hai cột" và đề xuất tab hoặc dấu chấm phẩy
- **AND** bảng chỉ được tạo khi người dùng xác nhận lần nữa

#### Scenario: Bảng có ô gộp thành chữ
- **GIVEN** bảng 3 hàng, hàng đầu gộp 3 ô thành "DANH SÁCH NHÓM"
- **WHEN** người dùng chuyển bảng thành chữ với phân cách tab
- **THEN** đoạn đầu là "DANH SÁCH NHÓM" đúng một lần, các đoạn sau mỗi đoạn là một hàng

### Requirement: Gạch nối cho đoạn tiếng Anh và đánh số dòng (WRD-F4.5)
Hệ thống SHALL có ngắt từ bằng gạch nối tự động hoặc thủ công, chỉ áp dụng cho đoạn có ngôn ngữ tiếng Anh (WRD-F5.3) và SHALL NOT chèn gạch nối vào đoạn tiếng Việt; hệ thống SHALL đánh số dòng ở lề trái theo trang, theo phần hoặc liên tục, chọn được bước nhảy và bỏ qua được đoạn cụ thể; cả hai thiết lập SHALL giữ được khi khứ hồi với Microsoft Word và số dòng SHALL hiện trong PDF xuất ra.

#### Scenario: Tài liệu song ngữ bật gạch nối
- **GIVEN** báo cáo có phần tóm tắt tiếng Việt và phần Abstract tiếng Anh, cả hai căn đều
- **WHEN** người dùng bật gạch nối tự động
- **THEN** đoạn Abstract có thể ngắt từ cuối dòng bằng gạch nối, ví dụ "informa-tion"
- **AND** đoạn tiếng Việt không có âm tiết nào bị tách bằng gạch nối

#### Scenario: Đánh số dòng để giảng viên góp ý
- **GIVEN** đề cương 6 trang
- **WHEN** giảng viên bật đánh số dòng theo trang, bước 5
- **THEN** lề trái mỗi trang hiện 5, 10, 15… bắt đầu lại từ 1 ở trang mới
- **AND** sau khi lưu .docx và mở bằng Microsoft Word, số dòng hiện giống VietWord
- **AND** PDF xuất ra có số dòng

### Requirement: Thước, lưới, chia cửa sổ và xem hai tài liệu cạnh nhau (WRD-F2.6)
Hệ thống SHALL có thước ngang và dọc (đơn vị mặc định là cm khi giao diện tiếng Việt, đổi được sang inch, mm, pt), lưới căn đối tượng, phóng to từ 10% đến 500%, chia một tài liệu thành hai khung cuộn riêng, mở thêm cửa sổ cho cùng tài liệu, và xem hai tài liệu cạnh nhau có cuộn đồng bộ bật tắt được; các thiết lập xem SHALL NOT làm thay đổi nội dung tệp.

#### Scenario: Thước đơn vị cm
- **GIVEN** VietWord mới cài với giao diện tiếng Việt
- **WHEN** người dùng bật thước
- **THEN** thước hiển thị cm và kéo lề trái tới 3 cm khớp lề 3 cm trong Bố cục › Lề

#### Scenario: Đối chiếu bản sửa với bản gốc
- **GIVEN** người dùng mở "Do-an-v1.docx" và "Do-an-v2.docx"
- **WHEN** người dùng chọn Xem cạnh nhau
- **THEN** hai tài liệu hiện song song, cuộn một bên thì bên kia cuộn theo
- **WHEN** người dùng tắt cuộn đồng bộ
- **THEN** hai bên cuộn độc lập

#### Scenario: Chia cửa sổ để sửa chương cuối theo chương đầu
- **GIVEN** tài liệu 80 trang
- **WHEN** người dùng chia cửa sổ, khung trên ở trang 3, khung dưới ở trang 75
- **THEN** sửa chữ ở khung dưới không làm khung trên cuộn đi
- **AND** lưu tệp rồi mở lại, tài liệu không có thay đổi nào do việc chia cửa sổ

### Requirement: Giao diện tiếng Việt (WRD-F2.7)
Hệ thống SHALL hiển thị toàn bộ giao diện (menu, ribbon, hộp thoại, thông báo lỗi, trợ giúp) bằng tiếng Việt khi ngôn ngữ hệ điều hành là tiếng Việt, cho đổi sang tiếng Anh trong Cài đặt mà không cần cài lại; thuật ngữ SHALL theo bảng thuật ngữ chung của VietSoft; ngôn ngữ giao diện và ngôn ngữ kiểm tra chính tả SHALL đặt riêng được; chữ trên giao diện tiếng Việt SHALL NOT bị cắt cụt ở màn hình 1366×768, tỷ lệ 100%.

#### Scenario: Máy cài Windows tiếng Việt
- **GIVEN** máy có ngôn ngữ hiển thị Windows là tiếng Việt
- **WHEN** người dùng mở VietWord lần đầu
- **THEN** ribbon hiện "Trang đầu", "Chèn", "Bố cục", "Tham chiếu", "Xem lại" và hộp thoại lưu hiện "Lưu", "Hủy"

#### Scenario: Giao diện tiếng Anh, chính tả tiếng Việt
- **GIVEN** người dùng đổi giao diện sang tiếng Anh
- **WHEN** người dùng gõ một đoạn tiếng Việt có lỗi "sử lý"
- **THEN** menu hiện tiếng Anh và "sử lý" vẫn bị gạch chân theo từ điển tiếng Việt

#### Scenario: Màn hình nhỏ
- **GIVEN** cửa sổ VietWord phóng hết màn hình 1366×768, tỷ lệ 100%, giao diện tiếng Việt
- **WHEN** QA mở lần lượt mọi tab ribbon và các hộp thoại Đoạn, Phông, Trang
- **THEN** không có nhãn nào bị cắt thành "…" hay tràn khỏi nút

### Requirement: Kiểu trích dẫn Việt Nam (WRD-F7.4)
Hệ thống SHALL có sẵn hai kiểu trích dẫn "APA 7 – Việt Nam" và "IEEE – Việt Nam": tài liệu tiếng Việt xếp trước tài liệu nước ngoài, tác giả người Việt xếp theo tên, trích dẫn trong bài ghi đủ họ tên tác giả người Việt, nguồn tiếng Việt từ 3 tác giả dùng "và cộng sự"; với "IEEE – Việt Nam", số thứ tự SHALL theo thứ tự trong danh mục; danh mục và trích dẫn SHALL hiển thị nguyên văn khi mở bằng Microsoft Word.

#### Scenario: Danh mục APA 7 – Việt Nam
- **GIVEN** báo cáo trích dẫn "Trần Văn Bình (2022)", "Smith, J. (2021)", "Nguyễn Thị An (2023)"
- **WHEN** người dùng chọn kiểu "APA 7 – Việt Nam" và cập nhật danh mục
- **THEN** danh mục có nhóm "Tài liệu tiếng Việt" trước nhóm "Tài liệu tiếng Anh"
- **AND** trong nhóm tiếng Việt, "Nguyễn Thị An" đứng trước "Trần Văn Bình" (xếp theo tên An trước Bình)
- **AND** trích dẫn trong bài hiện "(Nguyễn Thị An, 2023)", không rút gọn thành "(Nguyễn, 2023)"

#### Scenario: Ba tác giả người Việt
- **GIVEN** nguồn tiếng Việt có 3 tác giả "Lê Văn Cường", "Phạm Thu Hà", "Đỗ Minh Khoa", năm 2024
- **WHEN** người dùng chèn trích dẫn kiểu "APA 7 – Việt Nam"
- **THEN** trích dẫn hiện "(Lê Văn Cường và cộng sự, 2024)"

#### Scenario: IEEE – Việt Nam đánh số theo danh mục
- **GIVEN** báo cáo kiểu "IEEE – Việt Nam" có 5 nguồn, trong đó 2 nguồn tiếng Việt
- **WHEN** người dùng thêm một nguồn tiếng Việt mới và cập nhật danh mục
- **THEN** nguồn mới nằm trong nhóm tiếng Việt và mọi số "[n]" trong bài cập nhật theo thứ tự mới của danh mục

#### Scenario: Mở bằng Word
- **GIVEN** báo cáo dùng "APA 7 – Việt Nam" lưu .docx
- **WHEN** giảng viên mở bằng Microsoft Word
- **THEN** trích dẫn và danh mục hiển thị đúng như trong VietWord và không bị Word tự đổi sang kiểu khác khi mở

### Requirement: Nhập kiểu trích dẫn từ tệp CSL (WRD-F7.4, Beta)
Ở bản Beta, hệ thống SHALL cho nhập kiểu trích dẫn của trường từ tệp CSL và áp dụng cho trích dẫn, danh mục đang có; tệp CSL lỗi SHALL bị từ chối kèm vị trí lỗi mà không làm hỏng trích dẫn đang có.

#### Scenario: Nhập kiểu của trường
- **GIVEN** báo cáo có 8 trích dẫn kiểu "APA 7 – Việt Nam"
- **WHEN** người dùng nhập tệp CSL hợp lệ "Quy-dinh-truong.csl" và chọn kiểu đó
- **THEN** cả 8 trích dẫn và danh mục đổi theo kiểu mới
- **AND** kiểu mới nằm trong danh sách kiểu khi mở tài liệu khác

#### Scenario: Nhập tệp CSL lỗi
- **GIVEN** báo cáo đang dùng "APA 7 – Việt Nam"
- **WHEN** người dùng nhập một tệp CSL thiếu thẻ đóng
- **THEN** VietWord báo "Tệp kiểu trích dẫn không hợp lệ" kèm vị trí lỗi
- **AND** trích dẫn trong báo cáo giữ nguyên kiểu "APA 7 – Việt Nam"

### Requirement: Quy tắc trộn thư, khối địa chỉ và lời chào (WRD-F8.5)
Ở bản Beta, hệ thống SHALL có quy tắc trộn thư IF…THEN…ELSE, bỏ qua bản ghi theo điều kiện (SKIPIF) và chuyển bản ghi (NEXT); khối địa chỉ theo thứ tự Việt Nam (họ tên, số nhà và đường, xã hoặc phường, tỉnh hoặc thành phố theo cấu trúc hành chính 2 cấp) tự bỏ dòng trống; dòng lời chào theo giới tính hoặc danh xưng ("Kính gửi Ông", "Kính gửi Bà", "Kính gửi Anh/Chị" khi thiếu dữ liệu); tài liệu mẫu SHALL dùng các trường chuẩn để mở bằng Microsoft Word không báo lỗi trường.

#### Scenario: Lời chào theo giới tính
- **GIVEN** danh sách có cột "GioiTinh" với giá trị "Nam", "Nữ" và một bản ghi để trống
- **WHEN** người dùng chèn dòng lời chào theo cột "GioiTinh" và trộn
- **THEN** các bản lần lượt bắt đầu "Kính gửi Ông …", "Kính gửi Bà …", "Kính gửi Anh/Chị …"

#### Scenario: Bỏ qua người đã đóng học phí
- **GIVEN** danh sách 200 sinh viên, 150 người có cột "DaDong" là "Có"
- **WHEN** người dùng thêm quy tắc bỏ qua khi "DaDong" bằng "Có" và trộn
- **THEN** tài liệu kết quả có đúng 50 giấy báo

#### Scenario: Khối địa chỉ thiếu số nhà
- **GIVEN** bản ghi có họ tên, xã và tỉnh nhưng cột số nhà và đường để trống
- **WHEN** người dùng xem trước bản ghi đó
- **THEN** khối địa chỉ có 3 dòng, không có dòng trống ở giữa

#### Scenario: Tài liệu mẫu mở bằng Word
- **GIVEN** tài liệu mẫu có quy tắc IF, SKIPIF, khối địa chỉ và lời chào
- **WHEN** người dùng lưu .docx và mở bằng Microsoft Word, kết nối cùng tệp dữ liệu
- **THEN** Word không báo lỗi trường và bản xem trước bản ghi đầu giống VietWord

### Requirement: Phong bì và nhãn (WRD-F8.6)
Ở bản Beta, hệ thống SHALL tạo phong bì (khổ DL, C5, C6, C4 và khổ tự nhập) có địa chỉ người gửi và người nhận, và tờ nhãn A4 có mẫu 2×7, 3×7, 3×8 và mẫu tự nhập số hàng, số cột, lề, khoảng cách; phong bì và nhãn SHALL lấy được dữ liệu từ nguồn trộn thư (WRD-F8.1); khi chữ tràn khỏi nhãn, hệ thống SHALL đánh dấu nhãn đó khi xem trước thay vì cắt chữ không báo.

#### Scenario: In nhãn gửi giấy mời
- **GIVEN** danh sách 40 khách mời có họ tên và địa chỉ
- **WHEN** người dùng chọn nhãn A4 mẫu 3×7 và trộn từ danh sách
- **THEN** kết quả có 2 trang, 21 nhãn ở trang đầu và 19 nhãn ở trang sau, mỗi nhãn là một khách mời

#### Scenario: Địa chỉ quá dài
- **GIVEN** một bản ghi có địa chỉ 4 dòng dài
- **WHEN** người dùng xem trước tờ nhãn mẫu 3×8
- **THEN** nhãn của bản ghi đó có viền cảnh báo và chú thích "Chữ tràn khỏi nhãn"

#### Scenario: Phong bì khổ DL
- **WHEN** người dùng tạo phong bì khổ DL với địa chỉ người nhận và in ra máy in
- **THEN** khổ giấy gửi tới máy in là 110×220 mm và địa chỉ người nhận nằm ở nửa dưới bên phải

### Requirement: Chữ cái đầu lớn và đối tượng nhúng (WRD-F3.8)
Ở bản Beta, hệ thống SHALL tạo chữ cái đầu lớn (trong lề hoặc thả trong đoạn, 2 đến 10 dòng) mà dấu tiếng Việt của chữ không bị cắt; hệ thống SHALL hiển thị và giữ nguyên khi lưu các đối tượng nhúng (OLE) có trong tệp .docx, cho mở đối tượng bằng ứng dụng tương ứng sau khi người dùng xác nhận, và SHALL NOT tự chạy đối tượng nhúng; đối tượng nhúng là tệp chạy được (.exe, .bat, .js, .vbs, .ps1) SHALL bị chặn mở.

#### Scenario: Chữ đầu lớn có dấu
- **GIVEN** đoạn mở đầu "Ở vùng cao, mùa xuân đến muộn…"
- **WHEN** người dùng tạo chữ cái đầu lớn 3 dòng
- **THEN** chữ "Ở" chiếm 3 dòng và dấu hỏi phía trên hiển thị đủ, không bị cắt bởi dòng trên
- **AND** sau khi lưu .docx và mở bằng Microsoft Word, chữ cái đầu lớn vẫn chiếm 3 dòng

#### Scenario: Bảng Excel nhúng từ Word
- **GIVEN** tệp .docx tạo bằng Word có một bảng Excel nhúng
- **WHEN** người dùng mở bằng VietWord, sửa đoạn khác, lưu và mở lại bằng Word
- **THEN** bảng Excel nhúng vẫn mở và sửa được trong Word

#### Scenario: Đối tượng nhúng là tệp chạy được
- **GIVEN** tệp .docx nhận qua email có một đối tượng nhúng "hoa-don.exe"
- **WHEN** người dùng nhấp đúp vào đối tượng
- **THEN** VietWord không chạy tệp và báo "Đối tượng nhúng là tệp chạy được nên đã bị chặn"
