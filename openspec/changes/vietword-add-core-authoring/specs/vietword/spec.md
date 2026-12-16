## ADDED Requirements

### Requirement: Định dạng ký tự (WRD-F1.1)
Hệ thống SHALL cho người dùng đặt phông chữ, cỡ chữ, đậm, nghiêng, gạch chân, gạch ngang, chỉ số trên, chỉ số dưới, màu chữ và màu tô sáng cho vùng chọn, SHALL có lệnh sao chép định dạng từ vùng này sang vùng khác, và định dạng đã đặt SHALL giữ nguyên khi lưu .docx rồi mở bằng Microsoft Word.

#### Scenario: Định dạng chữ tiếng Việt có dấu
- **GIVEN** đoạn văn "Trường Đại học FPT, Khoa Công nghệ thông tin"
- **WHEN** người dùng bôi đen cả đoạn, chọn phông Times New Roman cỡ 14, Đậm và màu xanh dương
- **THEN** mọi chữ có dấu ("ờ", "ạ", "ệ", "ô") hiển thị đủ dấu, không chồng dấu, cùng phông và cỡ
- **AND** sau khi lưu .docx và mở bằng Microsoft Word, đoạn có phông Times New Roman cỡ 14, đậm, màu xanh dương

#### Scenario: Sao chép định dạng
- **GIVEN** cụm "Mục tiêu đề tài" được định dạng đậm, nghiêng, màu đỏ
- **WHEN** người dùng sao chép định dạng từ cụm đó sang cụm "Phạm vi nghiên cứu"
- **THEN** "Phạm vi nghiên cứu" có cùng đậm, nghiêng, màu đỏ
- **AND** nội dung chữ của "Phạm vi nghiên cứu" không đổi

#### Scenario: Phông không đủ dấu tiếng Việt
- **GIVEN** người dùng chọn một phông không có glyph cho "ợ" và "ữ"
- **WHEN** người dùng gõ "Lợi ích của dữ liệu"
- **THEN** các chữ thiếu glyph được vẽ bằng phông dự phòng đủ dấu, không hiện ô vuông và không tách dấu khỏi chữ
- **AND** ô chọn phông hiển thị cảnh báo "Phông này thiếu một số chữ tiếng Việt"

### Requirement: Định dạng đoạn (WRD-F1.2)
Hệ thống SHALL cho người dùng đặt căn lề (trái, phải, giữa, đều hai bên), thụt lề trái và phải, thụt dòng đầu, giãn dòng (đơn, 1,5, kép, bội số, chính xác theo pt), khoảng cách trước và sau đoạn, điểm dừng tab, viền, màu nền, tùy chọn "giữ với đoạn sau" và "giữ các dòng cùng nhau"; đoạn tiếng Việt căn đều hai bên SHALL chỉ giãn khoảng trắng, không ngắt âm tiết bằng gạch nối.

#### Scenario: Đoạn văn báo cáo theo mẫu
- **GIVEN** một đoạn văn tiếng Việt dài 5 dòng
- **WHEN** người dùng đặt căn đều hai bên, thụt dòng đầu 1 cm, giãn dòng 1,5 và cách sau 6 pt
- **THEN** đoạn hiển thị đúng các giá trị đó và không âm tiết nào bị ngắt bằng gạch nối ở cuối dòng
- **AND** khi mở .docx đã lưu bằng Microsoft Word, hộp thoại định dạng đoạn hiển thị cùng các giá trị

#### Scenario: Tiêu đề không bị tách khỏi đoạn sau
- **GIVEN** đề mục "2.3. Kết quả thực nghiệm" có tùy chọn "giữ với đoạn sau" và rơi vào dòng cuối cùng của trang
- **WHEN** trang được dàn lại
- **THEN** đề mục được đẩy sang đầu trang kế tiếp cùng đoạn văn theo sau

#### Scenario: Giá trị không hợp lệ
- **GIVEN** hộp thoại định dạng đoạn đang mở
- **WHEN** người dùng nhập giãn dòng "-2" hoặc thụt lề trái lớn hơn bề rộng vùng in
- **THEN** hệ thống không áp dụng giá trị đó
- **AND** hiển thị lỗi tiếng Việt nêu khoảng giá trị cho phép

