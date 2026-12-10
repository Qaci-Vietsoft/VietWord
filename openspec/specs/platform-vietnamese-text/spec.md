# platform-vietnamese-text Specification

## Purpose
Hành vi xử lý chữ tiếng Việt dùng chung cho cả 8 ứng dụng, cài đặt trong crate `vs-text-vi` ([ADR-0007](../../../docs/vietsoft/02-nen-tang-chung/adr/ADR-0007-xu-ly-tieng-viet.md)). Các spec app tham chiếu tới đây thay vì lặp lại. Yêu cầu gốc: PLT-NFR-VI-01..10 trong `02-nen-tang-chung/02-yeu-cau-chung-nfr.md`.

## Requirements

### Requirement: Chuẩn hóa Unicode NFC (PLT-NFR-VI-02)
Hệ thống SHALL chuyển mọi chữ nhận vào (gõ, dán, mở tệp, tên tệp, dữ liệu đồng bộ) về dạng Unicode NFC trước khi lưu và trước khi so sánh.

#### Scenario: Dán chữ dạng tổ hợp
- **GIVEN** khay nhớ tạm chứa "Việt" dạng NFD (chữ "e" + dấu mũ tổ hợp + dấu nặng tổ hợp)
- **WHEN** người dùng dán vào tài liệu và lưu
- **THEN** tệp lưu chứa "ệ" là một code point U+1EC7

#### Scenario: Tên tệp tạo trên macOS
- **GIVEN** tệp "Báo cáo.docx" có tên dạng NFD do macOS tạo
- **WHEN** người dùng tìm "Báo cáo" (NFC) trong danh sách tệp gần đây
- **THEN** tệp được tìm thấy

### Requirement: Gập dấu cho tìm kiếm (PLT-NFR-VI-03)
Hàm gập dấu SHALL bỏ dấu thanh và dấu phụ, chuyển "đ/Đ" thành "d/D" và chuyển về chữ thường; tìm kiếm dùng hàm này SHALL tìm ra kết quả bất kể người dùng gõ có dấu hay không, và SHALL xếp kết quả khớp đúng dấu lên trước.

#### Scenario: Tìm không dấu
- **WHEN** người dùng tìm "duong" trong văn bản có "đường" và "dương"
- **THEN** cả "đường" và "dương" được tìm thấy

#### Scenario: Khớp đúng dấu xếp trước
- **GIVEN** văn bản có "dương" ở đoạn 1 và "đường" ở đoạn 5
- **WHEN** người dùng tìm "đường"
- **THEN** kết quả ở đoạn 5 xếp trước kết quả ở đoạn 1

### Requirement: Sắp xếp theo thứ tự tiếng Việt (PLT-NFR-VI-04)
So sánh chuỗi để sắp xếp SHALL theo thứ tự chữ cái tiếng Việt (a ă â b c d đ e ê g h i k l m n o ô ơ p q r s t u ư v x y) và thứ tự dấu theo collation CLDR cho locale `vi`.

#### Scenario: Chữ đ sau chữ d
- **GIVEN** danh sách "Đức", "Dũng", "An", "Ánh", "Bình"
- **WHEN** sắp xếp tăng dần
- **THEN** thứ tự là "An", "Ánh", "Bình", "Dũng", "Đức"

#### Scenario: Ă, Â sau A
- **GIVEN** danh sách "Ân", "Ăn", "Anh"
- **WHEN** sắp xếp tăng dần
- **THEN** thứ tự là "Anh", "Ăn", "Ân"

### Requirement: Tách và sắp xếp họ tên người Việt
Hệ thống SHALL tách họ tên thành họ, tên đệm, tên; SHALL nhận diện họ kép theo danh sách cấu hình được; SHALL cung cấp khóa sắp xếp theo tên, rồi tên đệm, rồi họ; và người dùng SHALL sửa tay được khi tách sai.

#### Scenario: Họ tên thông thường
- **WHEN** tách "Nguyễn Văn An"
- **THEN** họ là "Nguyễn", tên đệm là "Văn", tên là "An"

