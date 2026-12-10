## Purpose
Cộng tác trên tài liệu VietWord theo năm bậc chia sẻ S0–S4 và thang cộng tác L0–L2: theo dõi thay đổi, bình luận, so sánh và gộp phiên bản, lưu đám mây, chia sẻ link, lịch sử phiên bản, cùng có mặt và khóa theo đoạn. Tách từ capability `vietword`. Định danh dùng `platform-identity`. Quyết định liên quan: ADR-0004 (thang cộng tác), ADR-0011 (desktop-first). PRD: `03-ung-dung/vietword/PRD.md`.

## ADDED Requirements

### Requirement: Theo dõi thay đổi (WRD-F6.1)
Khi chế độ theo dõi thay đổi bật, hệ thống SHALL ghi lại mọi thao tác chèn, xóa, đổi định dạng kèm tên người sửa và thời gian, SHALL cho chấp nhận hoặc từ chối từng thay đổi hoặc tất cả, SHALL cho lọc thay đổi theo người sửa, và khi một người xóa chữ do chính họ vừa chèn trong lúc theo dõi, chữ đó SHALL bị xóa hẳn, không để lại dấu xóa.

#### Scenario: Giảng viên sửa, sinh viên chấp nhận
- **GIVEN** giảng viên bật theo dõi thay đổi, xóa một câu và chèn một câu, rồi lưu .docx
- **WHEN** sinh viên mở tệp bằng VietWord và chọn Chấp nhận tất cả
- **THEN** văn bản phản ánh đúng các sửa đổi và không còn đánh dấu thay đổi

#### Scenario: Tương thích Word
- **GIVEN** tệp .docx có track changes tạo bởi Microsoft Word
- **WHEN** mở bằng VietWord
- **THEN** từng thay đổi hiển thị đúng tên người sửa và thời gian

#### Scenario: Từ chối từng thay đổi
- **GIVEN** tài liệu có 3 thay đổi của giảng viên: xóa một câu, chèn một câu, đổi một từ sang in đậm
- **WHEN** sinh viên chấp nhận thay đổi thứ nhất, từ chối thay đổi thứ hai và thứ ba
- **THEN** câu bị xóa không còn, câu được chèn không xuất hiện, từ kia không in đậm
- **AND** tài liệu không còn đánh dấu thay đổi nào

#### Scenario: Gõ Unikey khi bật theo dõi thay đổi
- **GIVEN** theo dõi thay đổi đang bật và người dùng gõ bằng Unikey kiểu Telex trên Windows
- **WHEN** người dùng gõ "Vieejt Nam" (Unikey gửi phím xóa lùi rồi gửi chữ có dấu)
- **THEN** tài liệu hiển thị "Việt Nam" là một thay đổi chèn của người dùng đó
- **AND** không có dấu xóa nào cho các ký tự Unikey đã thay thế

#### Scenario: Lọc theo người sửa
- **GIVEN** tài liệu có thay đổi của ba thành viên An, Bình và Minh
- **WHEN** trưởng nhóm lọc để chỉ hiện thay đổi của Minh và chọn chấp nhận tất cả thay đổi đang hiện
- **THEN** chỉ các thay đổi của Minh được chấp nhận
- **AND** thay đổi của An và Bình vẫn còn chờ xử lý

### Requirement: Bình luận và trả lời (WRD-F6.2)
Hệ thống SHALL cho phép thêm bình luận vào vùng chọn, trả lời bình luận, đánh dấu đã giải quyết, và khi tài liệu nằm trên cloud SHALL gửi thông báo cho người được @nhắc tên; chuỗi trả lời, trạng thái đã giải quyết và tên tác giả SHALL giữ nguyên khi trao đổi tệp .docx qua lại với Microsoft Word.

#### Scenario: Nhắc tên bạn cùng nhóm
- **GIVEN** tài liệu được chia sẻ quyền bình luận cho 4 thành viên nhóm
- **WHEN** trưởng nhóm viết bình luận "@Minh kiểm tra lại số liệu"
- **THEN** Minh nhận thông báo kèm liên kết mở đúng vị trí bình luận

#### Scenario: Bình luận khi offline
- **GIVEN** người dùng mất mạng
- **WHEN** người dùng thêm bình luận
- **THEN** bình luận được lưu cục bộ và được đồng bộ khi có mạng trở lại

#### Scenario: Khứ hồi bình luận với Word
- **GIVEN** giảng viên thêm 2 bình luận bằng Microsoft Word và gửi tệp .docx cho sinh viên
- **WHEN** sinh viên dùng VietWord trả lời bình luận thứ nhất "Em đã sửa theo góp ý", đánh dấu bình luận thứ hai đã giải quyết, rồi lưu và gửi lại
- **THEN** giảng viên mở tệp bằng Word thấy câu trả lời nằm trong đúng chuỗi của bình luận thứ nhất
- **AND** bình luận thứ hai ở trạng thái đã giải quyết
- **AND** tên tác giả của từng bình luận và câu trả lời đúng như khi tạo