### Requirement: Danh sách và đánh số chương (WRD-F1.3)
Hệ thống SHALL hỗ trợ danh sách gạch đầu dòng, danh sách đánh số và danh sách đa cấp tới 9 cấp, SHALL cho gắn các cấp với kiểu Tiêu đề 1–3 để đánh số chương dạng "Chương 1", "1.1", "1.1.1", SHALL đánh số lại khi thêm, xóa hoặc di chuyển mục, và cấp con SHALL bắt đầu lại từ 1 khi sang chương mới.

#### Scenario: Đánh số chương báo cáo
- **GIVEN** báo cáo dùng danh sách đa cấp gắn với Tiêu đề 1–3, có 2 chương, Chương 1 có mục 1.1 và 1.2
- **WHEN** người dùng thêm một đoạn Tiêu đề 2 ngay dưới "Chương 2"
- **THEN** đoạn mới được đánh số "2.1", không phải "1.3"

#### Scenario: Chương số La Mã, mục số Ả Rập
- **GIVEN** danh sách đa cấp có cấp 1 dạng "CHƯƠNG I" và cấp 2 dạng số Ả Rập kiểu pháp lý
- **WHEN** người dùng xem mục đầu tiên của Chương I
- **THEN** mục hiển thị "1.1", không hiển thị "I.1"
- **AND** khi mở .docx bằng Microsoft Word, số hiển thị giống hệt

#### Scenario: Di chuyển mục
- **GIVEN** danh sách đánh số "1. Khảo sát", "2. Thiết kế", "3. Triển khai"
- **WHEN** người dùng di chuyển "Triển khai" lên đầu danh sách
- **THEN** danh sách thành "1. Triển khai", "2. Khảo sát", "3. Thiết kế"

### Requirement: Tìm và thay thế không phân biệt dấu (WRD-F1.4)
Hệ thống SHALL tìm và thay thế trong tài liệu, mặc định không phân biệt dấu và hoa thường (PLT-NFR-VI-03), có tùy chọn "Phân biệt dấu", "Phân biệt hoa thường", "Chỉ tìm cả từ" và biểu thức chính quy; thay thế SHALL ghi vào văn bản gốc và hoàn tác được bằng một lần Hoàn tác; với tài liệu 300 trang, kết quả đầu tiên SHALL hiện trong ≤ 1 giây trên máy chuẩn.

#### Scenario: Tìm không dấu
- **GIVEN** tài liệu chứa "Nguyễn Văn An", "đường Láng" và "dương lịch"
- **WHEN** người dùng tìm "nguyen" rồi tìm "duong"
- **THEN** "nguyen" khớp "Nguyễn"
- **AND** "duong" khớp cả "đường" và "dương"
- **WHEN** người dùng bật "Phân biệt dấu" và tìm "đường"
- **THEN** chỉ "đường" được tìm thấy, "dương" không khớp

#### Scenario: Thay thế tất cả rồi hoàn tác
- **GIVEN** tài liệu có 12 chỗ chứa "sinh vien"
- **WHEN** người dùng thay tất cả "sinh vien" bằng "sinh viên"
- **THEN** cả 12 chỗ được thay và hệ thống thông báo "Đã thay 12 chỗ"
- **AND** một lần Hoàn tác đưa cả 12 chỗ về như cũ

#### Scenario: Chữ dựng sẵn và chữ tổ hợp
- **GIVEN** một đoạn dán từ PDF chứa "Việt" ở dạng tổ hợp (NFD) và một đoạn gõ bằng Unikey chứa "Việt" ở dạng dựng sẵn (NFC)
- **WHEN** người dùng bật "Phân biệt dấu" và tìm "Việt"
- **THEN** cả hai chỗ đều được tìm thấy
- **AND** chữ trong đoạn dán từ PDF không bị đổi dạng Unicode khi chỉ tìm

#### Scenario: Tài liệu dài
- **GIVEN** tài liệu 300 trang đang mở trên máy chuẩn
- **WHEN** người dùng tìm "nguyen"
- **THEN** kết quả đầu tiên được tô sáng trong ≤ 1 giây
- **AND** người dùng vẫn gõ được trong khi hệ thống đếm tổng số kết quả

