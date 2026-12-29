## ADDED Requirements

### Requirement: Trộn thư từ danh sách (WRD-F8.1)
Hệ thống SHALL trộn thư từ nguồn CSV, .xlsx, .xls, .ods hoặc danh sách gõ tay, cho chèn trường trộn, lọc bản ghi, xem trước từng bản và xuất ra tài liệu mới, phong bì hoặc nhãn; trộn 200 bản ghi SHALL xong trong ≤ 60 giây trên máy chuẩn; khi mở tài liệu có nguồn dữ liệu bên ngoài, hệ thống SHALL hỏi trước khi kết nối và hiển thị đường dẫn đầy đủ (WRD-SEC-08).

#### Scenario: Giấy mời từ danh sách Excel
- **GIVEN** tệp .xlsx có 200 dòng với các cột HoTen, DonVi, ChucVu (dữ liệu giả, ví dụ "Trần Thị Hằng", "Phòng Đào tạo")
- **WHEN** người dùng chèn trường HoTen, DonVi, ChucVu vào mẫu giấy mời và chọn trộn ra tài liệu mới
- **THEN** tài liệu mới có 200 giấy mời, mỗi giấy một trang, họ tên và đơn vị hiển thị đủ dấu
- **AND** thời gian trộn ≤ 60 giây trên máy chuẩn

#### Scenario: CSV lưu bằng Windows-1258
- **GIVEN** tệp CSV lưu bằng bảng mã Windows-1258 chứa "Trần Thị Hằng"
- **WHEN** người dùng chọn tệp đó làm nguồn dữ liệu
- **THEN** hộp thoại nhập đề xuất bảng mã Windows-1258
- **AND** ô xem trước hiển thị "Trần Thị Hằng"

#### Scenario: Nguồn dữ liệu trỏ tới ổ mạng
- **GIVEN** tệp .docx trộn thư có nguồn dữ liệu `\\maychu\chung\danhsach.xlsx`
- **WHEN** người dùng mở tệp
- **THEN** hệ thống không thực hiện kết nối nào tới `\\maychu`
- **AND** thanh thông báo hiển thị đường dẫn đầy đủ và hỏi "Kết nối nguồn dữ liệu này?"

#### Scenario: Thiếu cột trong nguồn dữ liệu
- **GIVEN** mẫu giấy mời dùng trường ChucVu
- **WHEN** người dùng chọn nguồn dữ liệu mới không có cột ChucVu
- **THEN** hệ thống liệt kê trường ChucVu là trường không khớp
- **AND** cho người dùng ánh xạ trường đó sang một cột khác hoặc để trống trước khi trộn

### Requirement: Tab Gửi thư đi theo từng bước như trình soạn thảo quen thuộc (WRD-F8.1)
Tab "Gửi thư" SHALL xếp công cụ theo thứ tự làm việc: 1. Người nhận, 2. Soạn thư, 3. Xem trước, 4. Hoàn tất. Hệ thống SHALL cho chọn danh sách có sẵn hoặc nhập danh sách mới, sửa danh sách người nhận (bỏ chọn từng người, sắp xếp theo cột, tìm), chèn dòng chào, duyệt và tìm bản xem trước, kiểm tra lỗi trước khi trộn, và lưu mỗi người một tệp. Chỉ những người được chọn mới được trộn, theo thứ tự đang xếp. Cách đọc số tiền bằng chữ SHALL chỉ hiện khi mẫu có trường số tiền bằng chữ.

#### Scenario: Tab nói rõ từng bước
- **GIVEN** mẫu giấy mời chưa có trường số tiền bằng chữ
- **WHEN** người dùng mở tab "Gửi thư"
- **THEN** các nhóm hiện theo thứ tự "1. Người nhận", "2. Soạn thư", "3. Xem trước", "4. Hoàn tất"
- **AND** không có lựa chọn cách đọc số tiền
- **AND** khi người dùng chèn trường "SoTien bằng chữ", lựa chọn đọc "nghìn, linh" (miền Bắc) và "ngàn, lẻ" (miền Nam) hiện trong nhóm "2. Soạn thư"
- **AND** cả tab nằm vừa cửa sổ rộng 1366 px