### Requirement: So sánh và gộp hai phiên bản (WRD-F6.3)
Hệ thống SHALL so sánh hai tệp hoặc hai phiên bản của cùng tài liệu và hiển thị khác biệt về chữ, định dạng, bảng và chú thích dưới dạng thay đổi được theo dõi trong một tài liệu kết quả, SHALL gộp bản sửa của nhiều người vào một tài liệu và ghi tên từng người sửa; so sánh hai bản 80 trang SHALL xong trong ≤ 10 giây trên máy chuẩn, và các tệp gốc SHALL không bị thay đổi.

#### Scenario: So sánh bản nộp lần 1 và lần 2
- **GIVEN** hai tệp "Bao cao lan 1.docx" và "Bao cao lan 2.docx" dài 80 trang, bản lần 2 sửa 15 chỗ
- **WHEN** giảng viên chọn So sánh bản lần 1 với bản lần 2
- **THEN** tài liệu kết quả hiển thị 15 thay đổi được theo dõi
- **AND** kết quả có trong ≤ 10 giây trên máy chuẩn
- **AND** hai tệp gốc không bị thay đổi

#### Scenario: Chữ giống nhau khác dạng Unicode
- **GIVEN** bản lần 1 có "Việt Nam" ở dạng tổ hợp (NFD) do dán từ PDF, bản lần 2 có "Việt Nam" ở dạng dựng sẵn (NFC)
- **WHEN** người dùng so sánh hai bản
- **THEN** hệ thống không báo khác biệt ở cụm chữ đó

#### Scenario: Gộp bản sửa của ba thành viên
- **GIVEN** trưởng nhóm gửi cùng một bản gốc cho An, Bình và Minh, mỗi người sửa chương của mình rồi gửi lại
- **WHEN** trưởng nhóm lần lượt gộp ba bản vào bản gốc
- **THEN** tài liệu kết quả chứa thay đổi của cả ba người dưới dạng thay đổi được theo dõi, mỗi thay đổi mang tên người sửa
- **AND** trưởng nhóm chấp nhận hoặc từ chối được từng thay đổi

#### Scenario: Hai người sửa cùng một câu
- **GIVEN** An và Bình cùng sửa câu đầu tiên của mục 2.1 theo hai cách khác nhau
- **WHEN** trưởng nhóm gộp cả hai bản vào bản gốc
- **THEN** cả hai bản sửa đều hiện là thay đổi được theo dõi mang tên từng người
- **AND** không bản sửa nào bị ghi đè mà không có dấu vết

### Requirement: Lưu đám mây và chia sẻ link (WRD-F11.1, WRD-F11.2)
Khi người dùng đã đăng nhập, hệ thống SHALL lưu tài liệu lên cloud, đồng bộ tự động và cho tạo link chia sẻ quyền Xem, Bình luận hoặc Sửa trong phạm vi Người được mời, Trong tổ chức hoặc Ai có link (nếu tổ chức cho phép); bấm link SHALL mở tài liệu trong VietWord nếu máy đã cài, nếu chưa cài thì hiện bản xem trước chỉ đọc kèm nút tải ứng dụng; chủ tài liệu SHALL thu hồi hoặc đổi quyền của link, có hiệu lực trong ≤ 60 giây.

#### Scenario: Bạn cùng nhóm mở link khi đã cài VietWord
- **GIVEN** sinh viên A chia sẻ link quyền Bình luận trong phạm vi tổ chức FPT
- **WHEN** sinh viên B (đã đăng nhập tài khoản trường, máy đã cài VietWord) bấm link
- **THEN** tài liệu mở trong VietWord trên máy của B
- **AND** B thêm được bình luận nhưng không sửa được nội dung

#### Scenario: Người nhận chưa cài VietWord
- **GIVEN** link quyền Bình luận trong phạm vi tổ chức FPT
- **WHEN** sinh viên C mở link trên máy chưa cài VietWord hoặc trên điện thoại và đăng nhập tài khoản trường
- **THEN** trình duyệt hiển thị bản xem trước từng trang của tài liệu và các bình luận ở chế độ chỉ đọc
- **AND** trang có nút "Cài VietSoft" dẫn tới Store của viện

#### Scenario: Người ngoài tổ chức mở link nội bộ
- **GIVEN** link có phạm vi Trong tổ chức
- **WHEN** người dùng không thuộc tổ chức mở link
- **THEN** hệ thống từ chối truy cập và cho phép gửi yêu cầu cấp quyền tới chủ tài liệu

