# Trộn thư trong VietWord

Hướng dẫn cho người soạn giấy mời, giấy báo, thư gửi nhiều người từ một danh sách Excel.

## 1. Chuẩn bị danh sách

- Danh sách là tệp **.xlsx** (trang tính đầu tiên) hoặc **.csv**. Dòng đầu tiên là tên cột, ví dụ `HoTen`, `DonVi`, `SoTien`.
- Tên cột nên viết liền, không dấu, để mở mẫu bằng Word cũng trộn được.
- Tệp .csv lưu bằng Excel cũ thường dùng bảng mã Windows-1258. VietWord tự nhận ra và ghi "(đề xuất)" cạnh tên bảng mã. Nếu chữ có dấu vẫn hiện sai, bấm **Đổi** để chọn bảng mã khác.
- Chưa đọc được .xls và .ods. Hãy mở tệp đó trong Excel hoặc LibreOffice rồi lưu thành .xlsx.

## 2. Tab Gửi thư đi theo bốn bước

Các nhóm trong tab **Gửi thư** đánh số theo thứ tự làm việc, đi từ trái sang phải.

### 1. Người nhận

- Bấm **Chọn người nhận**, chọn **Dùng danh sách có sẵn…** để mở tệp .xlsx hoặc .csv. Cũng có thể kéo tệp danh sách thả vào cửa sổ VietWord.
- Chưa có tệp thì chọn **Nhập danh sách mới…**, gõ tên cột và từng người. **Thêm người**, **Thêm cột** để mở rộng bảng; **Lưu thành tệp .csv…** để lần sau dùng lại. Bấm **Xong** để dùng danh sách.
- Bấm **Sửa danh sách** để chọn ai nhận thư: bỏ dấu chọn ở người không gửi, bấm tên cột để xếp theo vần (cột số tiền xếp theo giá trị), gõ vào ô tìm để lọc. **Bỏ chọn tất cả** chỉ bỏ những người đang hiện, nên có thể tìm "K19" rồi bỏ cả lớp đó. Bên cạnh nút ghi số người được chọn, ví dụ "2/3 người nhận được chọn", rồi tên tệp và người đầu danh sách.

### 2. Soạn thư

1. Mở hoặc soạn mẫu, ví dụ giấy mời. Đặt con trỏ ở chỗ cần điền.
2. **Dòng chào** chèn một dòng như "Kính gửi Ông/Bà «HoTen»,". Chọn lời chào, danh xưng (cố định, hoặc lấy từ một cột), cột tên và dấu câu; ô **Xem trước** cho thấy dòng đó với người đầu tiên.
3. **Chèn trường** chèn một cột của danh sách. Trong mẫu, trường hiện dạng `«HoTen»`.
4. Với cột số tiền, menu có thêm mục **SoTien bằng chữ**. Trường này viết số tiền thành chữ, kèm "đồng": 12500000 thành "Mười hai triệu năm trăm nghìn đồng".
5. Khi mẫu có trường bằng chữ, nhóm này hiện thêm **Đọc số bằng chữ**: **nghìn, linh** (cách đọc miền Bắc: "một trăm linh năm nghìn") hoặc **ngàn, lẻ** (cách đọc miền Nam: "một trăm lẻ năm ngàn"). Mẫu không có trường bằng chữ thì không cần chọn gì.
6. Lưu mẫu như một tài liệu bình thường.

### 3. Xem trước

- Bấm **Xem kết quả** để thấy từng bản với dữ liệu thật. Mẫu không bị đổi.
- Các nút « ‹ › » chuyển tới bản đầu, bản trước, bản sau, bản cuối; chỉ đi qua những người được chọn.
- Ô **Tìm người nhận**: gõ "duc" là tới bản của "Lê Văn Đức" (không cần gõ dấu). Nhấn Enter để tìm người tiếp theo.
- **Kiểm tra lỗi** báo trước những gì sẽ sai: trường không có cột trong danh sách, dòng có số tiền trống. Không trộn gì, mẫu không đổi.

### 4. Hoàn tất

- **Trộn ra tài liệu mới**: mỗi người được chọn một bản, mỗi bản bắt đầu một trang mới. Kết quả hiện trong cửa sổ; bấm **Lưu** để lưu thành tệp mới, **Quay lại mẫu** để về mẫu (nếu kết quả có sửa mà chưa lưu, VietWord hỏi trước).
- **Mỗi người một tệp**: mỗi người một tệp .docx riêng, đặt tên theo một cột (thường là họ tên). Thư mục mặc định nằm cạnh mẫu, tên "<tên mẫu> - từng người". Ký tự không dùng được trong tên tệp bị bỏ; tên trùng được thêm "(2)"; tệp đã có trong thư mục không bị ghi đè.
- Nếu mẫu có trường mà danh sách không có cột trùng tên, VietWord hỏi trước khi trộn: chọn cột thay thế, hoặc **Để trống**.
- Dòng có số tiền trống hoặc không phải số thì phần bằng chữ để trống. Số thứ tự các dòng đó hiện ngay sau khi trộn.

## 4. Tài liệu trộn thư làm bằng Word

- VietWord đọc được các trường trộn của Word và ghi trường theo cách Word hiểu, nên mẫu làm ở bên nào cũng mở được ở bên kia.
- Khi tài liệu ghi sẵn đường dẫn tới danh sách (ví dụ trên ổ mạng `\\maychu\...`), VietWord **không tự mở** danh sách đó. Một thanh báo hiện đường dẫn đầy đủ và hỏi "Kết nối nguồn dữ liệu này?". Chỉ bấm **Kết nối** khi bạn biết tệp đó.
- Word không biết cột "bằng chữ", nên khi trộn bằng Word, trường đó để trống.

## 5. Dùng từ dòng lệnh

Người quản trị hoặc agent có thể trộn không cần mở cửa sổ:

```
vietword-cli merge "giấy báo.docx" "danh sách.xlsx" "kết quả.docx" --mien-nam --map Lop=LopHoc
```

`--map Trường=Cột` lấy trường từ cột khác; `--map Trường=` để trống trường đó. `--bo-dong 2,5` bỏ dòng 2 và 5 (đếm từ dòng đầu dưới tên cột). `--tung-nguoi HoTen` lưu mỗi người một tệp vào thư mục ra, đặt tên theo cột HoTen. Kết quả in ra số bản đã trộn và các dòng có số tiền trống.

## Chưa có

Quy tắc IF và SKIPIF, khối địa chỉ; phong bì, nhãn; in và gửi thư điện tử thẳng từ tab; tô sáng trường; trường trộn trong đầu trang và chân trang. Lựa chọn người nhận, thứ tự xếp và danh sách tự nhập chưa được lưu vào tài liệu: mở lại mẫu thì chọn lại.