#### Scenario: Họ kép
- **GIVEN** "Tôn Nữ" có trong danh sách họ kép
- **WHEN** tách "Tôn Nữ Thị Hà"
- **THEN** họ là "Tôn Nữ", tên đệm là "Thị", tên là "Hà"

#### Scenario: Chỉ có một từ
- **WHEN** tách "Hà"
- **THEN** tên là "Hà", họ và tên đệm để trống

### Requirement: Đọc số thành chữ
Hệ thống SHALL đọc số nguyên và số tiền thành chữ tiếng Việt theo cách đọc trên chứng từ kế toán, viết hoa chữ đầu, với tùy chọn "nghìn"/"ngàn" và "linh"/"lẻ" (mặc định "nghìn", "linh").

#### Scenario: Số tiền
- **WHEN** đọc 1250000 với đơn vị "đồng"
- **THEN** kết quả là "Một triệu hai trăm năm mươi nghìn đồng"

#### Scenario: Hàng chục bằng 0
- **WHEN** đọc 105
- **THEN** kết quả là "Một trăm linh năm"

#### Scenario: Hàng trăm bằng 0
- **WHEN** đọc 2021
- **THEN** kết quả là "Hai nghìn không trăm hai mươi mốt"

#### Scenario: Tùy chọn "ngàn", "lẻ"
- **GIVEN** người dùng chọn "ngàn" và "lẻ"
- **WHEN** đọc 1005
- **THEN** kết quả là "Một ngàn không trăm lẻ năm"

### Requirement: Giải mã bảng mã tiếng Việt cũ (PLT-NFR-VI-08)
Hệ thống SHALL giải mã chữ TCVN3 (ABC), VNI, VISCII, VIQR và Windows-1258 sang Unicode NFC; với Windows-1258, dấu thanh tổ hợp sau giải mã SHALL được chuẩn hóa về NFC.

#### Scenario: TCVN3
- **WHEN** giải mã chuỗi TCVN3 hiển thị là "Céng hoµ x· héi chñ nghÜa ViÖt Nam"
- **THEN** kết quả là "Cộng hoà xã hội chủ nghĩa Việt Nam" (giữ kiểu bỏ dấu của bản gốc)

#### Scenario: Windows-1258 có dấu tổ hợp
- **GIVEN** chuỗi byte Windows-1258 của "Việt" gồm "ê" và dấu nặng tổ hợp tách rời
- **WHEN** giải mã
- **THEN** kết quả chứa "ệ" là một code point U+1EC7

### Requirement: Đoán bảng mã của tệp văn bản
Khi mở tệp văn bản hoặc CSV không có BOM, hệ thống SHALL trả về danh sách bảng mã ứng viên kèm điểm tin cậy, dựa trên thống kê byte và tỷ lệ âm tiết tiếng Việt hợp lệ sau giải mã; ứng dụng SHALL cho người dùng chọn lại khi đoán sai.

#### Scenario: Tệp kế toán TCVN3
- **GIVEN** tệp CSV mã TCVN3 chứa danh sách họ tên
- **WHEN** hệ thống đoán bảng mã
- **THEN** TCVN3 đứng đầu danh sách ứng viên

#### Scenario: Tệp chỉ có ký tự ASCII
- **GIVEN** tệp chỉ chứa chữ không dấu và số
- **WHEN** hệ thống đoán bảng mã
- **THEN** kết quả là UTF-8 và không hiển thị cảnh báo bảng mã

### Requirement: Chuyển kiểu bỏ dấu
Hệ thống SHALL chuyển được giữa kiểu bỏ dấu cũ ("hoà", "thuý") và kiểu mới ("hòa", "thúy") khi người dùng yêu cầu; mặc định SHALL giữ nguyên kiểu của văn bản gốc.

#### Scenario: Chuyển sang kiểu mới
- **WHEN** người dùng chuyển "Thuý Kiều hoà nhã" sang kiểu mới
- **THEN** kết quả là "Thúy Kiều hòa nhã"

#### Scenario: Âm tiết có phụ âm cuối không đổi
- **WHEN** người dùng chuyển "hoàng" sang kiểu mới hoặc kiểu cũ
- **THEN** kết quả vẫn là "hoàng"
