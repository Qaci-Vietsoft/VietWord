# Threat model: <Tính năng / App>

| Thuộc tính | Giá trị |
|---|---|
| Phạm vi | |
| Người lập | PIC + Security champion |
| Ngày | dd/mm/yyyy |
| Phương pháp | STRIDE + OWASP (Top 10 Web, LLM Top 10 nếu có AI) |

## 1. Mô tả hệ thống
Sơ đồ luồng dữ liệu (DFD) mức 1: người dùng, tiến trình, kho dữ liệu, dịch vụ ngoài, **ranh giới tin cậy**.

## 2. Tài sản cần bảo vệ
| Tài sản | Vì sao quan trọng | Mức nhạy cảm |
|---|---|---|

## 3. Mối đe dọa
| ID | STRIDE | Thành phần | Kịch bản tấn công | Khả năng (1-3) | Ảnh hưởng (1-3) | Mức (K×A) | Biện pháp | Trạng thái |
|---|---|---|---|---|---|---|---|---|

STRIDE: **S**poofing (giả mạo), **T**ampering (sửa đổi), **R**epudiation (chối bỏ), **I**nformation disclosure (lộ thông tin), **D**enial of service (từ chối dịch vụ), **E**levation of privilege (leo thang quyền).

Mức: 1–2 Thấp, 3–4 Trung bình, 6–9 Cao. Mức Cao phải có biện pháp trước Cổng 2.

## 4. Giả định bảo mật
## 5. Rủi ro chấp nhận (có người ký)
## 6. Test bảo mật cần có (fuzzing, pentest, review)
