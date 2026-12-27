# Data Model

## Bản chỉnh (`Edit`)

Một file cho mỗi ảnh: `<thư mục ảnh>/.mauphim/<tên file ảnh>.json`

| Trường | Kiểu | Giới hạn | Mặc định |
|---|---|---|---|
| `version` | số | 1 | 1 |
| `params` | Params | | mặc định |
| `ai` | Đề xuất AI gần nhất, hoặc không có | | không có |

## Params

| Trường | Ý nghĩa | Giới hạn | Mặc định |
|---|---|---|---|
| `film` | `none`, `provia`, `velvia`, `astia`, `classic-chrome`, `classic-neg`, `pro-neg-std`, `eterna`, `nostalgic-neg`, `acros` | danh sách này | `none` |
| `strength` | Cường độ màu phim | 0…100 | 100 |
| `exposure` | Phơi sáng (EV) | −3…3 | 0 |
| `contrast` `highlights` `shadows` | Tương phản, vùng sáng, vùng tối | −100…100 | 0 |
| `temperature` | Âm là lạnh, dương là ấm | −100…100 | 0 |
| `tint` | Âm là xanh lá, dương là hồng | −100…100 | 0 |
| `saturation` | Độ bão hoà | −100…100 | 0 |
| `grain` | Hạt phim | 0…100 | 0 |

- Số ngoài giới hạn được đưa về giới hạn gần nhất; NaN và trường thiếu dùng mặc định.
- File có `version` lớn hơn bản app hiểu thì không bị ghi đè: app báo và mở ảnh với mặc định, không lưu.

## Đề xuất AI (`Suggestion`)

`params` (đủ các trường trên), `before` (thông số ngay trước khi áp, có thể thiếu), `reason` (tiếng Việt, tối đa 400 ký tự), `wish` (ý muốn đã ghi), `at` (thời điểm). So sánh `ai.params` với `params` cho biết người dùng đã sửa gì (FR-010).

## Màu phim (`Film`)

Dữ liệu cố định trong app: mã, tên hiển thị, một câu mô tả, đường cong sáng, 8 dải sắc (đổi sắc, độ đậm, độ sáng), pha màu vùng tối/sáng, trọng số đen trắng.

## Trạng thái

- **Ảnh**: chưa đọc → đang đọc → sẵn sàng | lỗi (thử lại được)
- **AI**: nghỉ → đang chạy → nghỉ, có đề xuất hoặc lỗi. Đề xuất gắn với đường dẫn ảnh đã nhờ (EC10)
- **Xuất**: nghỉ → đang chạy (n/tổng) → xong | đã dừng, kèm danh sách ảnh lỗi
- **Lưu**: ghi file tạm rồi đổi tên, nên bản cũ còn nguyên nếu ghi hỏng