#### Scenario: Chỉ trộn những người được chọn, theo thứ tự đã xếp
- **GIVEN** danh sách "Trần Thị Hằng", "Lê Văn Đức", "Âu Thị Bích"
- **WHEN** người dùng mở "Sửa danh sách" (danh sách người nhận), bỏ chọn "Lê Văn Đức", bấm tiêu đề cột HoTen để xếp theo vần
- **THEN** ô trạng thái ghi "2/3 người nhận được chọn"
- **AND** trộn ra hai bản theo thứ tự "Âu Thị Bích", "Trần Thị Hằng"

#### Scenario: Nhập danh sách mới
- **GIVEN** người dùng chưa có tệp danh sách
- **WHEN** người dùng chọn "Nhập danh sách mới…", gõ "Nguyễn Thị Hoà" vào cột HoTen và bấm "Xong"
- **THEN** danh sách có một người nhận "Nguyễn Thị Hoà" và chèn trường HoTen được

#### Scenario: Dòng chào
- **GIVEN** danh sách có cột HoTen
- **WHEN** người dùng chọn "Dòng chào…" với lời chào "Kính gửi", danh xưng "Ông/Bà", tên lấy từ HoTen, dấu ","
- **THEN** mẫu có dòng "Kính gửi Ông/Bà «HoTen»," tại con trỏ
- **AND** khi trộn, dòng đó thành "Kính gửi Ông/Bà Trần Thị Hằng,"

#### Scenario: Duyệt và tìm bản xem trước
- **GIVEN** đang xem kết quả với danh sách ba người
- **WHEN** người dùng bấm "Bản cuối", rồi tìm "duc" trong "Tìm người nhận"
- **THEN** bản xem trước là người cuối, rồi là "Lê Văn Đức" (tìm không phân biệt dấu, hoa thường)

#### Scenario: Kiểm tra lỗi trước khi trộn
- **GIVEN** mẫu có trường ChucVu mà danh sách không có, và một dòng có SoTien trống
- **WHEN** người dùng bấm "Kiểm tra lỗi"
- **THEN** hệ thống báo trường ChucVu không có cột và số dòng có số tiền trống
- **AND** mẫu không đổi, chưa có tài liệu nào được tạo

#### Scenario: Lưu mỗi người một tệp
- **GIVEN** mẫu "giấy mời.docx" và danh sách ba người, đã bỏ chọn "Lê Văn Đức"
- **WHEN** người dùng chọn "Mỗi người một tệp", đặt tên theo cột HoTen và bấm "Lưu"
- **THEN** thư mục đã chọn có hai tệp .docx tên "Trần Thị Hằng.docx" và "Âu Thị Bích.docx", mỗi tệp là bản của đúng người đó
- **AND** tên trùng nhau được thêm số "(2)", ký tự không hợp lệ trong tên tệp được bỏ
### Requirement: Mở và lưu các định dạng khác (WRD-F10.5)
Hệ thống SHALL mở tệp .doc, .odt, .rtf, .html, .md, .txt và PDF có chữ, SHALL lưu được sang .odt, .rtf, .html, .md, .txt và PDF, SHALL giữ nguyên tệp gốc khi định dạng của nó không ghi lại được, và SHALL đăng ký với Windows và macOS là ứng dụng mở được các loại tệp này cùng .docx; trước khi lưu sang định dạng không chứa được một số nội dung, hệ thống SHALL nêu rõ nội dung sẽ mất; tệp văn bản thuần SHALL được đọc đúng tiếng Việt với UTF-8 (có hoặc không BOM) và UTF-16.

#### Scenario: Mở tệp .doc cũ
- **GIVEN** tệp .doc tạo bằng Word 2003, chứa bảng và chữ tiếng Việt Unicode
- **WHEN** người dùng mở tệp, sửa một đoạn và chọn Lưu
- **THEN** nội dung và bảng hiển thị đầy đủ, chữ có dấu đúng
- **AND** vì VietWord không ghi định dạng .doc, hệ thống đề xuất lưu thành .docx cùng tên và giữ nguyên tệp .doc gốc

