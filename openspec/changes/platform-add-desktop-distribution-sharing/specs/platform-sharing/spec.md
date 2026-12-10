## Purpose
Cách người dùng chia sẻ tài liệu khi ứng dụng là bản desktop: các bậc S0 (gửi tệp) tới S3 (link VietSoft), trang xem trước cho máy chưa cài ứng dụng, và đồng bộ khi mở từ link (VS-ARC-04: `02-nen-tang-chung/04-desktop-first-va-chia-se.md`). Cộng tác thời gian thực (S4) nằm trong spec của từng ứng dụng.

## ADDED Requirements

### Requirement: Bậc chia sẻ hiển thị rõ cho người dùng (PLT-SHR-01)
Nút "Chia sẻ" của mọi ứng dụng SHALL đưa ra các cách chia sẻ đang dùng được theo thứ tự: gửi tệp (S0), gửi tệp kèm bình luận và theo dõi thay đổi trong tệp (S1), lưu vào thư mục đồng bộ của người dùng (S2), link VietSoft (S3, cần đăng nhập và máy chủ); cách nào chưa dùng được SHALL hiện lý do ("cần đăng nhập", "tổ chức chưa bật", "chưa có ở bản này") thay vì ẩn đi.

#### Scenario: Bản MVP chưa có máy chủ
- **GIVEN** VietCell bản MVP, máy chủ chia sẻ chưa triển khai
- **WHEN** người dùng bấm "Chia sẻ"
- **THEN** hiện "Gửi tệp qua email" và "Lưu vào OneDrive/Google Drive trên máy"
- **AND** mục "Tạo link VietSoft" bị làm mờ kèm chú thích "Có ở bản Beta"

#### Scenario: Thư mục đồng bộ chưa cài
- **GIVEN** máy không có OneDrive hay Google Drive cho máy tính
- **WHEN** người dùng mở menu Chia sẻ
- **THEN** mục S2 hiện "Chưa thấy thư mục đồng bộ trên máy" và không báo lỗi

### Requirement: Link chia sẻ VietSoft (PLT-SHR-02)
Khi máy chủ VietSoft được bật, người dùng đã đăng nhập SHALL tạo được link với quyền xem, bình luận hoặc sửa, giới hạn trong tổ chức hoặc cho người có link, có hạn dùng tùy chọn và thu hồi được; mở link trên máy có ứng dụng SHALL mở thẳng ứng dụng qua `vietsoft://`; trên máy chưa cài SHALL hiện trang xem trước do máy chủ dựng (ảnh hoặc PDF) và nút tải ứng dụng từ Store.

#### Scenario: Bạn cùng nhóm có cài VietWord
- **GIVEN** An tạo link "Có thể bình luận" cho "Đồ án nhóm 3.docx", phạm vi "Trong FPT"
- **WHEN** Bình (cùng trường, đã cài VietWord) bấm link
- **THEN** VietWord trên máy Bình mở tài liệu ở chế độ bình luận

#### Scenario: Giảng viên chưa cài
- **GIVEN** máy của giảng viên chưa cài VietSlide
- **WHEN** giảng viên mở link chia sẻ bài trình chiếu bằng trình duyệt
- **THEN** trang xem trước hiện các slide dưới dạng ảnh, chữ tiếng Việt đúng dấu
- **AND** có nút "Tải VietSlide" dẫn tới Store của viện

#### Scenario: Link đã thu hồi
- **GIVEN** chủ tài liệu đã thu hồi link
- **WHEN** người khác mở link đó
- **THEN** hiện "Link không còn hiệu lực" và không lộ tên tệp hay nội dung

#### Scenario: Người ngoài tổ chức
- **GIVEN** link có phạm vi "Trong FPT"
- **WHEN** người đăng nhập bằng tài khoản ngoài FPT mở link
- **THEN** hệ thống từ chối truy cập và cho phép gửi yêu cầu quyền tới chủ tài liệu

### Requirement: Đồng bộ khi mở tài liệu từ link (PLT-SHR-03)
Tài liệu mở từ link VietSoft SHALL lưu bản tạm trên máy để sửa được khi mất mạng; khi có mạng lại, ứng dụng SHALL tải thay đổi lên; nếu bản trên máy chủ đã có thay đổi khác cùng chỗ, ứng dụng SHALL không ghi đè mà giữ cả hai và hỏi người dùng (với ứng dụng chưa có cộng tác L3).

#### Scenario: Sửa khi mất mạng
- **GIVEN** người dùng mở tài liệu từ link rồi mất mạng 10 phút
- **WHEN** người dùng sửa 3 đoạn rồi có mạng lại
- **THEN** 3 đoạn đã sửa có trên máy chủ, không cần thao tác thêm

#### Scenario: Hai người cùng sửa một đoạn khi ngoại tuyến
- **GIVEN** An và Bình cùng sửa đoạn "1.2. Mục tiêu" khi đều mất mạng
- **WHEN** cả hai có mạng lại
- **THEN** không bản nào bị mất; người tải lên sau thấy hộp thoại chọn giữ bản nào hoặc giữ cả hai