### Requirement: Đếm từ (WRD-F5.6)
Hệ thống SHALL đếm số trang, số từ, số ký tự (có và không có khoảng trắng) và số đoạn cho cả tài liệu hoặc vùng chọn; "Số từ" SHALL tính theo khoảng trắng như Microsoft Word (với tiếng Việt, mỗi âm tiết là một từ) để khớp với số giảng viên đối chiếu, và hộp thoại SHALL hiển thị thêm dòng "Số từ (ước lượng theo tách từ)" có nhãn riêng (PLT-NFR-VI-10).

#### Scenario: Đếm câu tiếng Việt
- **GIVEN** vùng chọn "Sinh viên thực hiện đồ án tốt nghiệp"
- **WHEN** người dùng mở hộp thoại Đếm từ
- **THEN** "Số từ" là 8
- **AND** dòng "Số từ (ước lượng theo tách từ)" hiển thị riêng, không thay cho "Số từ"

#### Scenario: Khớp với Word
- **GIVEN** 10 tài liệu trong corpus đã được người vận hành Word ghi lại số từ
- **WHEN** mở từng tài liệu bằng VietWord và xem Đếm từ
- **THEN** "Số từ" trùng với số Word ghi lại ở cả 10 tài liệu
- **AND** trường NUMWORDS trong tài liệu cho cùng giá trị

#### Scenario: Tài liệu trống
- **GIVEN** tài liệu mới chưa có chữ
- **WHEN** người dùng mở hộp thoại Đếm từ
- **THEN** mọi số đếm là 0 và số trang là 1

### Requirement: Bộ kiểu tiếng Việt tương thích Word (WRD-F2.1)
Hệ thống SHALL cung cấp bộ kiểu mặc định có tên hiển thị tiếng Việt (Tiêu đề 1–4, Nội dung, Chú thích hình, Trích dẫn), SHALL lưu các kiểu dựng sẵn dưới tên chuẩn của Word để Word và mục lục nhận đúng cấp đề mục, SHALL cho tạo, sửa và cập nhật kiểu theo vùng chọn; sửa một kiểu SHALL cập nhật mọi đoạn dùng kiểu đó.

#### Scenario: Mở bằng Word giao diện tiếng Anh
- **GIVEN** báo cáo có các đoạn dùng kiểu "Tiêu đề 1" và "Tiêu đề 2" trong VietWord
- **WHEN** tệp .docx được mở bằng Microsoft Word giao diện tiếng Anh
- **THEN** các đoạn đó dùng kiểu "Heading 1" và "Heading 2"
- **AND** mục lục cập nhật trong Word liệt kê đúng các đoạn đó

#### Scenario: Sửa kiểu áp dụng toàn tài liệu
- **GIVEN** 25 đoạn dùng kiểu "Nội dung" cỡ 13, trong đó 1 đoạn có định dạng trực tiếp cỡ 12
- **WHEN** người dùng sửa kiểu "Nội dung" sang cỡ 14
- **THEN** 24 đoạn hiển thị cỡ 14
- **AND** đoạn có định dạng trực tiếp giữ cỡ 12

#### Scenario: Kiểu tự đặt từ tài liệu khác
- **GIVEN** tệp .docx tạo bằng Microsoft Word có kiểu tự đặt "Đề mục khoa"
- **WHEN** người dùng mở, sửa một đoạn khác và lưu bằng VietWord
- **THEN** kiểu "Đề mục khoa" vẫn còn với tên và định dạng như cũ

### Requirement: Chú thích hình, bảng và danh mục hình, bảng (WRD-F2.3)
Hệ thống SHALL chèn chú thích tự đánh số cho hình, bảng, biểu đồ và công thức với nhãn tiếng Việt ("Hình", "Bảng", "Biểu đồ", "Công thức"), có tùy chọn kèm số chương ("Hình 2.3"), SHALL đánh số lại khi thêm, xóa hoặc di chuyển đối tượng, và SHALL tạo danh mục hình, danh mục bảng có số trang, cập nhật bằng một lệnh.

#### Scenario: Chú thích kèm số chương
- **GIVEN** Chương 2 đã có "Hình 2.1" và "Hình 2.2", Chương 3 có "Hình 3.1"
- **WHEN** người dùng chèn một hình mới giữa hai hình của Chương 2 và thêm chú thích
- **THEN** hình mới là "Hình 2.2" và hình cũ thứ hai thành "Hình 2.3"
- **AND** hình đầu tiên của Chương 3 vẫn là "Hình 3.1"

