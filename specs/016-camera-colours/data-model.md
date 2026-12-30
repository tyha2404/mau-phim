# Data Model

- `Params.soft: bool`, mặc định `false`, chỉ ghi khi `true`. JPEG luôn lưu `false`.
- `Edit.version`: 7 cho mọi bản chỉnh của ảnh RAW. Đọc số nhỏ hơn 7 của ảnh RAW: `soft = true` ở cả bản chỉnh lẫn hai bản trong đề xuất AI.
- `colours::Match { matrix: [[f32; 3]; 3], curve: [f32; 17], depths: [f32; 12] }`: tính lại mỗi lần mở, nằm trong `Photo.colours`, không lưu.
- `Opened.colours: bool`: ảnh có cách chuyển màu dùng được.

| Ảnh | Nút |
|---|---|
| JPEG | không có |
| RAW, đang đọc | khoá |
| RAW, khớp được | bật khi `soft = false` |
| RAW, không khớp được | khoá, kèm lý do; dùng nền dịu |
