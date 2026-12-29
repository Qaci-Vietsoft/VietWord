## ADDED Requirements

### Requirement: Hoàn tác, cắt, dán và dán không định dạng (WRD-F1.5)
Hệ thống SHALL có hoàn tác và làm lại tối thiểu 200 bước, cắt, sao chép, dán giữ định dạng, dán chỉ lấy chữ và dán khớp định dạng đích; dán từ trang web hoặc PDF SHALL chuẩn hóa chữ về NFC và bỏ ký tự điều khiển ẩn; dán SHALL không tải ảnh từ xa khi chưa được người dùng cho phép.

#### Scenario: Dán từ trang web chỉ lấy chữ
- **GIVEN** người dùng sao chép một đoạn có màu nền, phông lạ từ trang báo điện tử
- **WHEN** người dùng dán bằng "Chỉ giữ chữ"
- **THEN** đoạn được dán với kiểu của đoạn đích, không còn màu nền hay phông lạ

#### Scenario: Dán chữ NFD từ PDF
- **GIVEN** chữ "Nghiên cứu" sao chép từ PDF ở dạng tổ hợp (NFD)
- **WHEN** người dùng dán vào VietWord rồi tìm "Nghiên cứu" gõ bằng bộ gõ
- **THEN** tìm thấy cụm vừa dán

#### Scenario: Hoàn tác sau thao tác dài
- **WHEN** người dùng định dạng 50 đoạn rồi bấm Ctrl+Z 50 lần
- **THEN** tài liệu về đúng trạng thái trước 50 thao tác

### Requirement: Sắp xếp đoạn theo thứ tự chữ cái (WRD-F1.6)
Hệ thống SHALL sắp xếp các đoạn hoặc các dòng của bảng đang chọn theo thứ tự chữ cái tiếng Việt (ă, â, đ, ê, ô, ơ, ư là chữ cái riêng), theo số hoặc theo ngày dd/mm/yyyy, tăng hoặc giảm; sắp xếp danh sách tài liệu tham khảo SHALL có tùy chọn sắp tên người Việt theo tên.

#### Scenario: Danh sách từ khóa
- **GIVEN** 5 đoạn "Đường", "Dữ liệu", "Ăn uống", "An toàn", "Ứng dụng"
- **WHEN** người dùng chọn cả 5 đoạn và sắp tăng dần
- **THEN** thứ tự là "An toàn", "Ăn uống", "Dữ liệu", "Đường", "Ứng dụng"

#### Scenario: Sắp ngày kiểu Việt Nam
- **GIVEN** các đoạn bắt đầu bằng "03/02/2026", "15/01/2026", "28/12/2025"
- **WHEN** người dùng sắp theo ngày tăng dần
- **THEN** thứ tự là "28/12/2025", "15/01/2026", "03/02/2026"

### Requirement: Công thức toán (WRD-F3.4)
Hệ thống SHALL chèn và sửa công thức toán bằng trình soạn trực quan và bằng cú pháp kiểu LaTeX hoặc UnicodeMath, lưu dạng OMML trong .docx để mở bằng Microsoft Word vẫn sửa được; công thức có đánh số SHALL tham chiếu chéo được.

#### Scenario: Công thức hồi quy trong báo cáo
- **WHEN** sinh viên gõ `\hat{y} = \beta_0 + \beta_1 x` trong ô công thức
- **THEN** công thức hiển thị dạng toán học
- **AND** mở .docx bằng Microsoft Word, công thức là đối tượng phương trình sửa được, không phải ảnh

#### Scenario: Mở công thức từ Word
- **GIVEN** tệp .docx tạo bằng Word có 12 công thức OMML
- **WHEN** người dùng mở bằng VietWord
- **THEN** cả 12 công thức hiển thị và sửa được

#### Scenario: Cú pháp sai
- **WHEN** người dùng gõ `\frac{1}{` rồi rời ô công thức
- **THEN** VietWord đánh dấu công thức lỗi và giữ nguyên chữ đã gõ để sửa tiếp

