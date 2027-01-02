# Data model

## Phần đã xem của một ảnh (`Look`)

| Trường | Nghĩa |
|---|---|
| `small` | bản xám 24×24, đã bỏ chênh sáng chung; để so cảnh |
| `tall` | ảnh dọc |
| `taken` | giây theo giờ máy ảnh, có thể không có |
| `tiles` | lưới ô 60×60 của ảnh đo: mỗi ô một byte: trống, mất chi tiết, hoặc tỉ số nét |
| `focus` | vùng máy lấy nét, theo phần của ảnh (0–1), chưa xoay; có thể không có |

## File nhớ: `<dữ liệu app>/seen/<mã của đường dẫn thư mục>.json`

`{ "version": 1, "folder": "…", "photos": { "<tên file>": { "size": …, "modified": …, "look": … } } }`

- Khớp cả `size` và `modified` mới dùng lại (FR-006).
- `folder` khác đường dẫn đang mở (trùng mã) thì coi như chưa có.
- Hỏng: coi như chưa tìm. `version` lớn hơn: không đọc, không ghi đè (EC7).
- Ghi file tạm rồi đổi tên, khi xem xong hoặc khi bấm "Thôi".

## Chuyển trạng thái của việc tìm

- Chưa tìm → (bấm) đang xem → xong: ghi file, hiện nhãn.
- Đang xem → (Thôi) ghi phần đã đo, không hiện nhãn mới → bấm lại thì chỉ đo phần còn lại.
- Mở thư mục: đọc file; có ảnh đã đo thì hiện nhãn; còn ảnh chưa đo thì hiện "Còn N ảnh chưa xem" và nút xem tiếp.

## Hoàn tác đánh dấu cả nhóm

Dấu trước đó của từng ảnh (`tên file → giữ | loại | không`), chỉ giữ trong bộ nhớ, theo câu báo. Sang thư mục khác thì bỏ.
