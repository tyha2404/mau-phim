# Quickstart: tự kiểm tra

```sh
scripts/tdd gate
scripts/den-vang check
cargo test --release -p mau-phim-service --test speed survey_speed -- --ignored --nocapture   # SC-006: dưới 6,3 giây
```

Trong app, với một bản sao của thư mục ảnh:

1. Chọn vài ảnh: bảng phải có Giữ, Loại, Bỏ dấu, Thùng rác. Bấm Loại rồi Hoàn tác.
2. Bấm Delete, Huỷ; bấm lại, xác nhận; ảnh nằm trong Thùng rác.
3. Tìm ảnh nét, bấm "Loại N ảnh kém nét và mờ", xem bộ lọc "Đã loại", Hoàn tác.
4. Đóng app, mở lại: nhãn còn (SC-007).
5. Thu cửa sổ về 960×640: các nút và hộp thoại hiện đủ.

SC-002 tới SC-005: so với bộ ảnh người dùng chấm tay (tên file, không lên git).
