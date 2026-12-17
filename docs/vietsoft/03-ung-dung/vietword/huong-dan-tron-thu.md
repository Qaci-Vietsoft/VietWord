# Trộn thư trong VietWord

Hướng dẫn cho người soạn giấy mời, giấy báo, thư gửi nhiều người từ một danh sách Excel.

## 1. Chuẩn bị danh sách

- Danh sách là tệp **.xlsx** (trang tính đầu tiên) hoặc **.csv**. Dòng đầu tiên là tên cột, ví dụ `HoTen`, `DonVi`, `SoTien`.
- Tên cột nên viết liền, không dấu, để mở mẫu bằng Word cũng trộn được.
- Tệp .csv lưu bằng Excel cũ thường dùng bảng mã Windows-1258. VietWord tự nhận ra và ghi "(đề xuất)" cạnh tên bảng mã. Nếu chữ có dấu vẫn hiện sai, bấm **Đổi** để chọn bảng mã khác.
- Chưa đọc được .xls và .ods. Hãy mở tệp đó trong Excel hoặc LibreOffice rồi lưu thành .xlsx.

## 2. Làm mẫu

1. Mở hoặc soạn mẫu, ví dụ giấy mời.
2. Vào tab **Gửi thư**, bấm **Chọn danh sách**. Cũng có thể kéo tệp danh sách thả vào cửa sổ VietWord.
3. Đặt con trỏ ở chỗ cần điền, bấm **Chèn trường**, chọn tên cột. Trong mẫu, trường hiện dạng `«HoTen»`.
4. Với cột số tiền, menu có thêm mục **SoTien bằng chữ**. Trường này viết số tiền thành chữ, kèm "đồng": 12500000 thành "Mười hai triệu năm trăm nghìn đồng".
5. Chọn cách đọc số trong nhóm **Đọc số tiền**: **Miền Bắc** (linh, nghìn) hoặc **Miền Nam** (lẻ, ngàn).
6. Lưu mẫu như một tài liệu bình thường.

## 3. Xem trước và trộn

- Bấm **Xem kết quả** để thấy từng bản với dữ liệu thật. Dùng **Bản trước**, **Bản sau** để chuyển. Mẫu không bị đổi.
- Bấm **Trộn ra tài liệu mới**. Mỗi người nhận một bản, mỗi bản bắt đầu một trang mới.
- Nếu mẫu có trường mà danh sách không có cột trùng tên, VietWord hỏi trước khi trộn: chọn cột thay thế, hoặc **Để trống**.
- Dòng có số tiền trống hoặc không phải số thì phần bằng chữ để trống. Số thứ tự các dòng đó hiện ngay sau khi trộn.
- Kết quả hiện trong cửa sổ. Bấm **Lưu** để lưu thành tệp mới. Bấm **Quay lại mẫu** để về mẫu; nếu kết quả có sửa mà chưa lưu, VietWord hỏi trước.

## 4. Tài liệu trộn thư làm bằng Word

- VietWord đọc được các trường trộn của Word và ghi trường theo cách Word hiểu, nên mẫu làm ở bên nào cũng mở được ở bên kia.
- Khi tài liệu ghi sẵn đường dẫn tới danh sách (ví dụ trên ổ mạng `\\maychu\...`), VietWord **không tự mở** danh sách đó. Một thanh báo hiện đường dẫn đầy đủ và hỏi "Kết nối nguồn dữ liệu này?". Chỉ bấm **Kết nối** khi bạn biết tệp đó.
- Word không biết cột "bằng chữ", nên khi trộn bằng Word, trường đó để trống.

## 5. Dùng từ dòng lệnh

Người quản trị hoặc agent có thể trộn không cần mở cửa sổ:

```
vietword-cli merge "giấy báo.docx" "danh sách.xlsx" "kết quả.docx" --mien-nam --map Lop=LopHoc
```

`--map Trường=Cột` lấy trường từ cột khác; `--map Trường=` để trống trường đó. Kết quả in ra số bản đã trộn và các dòng có số tiền trống.

## Chưa có

Lọc bản ghi, quy tắc IF và SKIPIF, khối địa chỉ, dòng chào; phong bì, nhãn; gửi thư điện tử; trường trộn trong đầu trang và chân trang.
