# Kiểm tra phần xoá vết

```sh
export PATH="$HOME/.cargo/bin:$PATH"
scripts/tdd gate
cargo test --release -p mau-phim-service --test speed -- --ignored --nocapture
# Trước/sau trên một ảnh; chỗ và cỡ tính theo cạnh dài:
cargo run --release -p mau-phim-core --example heal -- ra.jpg anh.jpg 0.014 0.39,0.295 0.72,0.155
```

## Số đo 2026-12-28

Ảnh RAW mẫu 24 MP đang mở, bản release:

| Việc | Giữa | Chậm nhất | Mục tiêu |
|---|---|---|---|
| Thêm một vết, bản nháp | 5 ms | 7 ms | 300 ms (SC-001) |
| Thêm một vết, ảnh đã cắt | 26 ms | 44 ms | 300 ms |
| Kéo thanh khi có 20 vết | 4 ms | 18 ms | 100 ms (SC-002) |
| Bản chính xác, 20 vết | 64 ms | 116 ms | |

Đã xem trước/sau của 8 vết trên ảnh mẫu.

**Chưa kiểm tra:** nhìn nhóm và các vòng trong app thật, vì lúc làm màn hình đang khoá.

## Giới hạn đã biết

- Hợp với vết nhỏ trên nền đều như trời, da, tường, cỏ. Vết nằm vắt qua một cạnh rõ có thể lộ chỗ lấp; bấm "Lấp bằng chỗ khác" hoặc chọn cỡ nhỏ hơn.