#### Scenario: Danh mục bảng
- **GIVEN** báo cáo có 10 bảng có chú thích
- **WHEN** người dùng chèn Danh mục bảng
- **THEN** danh mục có 10 dòng dạng "Bảng x.y. <tên bảng>" kèm số trang đúng

#### Scenario: Nhãn giữ nguyên ở máy khác
- **GIVEN** tài liệu có chú thích "Hình 1.1. Sơ đồ hệ thống" tạo bằng VietWord
- **WHEN** tệp được mở bằng Microsoft Word giao diện tiếng Anh và người dùng cập nhật mọi trường
- **THEN** chú thích vẫn là "Hình 1.1. Sơ đồ hệ thống", không đổi thành "Figure 1.1"

### Requirement: Ngăn điều hướng theo đề mục (WRD-F2.4)
Hệ thống SHALL hiển thị ngăn điều hướng liệt kê đề mục theo cấp, SHALL chuyển tới đề mục khi người dùng bấm, và SHALL cho kéo thả một đề mục để di chuyển cả phần nội dung bên dưới nó; sau khi kéo thả, số chương, chú thích và tham chiếu chéo SHALL được đánh số lại và thao tác SHALL hoàn tác được bằng một lần Hoàn tác.

#### Scenario: Đổi thứ tự chương
- **GIVEN** báo cáo có "Chương 2. Cơ sở lý thuyết" và "Chương 3. Phân tích yêu cầu"
- **WHEN** người dùng kéo "Chương 3" lên trên "Chương 2" trong ngăn điều hướng
- **THEN** toàn bộ nội dung chương được di chuyển cùng đề mục
- **AND** hai chương được đánh số lại thành "Chương 2. Phân tích yêu cầu" và "Chương 3. Cơ sở lý thuyết"
- **AND** một lần Hoàn tác đưa tài liệu về thứ tự cũ

#### Scenario: Tài liệu không có đề mục
- **GIVEN** tài liệu không có đoạn nào dùng kiểu Tiêu đề
- **WHEN** người dùng mở ngăn điều hướng
- **THEN** ngăn hiển thị "Tài liệu chưa có đề mục. Áp dụng kiểu Tiêu đề để điều hướng nhanh"

### Requirement: Bảng (WRD-F3.1)
Hệ thống SHALL cho chèn bảng, thêm và xóa hàng, cột, gộp và tách ô, chỉnh độ rộng, áp kiểu bảng, lặp hàng tiêu đề ở đầu mỗi trang khi bảng trải qua nhiều trang, và sắp xếp hàng theo thứ tự chữ cái tiếng Việt (PLT-NFR-VI-04); bảng có ô gộp SHALL giữ nguyên cấu trúc khi lưu .docx rồi mở bằng Microsoft Word.

#### Scenario: Bảng qua trang lặp hàng tiêu đề
- **GIVEN** bảng 60 hàng có hàng tiêu đề "STT | Họ và tên | Điểm" được đánh dấu lặp lại
- **WHEN** bảng trải qua 3 trang
- **THEN** hàng tiêu đề hiển thị ở đầu phần bảng trên cả 3 trang

#### Scenario: Sắp xếp họ tên tiếng Việt
- **GIVEN** cột "Họ và tên" có "Đặng Văn Bình", "Dương Thị Hoa", "Ân Văn Tú", "An Thị Mai"
- **WHEN** người dùng sắp xếp bảng theo cột này tăng dần
- **THEN** thứ tự là "An Thị Mai", "Ân Văn Tú", "Dương Thị Hoa", "Đặng Văn Bình"

#### Scenario: Ô gộp khứ hồi với Word
- **GIVEN** bảng có một ô gộp 2 hàng × 3 cột ở góc trên bên trái
- **WHEN** người dùng lưu .docx và mở bằng Microsoft Word
- **THEN** Word hiển thị đúng một ô gộp 2 × 3
- **AND** số hàng và số cột của bảng không đổi

### Requirement: Hình ảnh (WRD-F3.2)
Hệ thống SHALL cho chèn ảnh tối thiểu PNG và JPEG từ tệp hoặc bộ nhớ tạm, cắt, xoay, đổi kích thước giữ tỷ lệ, đặt kiểu bao chữ (cùng dòng, vuông, sát, trên và dưới, sau chữ, trước chữ), thêm văn bản thay thế và nén ảnh; ảnh liên kết tới địa chỉ Internet SHALL không được tự tải khi mở tài liệu (WRD-SEC-02).