### Requirement: Biểu đồ và sơ đồ SmartArt (WRD-F3.6)
Ở bản Beta, hệ thống SHALL chèn biểu đồ (cột, đường, tròn, kết hợp) có bảng dữ liệu sửa được và sơ đồ SmartArt (danh sách, quy trình, phân cấp); cả hai SHALL giữ được khi khứ hồi với Microsoft Word.

#### Scenario: Biểu đồ kết quả khảo sát
- **WHEN** sinh viên chèn biểu đồ tròn và nhập 4 nhóm "Rất hài lòng", "Hài lòng", "Bình thường", "Không hài lòng"
- **THEN** biểu đồ có 4 phần với chú giải đủ dấu
- **AND** mở bằng Word, biểu đồ vẫn sửa được dữ liệu

#### Scenario: SmartArt từ Word
- **GIVEN** tệp .docx có sơ đồ SmartArt phân cấp tạo bằng Word
- **WHEN** người dùng mở, sửa chữ một ô, lưu và mở lại bằng Word
- **THEN** sơ đồ vẫn là SmartArt với chữ đã sửa

### Requirement: Thiết kế trang: theme, watermark, màu và viền trang, cột, trang bìa (WRD-F4.4)
Hệ thống SHALL áp theme (bộ màu, bộ phông), watermark chữ hoặc ảnh ("BẢN NHÁP", "MẬT", logo), màu nền trang, viền trang, chia cột (1–3 cột, cột tùy chỉnh, đường kẻ giữa cột) theo từng phần, và chèn trang bìa từ thư viện; tất cả SHALL giữ được khi khứ hồi với Microsoft Word.

#### Scenario: Watermark "BẢN NHÁP"
- **WHEN** người dùng chèn watermark chữ "BẢN NHÁP" chéo trang
- **THEN** mọi trang có chữ "BẢN NHÁP" mờ, đủ dấu, nằm sau nội dung
- **AND** xuất PDF vẫn có watermark

#### Scenario: Hai cột chỉ cho một phần
- **GIVEN** bài báo khoa học có phần tóm tắt một cột
- **WHEN** người dùng chọn phần nội dung chính và chia 2 cột có đường kẻ giữa
- **THEN** chỉ phần nội dung chính chia 2 cột, phần tóm tắt vẫn một cột

#### Scenario: Viền trang tùy chỉnh
- **GIVEN** sinh viên làm trang bìa khóa luận
- **WHEN** người dùng mở Viền trang › Tùy chỉnh, chọn nét lượn sóng, màu xanh đậm, 1,5 pt, có bóng, cách mép trang 18 pt, chỉ trang đầu, và xem trước trong hộp thoại
- **THEN** chỉ trang đầu có viền lượn sóng xanh đậm có bóng; các trang sau không có viền
- **AND** lưu .docx rồi mở lại, hoặc mở bằng Microsoft Word, vẫn đúng kiểu nét, màu, độ dày, bóng, khoảng cách và trang áp dụng

#### Scenario: Màu trang tự chọn
- **WHEN** người dùng chọn Màu trang › Màu khác và chọn màu #E8F4EA
- **THEN** nền mọi trang có màu đó, và lưu rồi mở lại vẫn giữ màu đó

### Requirement: Liên kết và bookmark (WRD-F7.5)
Hệ thống SHALL chèn liên kết tới trang web, địa chỉ email, đề mục hoặc bookmark trong tài liệu; Ctrl+bấm SHALL mở liên kết; liên kết web SHALL hiện địa chỉ thật khi rê chuột; liên kết nội bộ SHALL hoạt động trong tệp PDF xuất ra.

#### Scenario: Liên kết tới phụ lục
- **GIVEN** bookmark "PhuLucA" đặt ở đầu phụ lục A
- **WHEN** người dùng tạo liên kết từ chữ "xem Phụ lục A" tới bookmark đó rồi xuất PDF
- **THEN** bấm chữ đó trong PDF chuyển tới trang phụ lục A

#### Scenario: Chữ hiển thị khác địa chỉ thật
- **GIVEN** chữ "fpt.edu.vn" có liên kết tới một địa chỉ khác
- **WHEN** người dùng rê chuột lên chữ đó
- **THEN** VietWord hiện địa chỉ thật của liên kết