#### Scenario: Mở PDF để sửa chữ
- **GIVEN** tệp "Đề cương.pdf" có 2 trang chữ tiếng Việt, một danh sách và số trang ở chân trang
- **WHEN** người dùng mở tệp
- **THEN** chữ hiện thành đoạn văn sửa được, dấu đúng, không lẫn số trang vào bài
- **AND** VietWord nói rõ phần không lấy được, ví dụ ảnh và khung bảng
- **AND** "Lưu" đề xuất một tệp .docx cùng tên, tệp PDF giữ nguyên

#### Scenario: PDF là ảnh quét
- **GIVEN** tệp PDF chỉ có ảnh chụp trang giấy
- **WHEN** người dùng mở tệp
- **THEN** VietWord báo PDF là ảnh quét, không có chữ để sửa
- **AND** tài liệu đang mở không đổi

#### Scenario: Lưu thành PDF
- **GIVEN** "Báo cáo.docx" đang mở
- **WHEN** người dùng chọn Lưu thành… với tên "Bản gửi thầy.pdf"
- **THEN** VietWord ghi một tệp PDF
- **AND** tài liệu đang mở vẫn là "Báo cáo.docx", lần Lưu sau ghi vào tệp .docx đó

#### Scenario: Lưu sang Markdown làm mất bình luận
- **GIVEN** tài liệu có 3 bình luận và một số thay đổi được theo dõi
- **WHEN** người dùng chọn lưu thành .md
- **THEN** hộp thoại liệt kê "Bình luận (3)" và "Thay đổi được theo dõi" là nội dung sẽ không được lưu
- **AND** tài liệu đang mở trong VietWord vẫn giữ nguyên bình luận và thay đổi được theo dõi

#### Scenario: Tệp văn bản UTF-8 không BOM
- **GIVEN** tệp .txt mã hóa UTF-8 không có BOM chứa "Hướng dẫn sử dụng phần mềm"
- **WHEN** người dùng mở tệp
- **THEN** tài liệu hiển thị đúng "Hướng dẫn sử dụng phần mềm", không có ký tự lạ

#### Scenario: Bấm đúp tệp có tên tiếng Việt
- **GIVEN** người dùng đã chọn VietWord làm ứng dụng mặc định cho .docx
- **WHEN** người dùng bấm đúp tệp "Báo cáo nhóm 3.docx" trong File Explorer trên Windows hoặc Finder trên macOS
- **THEN** tệp mở trong VietWord
- **AND** tiêu đề cửa sổ và danh sách tệp gần đây hiển thị đúng "Báo cáo nhóm 3.docx"

### Requirement: Xuất PDF/A để lưu trữ (WRD-F10.4)
Hệ thống SHALL có tùy chọn xuất PDF/A-2b; tệp xuất SHALL đạt kiểm tra PDF/A-2b của một công cụ kiểm định độc lập, nhúng mọi phông đã dùng và giữ chữ tiếng Việt chọn và tìm được; khi tài liệu hoặc tùy chọn xuất không tương thích với PDF/A (mã hóa tệp, phông cấm nhúng), hệ thống SHALL báo trước khi xuất và nêu cách xử lý.

#### Scenario: Công văn xuất PDF/A
- **GIVEN** công văn tiếng Việt 3 trang
- **WHEN** người dùng xuất PDF với tùy chọn PDF/A-2b
- **THEN** công cụ kiểm định veraPDF báo tệp hợp lệ PDF/A-2b
- **AND** tìm "Cộng hòa xã hội chủ nghĩa" trong một trình đọc PDF khác ra kết quả

#### Scenario: Chọn đồng thời mật khẩu và PDF/A
- **GIVEN** hộp thoại xuất PDF đang bật tùy chọn đặt mật khẩu mở tệp
- **WHEN** người dùng chọn thêm PDF/A-2b
- **THEN** hệ thống báo PDF/A không cho phép mã hóa và yêu cầu chọn một trong hai