#### Scenario: Ảnh bao chữ vuông
- **GIVEN** một đoạn văn dài và một ảnh sơ đồ
- **WHEN** người dùng chọn bao chữ "Vuông" và kéo ảnh sang lề phải
- **THEN** chữ chảy quanh ảnh ở phía bên trái
- **AND** sau khi lưu và mở bằng Microsoft Word, ảnh nằm ở cùng trang với cùng kiểu bao chữ

#### Scenario: Nén ảnh trước khi nộp
- **GIVEN** tài liệu có 20 ảnh chụp bằng điện thoại
- **WHEN** người dùng chọn Nén ảnh với độ phân giải 150 ppi và lưu
- **THEN** dung lượng tệp nhỏ hơn trước khi nén
- **AND** mọi ảnh vẫn ở đúng vị trí và kích thước hiển thị

#### Scenario: Ảnh liên kết từ Internet
- **GIVEN** tệp .docx có trường INCLUDEPICTURE trỏ tới một địa chỉ http bên ngoài
- **WHEN** người dùng mở tệp
- **THEN** hệ thống không gửi yêu cầu mạng nào tới địa chỉ đó
- **AND** thanh thông báo cho biết "Tài liệu có ảnh liên kết từ Internet" kèm nút "Tải ảnh" để người dùng tự quyết định

### Requirement: Hình khối và hộp văn bản (WRD-F3.3)
Hệ thống SHALL cho vẽ hình khối cơ bản (đường thẳng, mũi tên, hình chữ nhật, elip, khối lưu đồ), hộp văn bản gõ được tiếng Việt, nhóm và căn các đối tượng; hình khối và hộp văn bản SHALL giữ vị trí, kích thước và chữ bên trong khi lưu .docx rồi mở bằng Microsoft Word.

#### Scenario: Sơ đồ đơn giản
- **GIVEN** người dùng vẽ 3 hình chữ nhật nối nhau bằng 2 mũi tên và gõ "Thu thập", "Xử lý", "Báo cáo" vào từng hình
- **WHEN** người dùng nhóm 5 đối tượng và di chuyển nhóm
- **THEN** cả 5 đối tượng di chuyển cùng nhau
- **AND** chữ tiếng Việt trong các hình hiển thị đủ dấu

#### Scenario: Gõ tiếng Việt trong hộp văn bản
- **GIVEN** con trỏ đang ở trong một hộp văn bản
- **WHEN** người dùng gõ "Người thực hiện" bằng Unikey kiểu Telex trên Windows và bằng bộ gõ tiếng Việt có sẵn của macOS
- **THEN** hộp văn bản chứa đúng "Người thực hiện", không lặp và không mất ký tự (PLT-NFR-VI-01)

#### Scenario: SmartArt tạo bằng Word
- **GIVEN** tệp .docx có SmartArt tạo bằng Microsoft Word
- **WHEN** người dùng mở tệp, sửa một đoạn văn khác và lưu
- **THEN** SmartArt vẫn hiển thị như cũ khi mở tệp bằng Microsoft Word
- **AND** khi người dùng chọn SmartArt trong VietWord, hệ thống thông báo đối tượng này chưa sửa được trong VietWord

### Requirement: Khổ giấy, hướng giấy và lề (WRD-F4.1)
Tài liệu mới SHALL mặc định khổ A4 hướng dọc; hệ thống SHALL cho đổi khổ giấy (A3, A4, A5, Letter, tùy chỉnh), hướng giấy và lề trên, dưới, trái, phải theo cm hoặc mm, áp dụng cho cả tài liệu hoặc từ vị trí con trỏ trở đi, và SHALL từ chối lề làm vùng in nhỏ hơn hoặc bằng 0.

#### Scenario: Tài liệu mới
- **WHEN** người dùng tạo một tài liệu trống mới
- **THEN** khổ giấy là A4 (210 × 297 mm), hướng dọc

#### Scenario: Một trang ngang giữa tài liệu dọc
- **GIVEN** báo cáo hướng dọc có một bảng rộng ở trang 15
- **WHEN** người dùng chọn bảng đó và đặt hướng ngang cho "Văn bản đã chọn"
- **THEN** chỉ trang chứa bảng chuyển sang hướng ngang, các trang trước và sau vẫn dọc
- **AND** số trang vẫn liên tục

