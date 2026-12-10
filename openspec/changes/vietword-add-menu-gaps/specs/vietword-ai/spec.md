## ADDED Requirements

### Requirement: Dịch Việt ↔ Anh giữ định dạng (WRD-F12.3)
Ở bản Beta, khi AI đã bật và người dùng đã kết nối mô hình, hệ thống SHALL dịch vùng chọn hoặc cả tài liệu giữa tiếng Việt và tiếng Anh bằng mô hình người dùng chọn, giữ đề mục, kiểu, đậm nghiêng, liên kết, chú thích cuối trang, bảng và trường; trích dẫn, tham chiếu chéo, công thức và mã trường SHALL NOT bị dịch hay sửa; kết quả SHALL ra tài liệu mới hoặc thay tại chỗ dưới dạng bản đề xuất có gắn nhãn "do AI tạo" (PLT-LEG-20); hệ thống SHALL dùng bảng thuật ngữ do người dùng nhập khi dịch.

#### Scenario: Dịch tóm tắt đồ án sang tiếng Anh
- **GIVEN** phần "Tóm tắt" 300 từ có đề mục kiểu "Tiêu đề 1", hai trích dẫn "(Nguyễn Thị An, 2023)" và một chú thích cuối trang
- **WHEN** sinh viên chọn AI › Dịch › Sang tiếng Anh › Ra tài liệu mới
- **THEN** tài liệu mới có đề mục "Abstract" vẫn kiểu "Tiêu đề 1", chú thích cuối trang đã dịch và vẫn liên kết với số tham chiếu
- **AND** hai trích dẫn giữ nguyên "(Nguyễn Thị An, 2023)" và vẫn là trường trích dẫn cập nhật được
- **AND** tài liệu mới có nhãn "do AI tạo" trong siêu dữ liệu

#### Scenario: Bảng thuật ngữ
- **GIVEN** người dùng đã thêm vào bảng thuật ngữ cặp "học máy" ↔ "machine learning" và "mạng nơ-ron" ↔ "neural network"
- **WHEN** người dùng dịch một đoạn có "học máy" và "mạng nơ-ron" sang tiếng Anh
- **THEN** bản dịch dùng đúng "machine learning" và "neural network"

#### Scenario: AI chưa bật
- **GIVEN** người dùng chưa kết nối mô hình nào
- **WHEN** người dùng chọn AI › Dịch
- **THEN** VietWord hiện "AI đang tắt" kèm nút "Kết nối mô hình"
- **AND** không có yêu cầu mạng nào được gửi tới nhà cung cấp AI hay dịch vụ dịch của bên thứ ba

### Requirement: Tra cứu nhanh bằng AI (WRD-F12.6)
Ở bản Beta, khi AI đã bật, hệ thống SHALL giải thích thuật ngữ hoặc đoạn đang chọn trong bảng trợ lý bằng mô hình người dùng chọn; nội dung SHALL NOT tự chèn vào tài liệu và khi chèn SHALL có nhãn "do AI tạo"; nguồn do AI nêu SHALL chỉ vào danh mục tài liệu tham khảo khi có URL hoặc DOI và người dùng xác nhận; thiếu nguồn kiểm chứng thì ghi "Không có nguồn", không tự tạo nguồn.

#### Scenario: Tra thuật ngữ khi viết đồ án
- **GIVEN** sinh viên đã kết nối mô hình và bôi đen cụm "hồi quy logistic"
- **WHEN** sinh viên chọn Tra cứu nhanh
- **THEN** bảng trợ lý hiện phần giải thích tiếng Việt, gắn nhãn "do AI tạo"
- **AND** tài liệu không thay đổi cho tới khi sinh viên chọn "Chèn vào tài liệu"

#### Scenario: Nguồn không kiểm chứng được
- **GIVEN** mô hình trả lời có nhắc tới một bài báo nhưng không có URL hay DOI
- **WHEN** sinh viên chọn "Thêm vào tài liệu tham khảo"
- **THEN** VietWord không thêm nguồn và hiện "Không có nguồn kiểm chứng được (URL hoặc DOI)"

#### Scenario: Thêm nguồn có DOI
- **GIVEN** câu trả lời có một nguồn kèm DOI
- **WHEN** sinh viên chọn "Thêm vào tài liệu tham khảo" và xác nhận trong hộp thoại hiện đủ tác giả, năm, tên bài, DOI
- **THEN** nguồn được thêm vào danh sách nguồn của tài liệu và trích dẫn được theo kiểu đang dùng
