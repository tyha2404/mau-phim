# Research

Đo ngày 2026-12-29 trên 190 ảnh JPEG thật của người dùng, ngay trên máy, bằng chương trình riêng (không nằm trong dự án). Thuật toán lấy từ bản thử ở nhánh `011-best-shots`.

## R1. Gom loạt

- **Decision**: bản 12×12 của hai ảnh kề nhau, bỏ chênh sáng chung, giống nhau trên 0,82; cùng chiều; cách nhau không quá 120 giây.
- **Rationale**: ngưỡng 0,80 cho 17 nhóm, 0,85 cũng 17 nhóm (40 và 39 ảnh), nên khoảng này ổn định. 0,75 của bản thử cho 19 nhóm. 17 cặp chụp cách hơn 10 phút không cặp nào vượt 0,26.

## R2. Độ nét

- **Decision**: ở cạnh dài 2400, so chênh lệch ở 1 điểm với ở 4 điểm trong từng ô 60×60, lấy trung bình 10% ô rõ nhất. Trong loạt, dưới 0,85 lần tấm nét nhất là "Kém nét".
- **Rationale**: làm nhoè 38 ảnh thật rồi đo lại, so với chính nó:

| Làm nhoè | 10% | giữa | 90% |
|---|---|---|---|
| Rung 5 điểm | 0,62 | 0,72 | 0,81 |
| Rung 11 điểm | 0,46 | 0,59 | 0,70 |
| Mất nét 13 điểm | 0,24 | 0,34 | 0,42 |

Trong các loạt thật, phần lớn ảnh nằm trong 0,89 tới 1.

## R3. Ảnh đứng riêng

- **Decision**: dưới 0,13 thì "Có thể mờ".
- **Rationale**: ảnh thật thấp nhất là 0,143; ảnh mất nét nặng ở 0,08 tới 0,11. Rung 11 điểm ở 0,11 tới 0,33, lẫn với ảnh bình thường, nên không thể nói chắc.
- Ít hơn 4 ô có chi tiết: nếu vẫn thấy các mảng lớn (chênh lệch ở 16 điểm) thì là mất nét hẳn, còn không thì là trời hay tường và không kết luận gì (EC4).
- Đo lại bằng code cuối trên 48 ảnh thật, nhoè sigma 1,5 tới 24 ở cạnh 2400: cả 48 ảnh đều ra mờ ở mọi mức; ảnh gốc không ảnh nào.

## R4. Tốc độ

- 190 ảnh mất 13 giây khi dùng mọi nhân. Dùng 4 luồng để giao diện vẫn mượt và mỗi lúc chỉ giữ 4 ảnh lớn.