#### Scenario: Lề không hợp lệ
- **WHEN** người dùng đặt lề trái 120 mm và lề phải 100 mm trên khổ A4
- **THEN** hệ thống không áp dụng và báo tổng lề lớn hơn bề rộng trang, kèm giá trị lớn nhất được phép

### Requirement: Ngắt trang và ngắt phần (WRD-F4.2)
Hệ thống SHALL cho chèn ngắt trang, ngắt cột và ngắt phần (trang tiếp theo, liên tục, trang chẵn, trang lẻ); mỗi phần SHALL có khổ giấy, hướng, lề, số cột, đầu trang, chân trang và kiểu số trang riêng; dấu ngắt SHALL hiện ra khi bật chế độ hiện ký tự định dạng và xóa được như một ký tự.

#### Scenario: Chương mới bắt đầu ở trang mới
- **GIVEN** cuối Chương 1 nằm giữa trang 12
- **WHEN** người dùng chèn ngắt phần "trang tiếp theo" ngay trước "Chương 2"
- **THEN** "Chương 2" bắt đầu ở đầu trang 13

#### Scenario: Xóa ngắt phần
- **GIVEN** phần 2 hướng ngang và phần 3 hướng dọc, ngăn cách bằng một ngắt phần
- **WHEN** người dùng xóa dấu ngắt phần đó
- **THEN** hai phần nhập làm một và nhận định dạng trang của phần phía sau, giống cách Microsoft Word xử lý
- **AND** một lần Hoàn tác khôi phục ngắt phần và hướng giấy của từng phần

### Requirement: Đầu trang và chân trang (WRD-F4.3)
Hệ thống SHALL cho soạn đầu trang, chân trang chứa chữ, ảnh, bảng và trường (số trang, tổng số trang, tên chương), SHALL hỗ trợ trang đầu khác, trang chẵn lẻ khác và "Liên kết với phần trước" cho từng phần; tắt liên kết ở một phần SHALL không làm thay đổi đầu trang, chân trang của phần khác.

#### Scenario: Tên chương ở đầu trang
- **GIVEN** báo cáo có 3 chương dùng kiểu Tiêu đề 1 và đầu trang chứa trường tên chương
- **WHEN** người dùng xem một trang thuộc "Chương 2. Phân tích yêu cầu"
- **THEN** đầu trang của trang đó hiển thị "Chương 2. Phân tích yêu cầu"

#### Scenario: Tắt liên kết với phần trước
- **GIVEN** chân trang của phần 2 và phần 3 đang liên kết với nhau
- **WHEN** người dùng tắt "Liên kết với phần trước" ở phần 3 rồi sửa chân trang phần 3
- **THEN** chân trang phần 2 giữ nguyên
- **AND** sau khi lưu và mở lại, liên kết ở phần 3 vẫn tắt

#### Scenario: Số trang văn bản hành chính ở đầu trang
- **GIVEN** văn bản 2 trang tạo từ mẫu hành chính theo NĐ 30/2020
- **WHEN** người dùng xem trang 1 và trang 2
- **THEN** trang 1 không có số trang
- **AND** trang 2 có số "2" căn giữa trong đầu trang

### Requirement: Chính tả tiếng Anh (WRD-F5.2)
Trong đoạn có ngôn ngữ tiếng Anh, hệ thống SHALL gạch chân từ sai chính tả, SHALL đưa gợi ý sửa, SHALL cho "Bỏ qua", "Bỏ qua tất cả" (trong tài liệu đang mở) và "Thêm vào từ điển", và SHALL hoạt động khi không có mạng.

#### Scenario: Lỗi gõ trong đoạn tiếng Anh
- **GIVEN** đoạn tóm tắt tiếng Anh có "This reserch proposes a framwork"
- **WHEN** kiểm tra chính tả chạy
- **THEN** "reserch" và "framwork" được gạch chân
- **AND** gợi ý đầu tiên lần lượt là "research" và "framework"

#### Scenario: Bỏ qua tất cả
- **GIVEN** tên phương pháp "BERTopic" xuất hiện 6 lần trong các đoạn tiếng Anh của tài liệu
- **WHEN** người dùng chọn "Bỏ qua tất cả" tại một chỗ
- **THEN** cả 6 chỗ không còn bị gạch chân trong tài liệu này
- **AND** "BERTopic" vẫn bị gạch chân ở tài liệu khác nếu chưa được thêm vào từ điển

