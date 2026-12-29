# Data Model: Lọc ảnh nhanh và dọn ảnh hỏng

Không có file mới, và không đổi dạng file cũ.

- **Marks** (`.mauphim/marks.json`): như spec 005. Ảnh đã vào Thùng rác, hoặc không còn trong thư mục lúc dọn, thì bị bỏ khỏi đây.
- **Binned** (kết quả một ảnh): `path`; `error` là `None` khi ảnh đã rời thư mục.
- **Glance** (bản xem nhanh): `image` cạnh dài tối đa 1600; `shot`; `width`, `height` là cỡ ảnh thật sau khi cắt. Chỉ để ngắm: xuất ảnh, AI và các thanh không đọc nó.
- **Trạng thái của cửa sổ**: `asking_bin` (hộp thoại đang mở), `binning` (đang dọn), `glimpse` (bản xem nhanh của ảnh đang mở, bỏ đi khi có bản chính xác).