### Requirement: Trường ngày giờ kiểu Việt Nam (WRD-F8.4)
Hệ thống SHALL chèn trường ngày giờ tự cập nhật với các dạng Việt Nam ("08/12/2026", "Thứ Ba, ngày 08 tháng 12 năm 2026", "Hà Nội, ngày 08 tháng 12 năm 2026"); trường SHALL lưu dạng mã trường của Word để Word hiển thị cùng định dạng; khi lưu, người dùng SHALL chọn giữ trường tự cập nhật hay chốt giá trị.

#### Scenario: Dòng địa danh, ngày tháng của văn bản hành chính
- **GIVEN** hôm nay là 08/12/2026
- **WHEN** người dùng chèn trường dạng "Hà Nội, ngày dd tháng MM năm yyyy"
- **THEN** trường hiển thị "Hà Nội, ngày 08 tháng 12 năm 2026"

#### Scenario: Ngày dưới 10 theo thể thức
- **GIVEN** hôm nay là 05/03/2027
- **WHEN** người dùng chèn trường theo mẫu thể thức NĐ 30/2020
- **THEN** trường hiển thị "ngày 05 tháng 3 năm 2027" (ngày có số 0, tháng 1 và 2 có số 0, các tháng khác không)

### Requirement: Thẻ thông minh @người và @ngày (WRD-F6.4)
Ở bản Beta, hệ thống SHALL cho gõ "@" để chèn thẻ người (từ danh bạ tổ chức hoặc danh bạ trên máy) và thẻ ngày; thẻ SHALL lưu được trong .docx (dạng chữ có siêu dữ liệu) để Word hiển thị đúng chữ; gửi thông báo cho người được nhắc SHALL chỉ có khi tài liệu được chia sẻ qua link VietSoft.

#### Scenario: Giao việc trong biên bản
- **WHEN** người dùng gõ "@Ngu" và chọn "Nguyễn Thị Lan" trong danh sách gợi ý
- **THEN** tài liệu có thẻ "Nguyễn Thị Lan", bấm vào thấy email và đơn vị

#### Scenario: Mở bằng Word
- **WHEN** tài liệu có thẻ người được mở bằng Microsoft Word
- **THEN** Word hiển thị chữ "Nguyễn Thị Lan" bình thường

### Requirement: Chỉ mục (WRD-F7.6)
Hệ thống SHALL cho đánh dấu mục từ chỉ mục, tạo chỉ mục cuối tài liệu sắp theo thứ tự chữ cái tiếng Việt kèm số trang, và cập nhật khi số trang đổi; chỉ mục SHALL lưu dạng trường XE và INDEX của Word.

#### Scenario: Chỉ mục giáo trình
- **GIVEN** giảng viên đánh dấu các mục từ "Độ co giãn", "Cầu", "Cung", "Ảnh hưởng thu nhập"
- **WHEN** giảng viên chèn chỉ mục
- **THEN** chỉ mục có thứ tự "Ảnh hưởng thu nhập", "Cầu", "Cung", "Độ co giãn", mỗi mục kèm số trang

#### Scenario: Cập nhật sau khi thêm nội dung
- **WHEN** giảng viên thêm 3 trang ở chương 1 rồi bấm "Cập nhật chỉ mục"
- **THEN** số trang của các mục từ ở chương sau tăng thêm 3

### Requirement: Gõ bằng giọng nói và đọc to (WRD-F5.7)
Ở bản Beta, hệ thống SHALL gõ bằng giọng nói tiếng Việt qua dịch vụ nhận dạng giọng nói của hệ điều hành hoặc mô hình trên máy, và đọc to vùng chọn bằng giọng tiếng Việt của hệ điều hành; âm thanh SHALL không được gửi ra ngoài máy khi người dùng chưa đồng ý.

#### Scenario: Đọc to đoạn văn
- **GIVEN** máy có giọng đọc tiếng Việt
- **WHEN** người dùng chọn đoạn "Đề tài nghiên cứu ứng dụng học máy trong dự báo" và bấm "Đọc to"
- **THEN** đoạn được đọc bằng giọng tiếng Việt, từ đang đọc được tô sáng