#### Scenario: Không có mạng
- **GIVEN** máy không có kết nối mạng
- **WHEN** người dùng gõ "reserch" trong một đoạn tiếng Anh
- **THEN** từ vẫn được gạch chân và có gợi ý

### Requirement: Tham chiếu chéo (WRD-F7.3)
Hệ thống SHALL cho chèn tham chiếu chéo tới chú thích hình, bảng, công thức, đề mục, chú thích cuối trang và dấu trang, hiển thị theo lựa chọn (nhãn và số, chỉ số, nội dung đề mục, số trang); tham chiếu SHALL cập nhật khi đối tượng đích được đánh số lại, và Ctrl + bấm vào tham chiếu SHALL chuyển tới đối tượng đích.

#### Scenario: Cập nhật sau khi chèn hình phía trước
- **GIVEN** đoạn văn có "xem Hình 2.3", trong đó "Hình 2.3" là tham chiếu chéo tới chú thích Hình 2.3
- **WHEN** người dùng chèn một hình có chú thích ở trước Hình 2.3 và cập nhật trường
- **THEN** đoạn văn hiển thị "xem Hình 2.4"

#### Scenario: Đối tượng đích bị xóa
- **GIVEN** đoạn văn có tham chiếu chéo tới "Bảng 3.1"
- **WHEN** người dùng xóa Bảng 3.1 cùng chú thích và cập nhật trường
- **THEN** tham chiếu hiển thị "Lỗi! Không tìm thấy nguồn tham chiếu." thay vì giữ số cũ

#### Scenario: Khứ hồi với Word
- **GIVEN** tài liệu có 5 tham chiếu chéo tạo bằng VietWord
- **WHEN** tệp được mở bằng Microsoft Word và người dùng cập nhật mọi trường
- **THEN** cả 5 tham chiếu vẫn trỏ đúng đối tượng và hiển thị cùng nội dung

## MODIFIED Requirements

### Requirement: Mục lục tự động (WRD-F2.2)
Hệ thống SHALL tạo mục lục từ các đoạn dùng kiểu Tiêu đề, có số trang, dấu chấm dẫn và liên kết tới đề mục, SHALL cập nhật mục lục bằng một lệnh, và sau khi cập nhật, số trang trong mục lục SHALL đúng với trang thực của từng đề mục, kể cả khi chính mục lục dài thêm làm các trang sau bị đẩy đi.

#### Scenario: Thêm chương mới
- **GIVEN** báo cáo có mục lục với 3 chương
- **WHEN** người dùng thêm "Chương 4" dùng kiểu Tiêu đề 1 và chọn Cập nhật mục lục
- **THEN** mục lục có 4 chương với số trang đúng

#### Scenario: Tài liệu chưa có tiêu đề
- **GIVEN** tài liệu không có đoạn nào dùng kiểu Tiêu đề
- **WHEN** người dùng chèn mục lục
- **THEN** hệ thống chèn mục lục trống kèm hướng dẫn "Áp dụng kiểu Tiêu đề 1–3 cho các đề mục để tạo mục lục"

#### Scenario: Mục lục làm tăng số trang
- **GIVEN** báo cáo 40 trang có mục lục đang chiếm 1 trang
- **WHEN** người dùng thêm 30 đề mục mới khiến mục lục cần 2 trang và chọn Cập nhật mục lục
- **THEN** mọi số trang trong mục lục khớp với trang thực của đề mục sau khi mục lục đã dài thêm một trang

#### Scenario: Con trỏ ở đầu đề mục
- **GIVEN** con trỏ đang ở đầu đề mục "Chương 1. Tổng quan"
- **WHEN** người dùng chèn mục lục
- **THEN** mục lục nằm ngay trước đề mục "Chương 1. Tổng quan", không nằm sau nó

#### Scenario: Bấm vào dòng mục lục
- **GIVEN** mục lục có dòng "2.3. Kết quả thực nghiệm"
- **WHEN** người dùng Ctrl + bấm vào dòng đó
- **THEN** con trỏ chuyển tới đề mục "2.3. Kết quả thực nghiệm" trong thân bài
