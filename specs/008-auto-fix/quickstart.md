# Kiểm tra phần tự chỉnh

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
# Bảng trước/sau của nhiều ảnh, kèm số đề xuất:
cargo run --release -p mau-phim-core --example auto -- bang.jpg anh1.jpg anh2.jpg
```

## Số đo 2026-12-28

Ảnh RAW mẫu 24 MP đang mở, bản release: tự chỉnh 3 ms, tự làm thẳng 12 ms, chưa tính lúc dựng lại ảnh (SC-001: 1 giây).

Đã xem bảng trước/sau của khoảng 40 ảnh thật và app thật ở 960×640, hai thứ tiếng.

## Giới hạn đã biết

- Làm thẳng theo đường rõ nhất, kể cả khi đường đó vốn nghiêng (cột trang trí, đồ vật đặt xiên) hoặc nghiêng do phối cảnh.
- Ảnh đêm được nâng sáng nhẹ, vì app không biết bạn muốn giữ tối.