#### Scenario: Xung đột khi offline
- **GIVEN** cùng một tài liệu được sửa offline trên hai máy
- **WHEN** cả hai máy có mạng trở lại
- **THEN** không phiên bản nào bị mất; hệ thống giữ cả hai và yêu cầu người dùng chọn hoặc gộp

#### Scenario: Thu hồi link
- **GIVEN** link "Ai có link" quyền Xem đã được gửi vào một nhóm chat
- **WHEN** chủ tài liệu tắt link đó
- **THEN** sau tối đa 60 giây, mọi lần mở link đều bị từ chối, kể cả với người đã mở link trước đó
- **AND** người được mời đích danh vẫn mở được tài liệu

### Requirement: Lịch sử phiên bản (WRD-F11.3)
Với tài liệu lưu trên cloud, hệ thống SHALL tự tạo phiên bản khi có thay đổi (tối đa một phiên bản mỗi 10 phút đang sửa) và khi người dùng đóng tài liệu, SHALL cho người có quyền Sửa xem, đặt tên, so sánh với bản hiện tại và khôi phục một phiên bản; khôi phục SHALL tạo phiên bản mới, không xóa các phiên bản sau nó; phiên bản tự động SHALL được giữ ít nhất 30 ngày, phiên bản đã đặt tên giữ tới khi người dùng xóa.

#### Scenario: Khôi phục bản trước khi gộp
- **GIVEN** tài liệu trên cloud có phiên bản đã đặt tên "Trước khi gộp" và 4 phiên bản sau đó
- **WHEN** trưởng nhóm khôi phục phiên bản "Trước khi gộp"
- **THEN** nội dung tài liệu trở về như phiên bản "Trước khi gộp"
- **AND** danh sách có thêm một phiên bản mới ghi "Khôi phục từ Trước khi gộp", 4 phiên bản sau đó vẫn còn

#### Scenario: Tài liệu chỉ lưu trên máy
- **GIVEN** tài liệu chỉ được lưu trên ổ đĩa của máy
- **WHEN** người dùng mở Lịch sử phiên bản
- **THEN** hệ thống cho biết tính năng cần tài liệu được lưu lên cloud và hiện nút "Lưu lên cloud"

#### Scenario: Người chỉ có quyền Bình luận
- **GIVEN** người dùng chỉ có quyền Bình luận trên tài liệu
- **WHEN** người dùng tìm lệnh Lịch sử phiên bản
- **THEN** lệnh bị vô hiệu hóa kèm giải thích "Cần quyền Sửa để xem lịch sử phiên bản"

### Requirement: Cùng có mặt và khóa theo đoạn (WRD-F11.4)
Khi nhiều người cùng mở một tài liệu cloud với quyền Sửa, hệ thống SHALL hiển thị ai đang mở và đoạn mỗi người đang sửa, SHALL khóa đoạn đang được một người sửa để người khác không sửa cùng đoạn, SHALL hiển thị nội dung người khác vừa sửa trong ≤ 2 giây (p95) khi mạng ổn định, và SHALL nhả khóa khi người sửa rời đoạn, đóng tài liệu hoặc mất kết nối quá 60 giây.

#### Scenario: Hai thành viên sửa hai chương
- **GIVEN** An và Bình cùng mở một báo cáo trên cloud với quyền Sửa
- **WHEN** An sửa một đoạn trong Chương 1 và Bình sửa một đoạn trong Chương 3
- **THEN** mỗi người thấy tên và màu của người kia cạnh đoạn người kia đang sửa
- **AND** chữ An vừa gõ hiện trên máy của Bình trong ≤ 2 giây

#### Scenario: Hai người cùng vào một đoạn
- **GIVEN** An đang sửa đoạn mở đầu của mục 2.1
- **WHEN** Bình đặt con trỏ vào cùng đoạn đó và gõ phím
- **THEN** Bình không sửa được đoạn đó
- **AND** Bình thấy thông báo "An đang sửa đoạn này" kèm lựa chọn thêm bình luận

#### Scenario: Gõ tiếng Việt khi người khác đang xem
- **GIVEN** Bình đang mở cùng tài liệu
- **WHEN** An gõ "Người dùng đăng nhập" bằng Unikey trong đoạn An đang sửa rồi ngừng gõ
- **THEN** trong ≤ 2 giây, máy của Bình hiển thị đúng "Người dùng đăng nhập", không lặp và không mất dấu

#### Scenario: Mất kết nối khi đang giữ khóa
- **GIVEN** An đang giữ khóa một đoạn
- **WHEN** máy của An mất mạng quá 60 giây
- **THEN** Bình sửa được đoạn đó
- **AND** khi An có mạng trở lại, phần An gõ trong lúc mất mạng không bị mất: nếu Bình đã sửa cùng đoạn, hệ thống giữ cả hai bản và yêu cầu chọn hoặc gộp