#### Scenario: Gõ giọng nói lần đầu
- **WHEN** người dùng bấm "Gõ bằng giọng nói" lần đầu
- **THEN** VietWord nói rõ âm thanh được xử lý ở đâu (trên máy hay dịch vụ của hệ điều hành) và chỉ bắt đầu nghe khi người dùng đồng ý

### Requirement: Chế độ xem (WRD-F2.5)
Hệ thống SHALL có chế độ xem Bố cục in, Bố cục web, Dàn ý, Nháp, Chế độ đọc, Tập trung (ẩn thanh công cụ) và xem hai trang cạnh nhau; chuyển chế độ xem SHALL không thay đổi nội dung hay vị trí con trỏ.

#### Scenario: Dàn ý để sắp lại chương
- **WHEN** người dùng mở chế độ Dàn ý, thu gọn tới cấp Tiêu đề 2 và kéo mục "2.3" lên trước "2.1"
- **THEN** toàn bộ nội dung của mục 2.3 di chuyển theo và số mục được đánh lại

#### Scenario: Giữ vị trí con trỏ
- **GIVEN** con trỏ ở trang 37
- **WHEN** người dùng chuyển từ Bố cục in sang Chế độ đọc rồi quay lại
- **THEN** con trỏ vẫn ở cùng vị trí trên trang 37

### Requirement: Bảo vệ và làm sạch tài liệu (WRD-F10.6)
Hệ thống SHALL đặt mật khẩu mở tệp (mã hóa chuẩn .docx của Office, AES), hạn chế sửa (chỉ đọc, chỉ bình luận, chỉ điền biểu mẫu), và có lệnh "Kiểm tra trước khi chia sẻ" liệt kê và xóa siêu dữ liệu tác giả, bình luận, thay đổi được theo dõi, chữ ẩn, thuộc tính tùy chỉnh; tệp có mật khẩu SHALL mở được bằng Microsoft Word với cùng mật khẩu.

#### Scenario: Tệp có mật khẩu mở bằng Word
- **WHEN** người dùng đặt mật khẩu mở cho "Hồ sơ dự thầu.docx" và mở bằng Microsoft Word
- **THEN** Word hỏi mật khẩu và mở được với mật khẩu đúng

#### Scenario: Làm sạch trước khi nộp
- **GIVEN** tài liệu còn 4 bình luận, 12 thay đổi chưa chấp nhận và chữ ẩn
- **WHEN** sinh viên chạy "Kiểm tra trước khi chia sẻ"
- **THEN** VietWord liệt kê "4 bình luận, 12 thay đổi chưa xử lý, có chữ ẩn" và xóa từng loại theo lựa chọn

### Requirement: In và thiết lập in (WRD-F10.7)
Hệ thống SHALL in qua hệ thống in của máy, với hộp thoại có xem trước, chọn máy in, khoảng trang ("1-5, 8, 11-13"), số bản, khổ giấy, in hai mặt, in nhiều trang trên một tờ, và in kèm hoặc không kèm bình luận; bản in SHALL khớp bố cục trên màn hình.

#### Scenario: In khoảng trang
- **WHEN** người dùng in khoảng "1-3, 10" của tài liệu 40 trang
- **THEN** bản xem trước và bản in có đúng 4 trang 1, 2, 3, 10

#### Scenario: Khoảng trang sai
- **WHEN** người dùng nhập khoảng "5-2" hoặc "50" cho tài liệu 40 trang
- **THEN** VietWord báo khoảng trang không hợp lệ bằng tiếng Việt và không gửi lệnh in

#### Scenario: Chọn khổ giấy và nhiều trang trên một tờ
- **GIVEN** tài liệu A4 có 3 trang
- **WHEN** người dùng chọn khổ giấy in A5 và 2 trang trên một tờ
- **THEN** bản xem trước và bản in có 2 tờ A5, các trang thu nhỏ vừa tờ giấy và đọc theo thứ tự

#### Scenario: Máy in báo lỗi
- **WHEN** máy in tắt, từ chối lệnh in, hoặc máy tính chưa có máy in nào
- **THEN** VietWord nói rõ bằng tiếng Việt, tài liệu không đổi
- **AND** khi chưa có máy in, người dùng vẫn xem trước được