#### Scenario: Phông cấm nhúng
- **GIVEN** tài liệu dùng một phông mà giấy phép phông cấm nhúng vào tệp
- **WHEN** người dùng xuất PDF/A-2b
- **THEN** hệ thống nêu tên phông đó và đề xuất thay bằng phông khác trước khi xuất
- **AND** không tạo ra tệp PDF/A thiếu phông

### Requirement: Thư viện mẫu văn bản thông dụng (WRD-F9.3)
Màn hình Tệp › Mới SHALL có thư viện mẫu tiếng Việt chia theo nhóm (Học tập, Hành chính, Đơn từ, Thư, Việc làm), tối thiểu gồm báo cáo môn học, đơn xin nghỉ học, đơn xin việc, thư xin việc, sơ yếu lý lịch, thư cảm ơn, biên bản họp, có ô tìm kiếm không phân biệt dấu và dùng được khi không có mạng; người dùng SHALL lưu tài liệu của mình thành mẫu (.dotx) và thấy mẫu đó ở mục "Mẫu của tôi".

#### Scenario: Tạo đơn xin nghỉ học
- **GIVEN** người dùng ở màn hình Tệp › Mới
- **WHEN** người dùng gõ "don nghi hoc" vào ô tìm kiếm
- **THEN** mẫu "Đơn xin nghỉ học" xuất hiện trong kết quả
- **WHEN** người dùng chọn mẫu đó
- **THEN** tài liệu mới có quốc hiệu, tiêu ngữ và các chỗ cần điền (họ tên, lớp, lý do, thời gian nghỉ) được đánh dấu
- **AND** tệp mẫu gốc không bị thay đổi

#### Scenario: Lưu mẫu riêng
- **GIVEN** người dùng đã định dạng xong "Biên bản họp nhóm"
- **WHEN** người dùng chọn Lưu thành mẫu
- **THEN** mẫu xuất hiện ở mục "Mẫu của tôi"
- **AND** tài liệu tạo từ mẫu này được lưu thành tệp .docx mới, không ghi đè lên mẫu

#### Scenario: Không có mạng
- **GIVEN** máy không có kết nối mạng
- **WHEN** người dùng mở Tệp › Mới và chọn mẫu "Thư xin việc"
- **THEN** tài liệu mới được tạo bình thường từ mẫu đóng gói cùng ứng dụng

## MODIFIED Requirements

### Requirement: Trường đọc số thành chữ trong trộn thư (WRD-F8.2)
Hệ thống SHALL cho phép định dạng một trường trộn thư dạng số thành chữ tiếng Việt, dùng chung quy tắc đọc số của `platform-vietnamese-text`, SHALL cho chọn cách đọc miền Bắc (linh, nghìn) hoặc miền Nam (lẻ, ngàn), và tài liệu trộn thư dùng trường này SHALL mở và trộn được bằng Microsoft Word mà không báo lỗi trường.

#### Scenario: Giấy báo học phí
- **GIVEN** nguồn dữ liệu có cột SoTien với giá trị 12500000
- **WHEN** người dùng trộn thư với trường SoTien định dạng "bằng chữ, đơn vị đồng"
- **THEN** văn bản kết quả có "Mười hai triệu năm trăm nghìn đồng"

#### Scenario: Ô trống
- **GIVEN** một dòng dữ liệu có SoTien trống
- **WHEN** trộn thư
- **THEN** trường hiển thị trống và báo cáo trộn thư liệt kê dòng đó

#### Scenario: Cách đọc miền Nam
- **GIVEN** nguồn dữ liệu có SoTien với giá trị 105000 và người dùng chọn cách đọc miền Nam
- **WHEN** trộn thư với trường SoTien định dạng "bằng chữ, đơn vị đồng"
- **THEN** văn bản kết quả có "Một trăm lẻ năm ngàn đồng"

#### Scenario: Mở mẫu trộn bằng Word
- **GIVEN** mẫu giấy báo học phí có trường số tiền bằng chữ, tạo bằng VietWord
- **WHEN** mẫu được mở bằng Microsoft Word và người dùng trộn thư trong Word
- **THEN** Word không hiện thông báo lỗi trường nào
- **AND** trường số tiền bằng chữ để trống trong kết quả của Word, các trường khác trộn bình thường
