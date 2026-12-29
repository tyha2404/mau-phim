# Data Model: Sửa ống kính

## Bản chỉnh (`.mauphim/<ảnh>.json`)

| Trường | Kiểu | Ghi khi |
|---|---|---|
| `params.lens` | bool, mặc định `false` | bật |
| `version` | 6 nếu `lens` bật ở `params` hay trong đề xuất AI; nếu không thì như trước | luôn |

Kiểu đã lưu (`*.mauphim`): `version` 3 khi `lens` bật, còn lại vẫn 2.

## Số đo (`crates/core/data/ef-m-15-45.json`)

- `source`, `license`, `changes`: nguồn, CC BY-SA 3.0, đã đổi từ XML sang JSON.
- `distortion[]`: `focal, a, b, c`
- `fringe[]`: `focal, red [b, c, v], blue [b, c, v]`
- `corners[]`: `focal, aperture, k1, k2, k3` (Lensfun ghi hai khoảng cách với số giống nhau, nên giữ một)

## Trong bộ nhớ

- `lens::Fix`: hệ số đã nội suy cho một ảnh, độ phóng, và ba phần `bend`, `corners`, `fringe` có hay không. Nằm trong `Photo::lens: Option<Fix>`; sau khi cắt thì là `None`, để không sửa hai lần.
- `lens::Help`: điều giao diện cần nói, nằm trong `Opened`:

| Giá trị | Khi nào | Nút |
|---|---|---|
| `Ready { name, bend, corners, fringe }` | còn ít nhất một phần cần sửa | dùng được |
| `Done` | máy đã sửa đủ | khoá (EC4) |
| `Unknown` | lens, máy hoặc tiêu cự không có số đo | khoá (EC1) |
| `Resized` | đúng lens nhưng cỡ ảnh không phải cỡ máy ghi | khoá (EC8) |

`params.lens` bật mà `Photo::lens` là `None` thì ảnh giữ nguyên, và lựa chọn vẫn được lưu (EC7).
